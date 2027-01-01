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

REFERENCE_POINTS <- c("start", "center", "end")

read_schedule <- function(file) {
  document <- read_document(file)
  parse_schedule(document$text, document$format)
}

parse_schedule <- function(text, format = "json") {
  new_object("schedule", qrace_control_schedule_read(text, format))
}

schedule_with_repetitions <- function(schedule, repetitions) {
  handle <- check_object(schedule, "schedule")$handle
  new_object("schedule", qrace_control_schedule_with_repetitions(handle, repetitions))
}

convert_to_schedule <- function(
  program,
  repetitions = 1,
  inputs = list(),
  includes = list(),
  time_step = NULL,
  max_operations = NULL,
  loop_strategy = NULL,
  device = NULL
) {
  options <- make_options(inputs, includes, time_step, max_operations, loop_strategy)
  if (!is.null(device)) {
    qrace_control_conversion_options_set_device(options, check_object(device, "device_config")$handle)
  }
  converted <- new_object("schedule", qrace_control_convert_to_schedule(program, options))
  schedule_with_repetitions(converted, repetitions)
}

# Only parses the program, so a register of any size is reported.
inspect_program <- function(program, includes = list()) {
  options <- make_options(list(), includes, NULL, NULL)
  qrace_control_qasm_inspect(program, options)
}

read_timed_schedule <- function(file) {
  document <- read_document(file)
  parse_timed_schedule(document$text, document$format)
}

parse_timed_schedule <- function(text, format = "json") {
  new_object("timed_schedule", qrace_control_timed_schedule_read(text, format))
}

to_json.qrace_control_schedule <- function(x) {
  qrace_control_schedule_to_json(x$handle)
}

to_json.qrace_control_timed_schedule <- function(x) {
  qrace_control_timed_schedule_to_json(x$handle)
}

schedule_builder <- function(name = "", repetitions = 1, clocks = list(), duration = NULL) {
  handle <- qrace_control_schedule_builder_new(name, repetitions)
  for (clock in get_names(clocks, "clocks")) {
    qrace_control_schedule_builder_set_clock(handle, clock, clocks[[clock]])
  }
  if (!is.null(duration)) {
    qrace_control_schedule_builder_set_duration(handle, duration)
  }
  new_object("schedule_builder", handle)
}

schedule_add <- function(
  builder,
  operation,
  label = NULL,
  rel_time = 0,
  ref_op = NULL,
  ref_pt = NULL,
  ref_pt_new = NULL,
  timing_constraints = list()
) {
  placement <- QraceControlPlacement(
    label = label,
    rel_time = rel_time,
    ref_op = ref_op,
    ref_pt = get_point(ref_pt),
    ref_pt_new = get_point(ref_pt_new)
  )
  constraints <- lapply(timing_constraints, function(constraint) {
    constraint <- check_object(constraint, "timing_constraint")
    QraceControlTimingConstraint(
      rel_time = constraint$rel_time,
      ref_schedulable = constraint$ref_schedulable,
      ref_pt = get_point(constraint$ref_pt),
      ref_pt_new = get_point(constraint$ref_pt_new)
    )
  })
  handle <- check_object(builder, "schedule_builder")$handle
  qrace_control_schedule_builder_add(handle, get_operation_handle(operation), placement, constraints)
  invisible(builder)
}

schedule_build <- function(builder) {
  new_object("schedule", qrace_control_schedule_builder_build(check_object(builder, "schedule_builder")$handle))
}

timing_constraint <- function(rel_time = 0, ref_schedulable = NULL, ref_pt = NULL, ref_pt_new = NULL) {
  structure(
    list(rel_time = rel_time, ref_schedulable = ref_schedulable, ref_pt = ref_pt, ref_pt_new = ref_pt_new),
    class = "qrace_control_timing_constraint"
  )
}

compile_to_device <- function(schedule, device) {
  timed <- qrace_control_compile_to_device(
    check_object(schedule, "schedule")$handle,
    check_object(device, "device_config")$handle
  )
  new_object("timed_schedule", timed)
}

compile_timed_schedule <- function(schedule, hardware) {
  compiled <- qrace_control_qblox_compile(
    check_object(schedule, "timed_schedule")$handle,
    check_object(hardware, "hardware_config")$handle
  )
  list(clusters = read_clusters(compiled), generic = read_generic(compiled))
}

# 0 is the default point.
get_point <- function(point) {
  if (is.null(point)) 0 else get_number(REFERENCE_POINTS, point, "ref_pt")
}
