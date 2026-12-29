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

compute_outputs <- function(
  program,
  results,
  repetitions,
  inputs = list(),
  includes = list(),
  time_step = NULL,
  device = NULL,
  loop_strategy = NULL
) {
  options <- make_options(inputs, includes, time_step, NULL, loop_strategy)
  if (!is.null(device)) {
    qrace_control_conversion_options_set_device(options, check_object(device, "device_config")$handle)
  }
  outputs <- qrace_control_compute_outputs(program, options, write_results(results), repetitions)
  read <- list()
  for (index in seq_len(qrace_control_outputs_get_count(outputs))) {
    output <- qrace_control_outputs_get(outputs, index - 1)
    read[[output$name]] <- read_output(output)
  }
  read
}

join_bits <- function(results, register) {
  numbers <- qrace_control_qblox_join_bits(write_results(results), register)
  qrace_control_numbers_get(numbers)
}

read_output <- function(output) {
  values <- switch(
    output$output_type,
    bool = ,
    bit = output$bools,
    int = ,
    uint = output$integers,
    output$floats
  )
  list(
    kind = output$output_type,
    width = if (output$width == 0) NULL else output$width,
    shape = output$shape,
    values = values
  )
}

# Makes what the library has for the results of a run.
write_results <- function(results) {
  lapply(get_names(results, "results"), function(label) write_result(label, results[[label]]))
}

write_result <- function(label, result) {
  if (!inherits(result, "qrace_control_result")) {
    stop("the result of `", label, "` must be a result of qrace-control", call. = FALSE)
  }
  fields <- switch(
    result$kind,
    iq = list(values = Re(result$values), imaginary = Im(result$values)),
    distribution = list(counts = result$values$count, occurrences = result$values$occurrences),
    time_traces = list(values = as.numeric(unlist(result$values)), trace_ends = cumsum(lengths(result$values))),
    list(values = result$values)
  )
  # The library takes as many imaginary parts as values.
  if (is.null(fields$imaginary)) {
    fields$imaginary <- numeric(length(fields$values))
  }
  do.call(QraceControlAcquisitionResult, c(
    list(
      label = label,
      protocol = result$protocol,
      bin_mode = result$bin_mode,
      repetitions = result$repetitions,
      kind = result$kind
    ),
    fields
  ))
}
