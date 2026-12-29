# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

compile_program <- function(
  program,
  device,
  hardware,
  repetitions = 1,
  inputs = list(),
  includes = list(),
  time_step = NULL,
  max_operations = NULL,
  loop_strategy = NULL
) {
  options <- make_options(inputs, includes, time_step, max_operations, loop_strategy)
  compiled <- qrace_control_compile(
    program,
    check_object(device, "device_config")$handle,
    check_object(hardware, "hardware_config")$handle,
    repetitions,
    options
  )
  list(clusters = read_clusters(compiled), generic = read_generic(compiled))
}

# Copies the options of a compilation into the library.
make_options <- function(inputs, includes, time_step, max_operations, loop_strategy = NULL) {
  options <- qrace_control_conversion_options_new()
  for (name in get_names(inputs, "inputs")) {
    add_input(options, name, inputs[[name]])
  }
  for (name in get_names(includes, "includes")) {
    qrace_control_conversion_options_add_include(options, name, includes[[name]])
  }
  if (!is.null(time_step)) {
    qrace_control_conversion_options_set_time_step(options, time_step)
  }
  if (!is.null(loop_strategy)) {
    number <- get_number(LOOP_STRATEGIES, loop_strategy, "loop_strategy")
    qrace_control_conversion_options_set_loop_strategy(options, number)
  }
  if (!is.null(max_operations)) {
    qrace_control_conversion_options_set_max_operations(options, max_operations)
  }
  options
}

# The names of a list, each of which must have one of its own.
get_names <- function(values, argument) {
  names <- names(values)
  if (length(values) > 0 && (is.null(names) || anyNA(names) || any(names == "") || anyDuplicated(names) > 0)) {
    stop("each of `", argument, "` must have a name of its own", call. = FALSE)
  }
  names
}

# Gives the value of an `input` to the library. R has an array column by column, and OpenQASM row by row.
add_input <- function(options, name, value) {
  # `as.vector` would make a date the number of its days.
  if (is.object(value)) {
    stop("the input `", name, "` must be of numbers or truth values with no class", call. = FALSE)
  }
  dimensions <- dim(value)
  if (is.null(dimensions) && length(value) != 1) {
    dimensions <- length(value)
  }
  values <- if (length(dimensions) > 1) as.vector(aperm(value)) else as.vector(value)
  add <- if (is.logical(values)) {
    qrace_control_conversion_options_add_bools
  } else if (is_whole(values)) {
    qrace_control_conversion_options_add_integers
  } else {
    qrace_control_conversion_options_add_floats
  }
  add(options, name, values, dimensions)
}

# Whether numbers are all whole: R writes 3 as a double too, and an input that takes 0.5 takes 3 as well.
is_whole <- function(values) {
  is_exact <- function(values) is.finite(values) & abs(values) <= 2^53 & values == trunc(values)
  is.integer(values) || (is.double(values) && all(is_exact(values)))
}

# The instructions of each cluster, by its name.
read_clusters <- function(compiled) {
  clusters <- list()
  for (index in seq_len(qrace_control_compiled_instructions_get_name_count(compiled))) {
    name <- qrace_control_compiled_instructions_get_name(compiled, index - 1)
    handle <- qrace_control_compiled_instructions_get_cluster(compiled, name)
    clusters[[name]] <- new_object("cluster_instructions", handle)
  }
  clusters
}

# What the local oscillators outside the clusters are set to, by name.
read_generic <- function(compiled) {
  settings <- numeric()
  for (index in seq_len(qrace_control_compiled_instructions_get_generic_count(compiled))) {
    setting <- qrace_control_compiled_instructions_get_generic(compiled, index - 1)
    settings[[setting$name]] <- setting$value
  }
  settings
}
