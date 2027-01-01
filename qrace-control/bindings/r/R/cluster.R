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

cluster_connect <- function(address, timeout = 10) {
  handle <- qrace_control_qblox_connect(address, get_milliseconds(timeout))
  new_object("cluster", handle, run_control = qrace_control_qblox_get_run_control(handle))
}

cluster_identity <- function(cluster) {
  qrace_control_qblox_get_identity(get_cluster_handle(cluster))
}

cluster_modules <- function(cluster) {
  handle <- get_cluster_handle(cluster)
  count <- qrace_control_qblox_get_module_count(handle)
  modules <- lapply(seq_len(count), function(index) qrace_control_qblox_get_module(handle, index - 1))
  data.frame(
    slot = vapply(modules, function(module) module$slot, numeric(1)),
    model = vapply(modules, function(module) module$model, character(1)),
    is_rf = vapply(modules, function(module) module$is_rf, logical(1))
  )
}

cluster_prepare <- function(cluster, instructions) {
  qrace_control_qblox_prepare(get_cluster_handle(cluster), get_instructions_handle(instructions))
  invisible(cluster)
}

cluster_start <- function(cluster, instructions) {
  qrace_control_qblox_start(get_cluster_handle(cluster), get_instructions_handle(instructions))
  invisible(cluster)
}

cluster_wait <- function(cluster, instructions, timeout = 10) {
  handle <- get_cluster_handle(cluster)
  milliseconds <- get_milliseconds(timeout)
  wait_for_run(cluster, qrace_control_qblox_wait_done(handle, get_instructions_handle(instructions), milliseconds))
  invisible(cluster)
}

cluster_results <- function(cluster, instructions) {
  read_results(qrace_control_qblox_get_results(get_cluster_handle(cluster), get_instructions_handle(instructions)))
}

cluster_run <- function(cluster, instructions, timeout = 10) {
  # Refused before the cluster is touched, and not halfway.
  get_milliseconds(timeout)
  cluster_prepare(cluster, instructions)
  cluster_start(cluster, instructions)
  cluster_wait(cluster, instructions, timeout)
  cluster_results(cluster, instructions)
}

close.qrace_control_cluster <- function(con, ...) {
  qrace_control_qblox_close(con$handle)
}

# Gives what a call that waits for a run gives. An interrupt meanwhile stops the run.
wait_for_run <- function(cluster, call) {
  call_until_interrupted(C_watch_run, cluster$run_control, call)
}

# The handle of a cluster, which must be one.
get_cluster_handle <- function(cluster) {
  check_object(cluster, "cluster")$handle
}

# The handle of the instructions of a cluster, which must be some.
get_instructions_handle <- function(instructions) {
  check_object(instructions, "cluster_instructions")$handle
}

# A time to wait, from seconds.
get_milliseconds <- function(timeout) {
  is_time <- is.numeric(timeout) && length(timeout) == 1 && !is.na(timeout)
  if (!is_time || timeout <= 0 || ceiling(timeout * 1000) > 4294967295) {
    stop("`timeout` must be a number of seconds above 0, and 49 days at most", call. = FALSE)
  }
  ceiling(timeout * 1000)
}
