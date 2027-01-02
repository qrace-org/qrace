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

session_open <- function(
    qubits, device_config, hardware_config, clusters,
    node_config = NULL, couplers = character(), spi_config = NULL, spi_port = NULL,
    start = NULL, output = NULL, timeout = 60, depends_on = list(), limits = NULL) {
  if (is.null(spi_config) != is.null(spi_port)) {
    stop("`spi_config` needs the `spi_port` of its rack, and `spi_port` its `spi_config`", call. = FALSE)
  }
  config <- qrace_tuner_session_config_new(
    qubits,
    get_handle(device_config, "device_config"),
    get_handle(hardware_config, "hardware_config")
  )
  for (name in get_names(clusters, "clusters")) {
    qrace_tuner_session_config_add_cluster(config, name, clusters[[name]])
  }
  qrace_tuner_session_config_set_couplers(config, couplers)
  qrace_tuner_session_config_set_timeout(config, get_milliseconds(timeout))
  if (!is.null(node_config)) {
    qrace_tuner_session_config_set_node_config(config, get_handle(node_config, "node_config"))
  }
  if (!is.null(spi_config)) {
    qrace_tuner_session_config_set_spi(config, get_handle(spi_config, "spi_config"), spi_port)
  }
  if (!is.null(start)) {
    qrace_tuner_session_config_set_start(config, get_handle(start, "device_state"))
  }
  if (!is.null(output)) {
    qrace_tuner_session_config_set_output(config, output)
  }
  for (node in get_names(depends_on, "depends_on")) {
    qrace_tuner_session_config_add_dependency(config, node, depends_on[[node]])
  }
  if (!is.null(limits)) {
    qrace_tuner_session_config_set_limits(config, get_handle(limits, "limits"))
  }
  new_object("session", qrace_tuner_open(config))
}

session_tune <- function(session, target, on_progress = NULL) {
  go_through(qrace_tuner_start_tune(get_handle(session, "session"), target), on_progress)
}

session_run_nodes <- function(session, nodes, on_progress = NULL) {
  go_through(qrace_tuner_start_nodes(get_handle(session, "session"), nodes), on_progress)
}

session_run_node <- function(session, node) {
  copy_run(qrace_tuner_run_node(get_handle(session, "session"), node))
}

session_stop <- function(session) {
  qrace_tuner_stop(get_handle(session, "session"))
  invisible(session)
}

session_device_state <- function(session) {
  new_object("device_state", qrace_tuner_get_device_state(get_handle(session, "session")))
}

session_device_file <- function(session) {
  qrace_tuner_get_device_file(get_handle(session, "session"))
}

close.tuner_session <- function(con, ...) {
  qrace_tuner_close(con$handle)
}

# Goes through a tune to its end, and gives the run of each node by its name.
go_through <- function(tune, on_progress) {
  # R makes the tune where it is first used, and one that cannot start is not to be freed.
  force(tune)
  # An error in `on_progress` goes on once the node in hand has run.
  on.exit({
    qrace_tuner_tune_end(tune)
    qrace_tuner_tune_free(tune)
  })
  runs <- list()
  while (qrace_tuner_tune_advance(tune)) {
    event <- qrace_tuner_tune_get_event(tune)
    run <- NULL
    if (event$kind == "finished") {
      run <- copy_run(qrace_tuner_tune_get_run(tune))
      runs <- c(runs, structure(list(run), names = event$node))
    }
    if (!is.null(on_progress)) {
      on_progress(list(node = event$node, elements = as.character(unlist(event$elements)), run = run))
    }
  }
  runs
}

# The names of a list or a vector, each of which must have one of its own.
get_names <- function(values, argument) {
  names <- names(values)
  if (length(values) > 0 && (is.null(names) || anyNA(names) || any(names == "") || anyDuplicated(names) > 0)) {
    stop("each of `", argument, "` must have a name of its own", call. = FALSE)
  }
  names
}

# A time to wait, from seconds.
get_milliseconds <- function(timeout) {
  is_time <- is.numeric(timeout) && length(timeout) == 1 && is.finite(timeout)
  if (!is_time || timeout <= 0) {
    stop("`timeout` must be a number of seconds above 0", call. = FALSE)
  }
  ceiling(timeout * 1000)
}
