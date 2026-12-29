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

INTERPOLATIONS <- c("linear", "nearest", "zero", "slinear", "quadratic", "cubic")
LOOP_STRATEGIES <- c("realtime", "unrolled")
TRIGGER_CONDITIONS <- c("less_than", "greater_than_equal_to")
TIME_SOURCES <- c("first", "second", "last")
TIME_REFS <- c("start", "end", "first", "timestamp", "port")
TRIGGER_OPERATORS <- c("or", "nor", "and", "nand", "xor", "xnor")
OVERRIDE_KINDS <- c("number", "text", "flag")

# The operations of a schedule: gates, pulse-level operations and control flow, which `schedule_add` places. Where
# one takes a `body`, it is another operation or a schedule.

operation_x <- function(qubit, device_overrides = list()) {
  make_gate("x", qubit, device_overrides)
}

operation_y <- function(qubit, device_overrides = list()) {
  make_gate("y", qubit, device_overrides)
}

operation_x90 <- function(qubit, device_overrides = list()) {
  make_gate("x90", qubit, device_overrides)
}

operation_y90 <- function(qubit, device_overrides = list()) {
  make_gate("y90", qubit, device_overrides)
}

operation_z <- function(qubit, device_overrides = list()) {
  make_gate("z", qubit, device_overrides)
}

operation_z90 <- function(qubit, device_overrides = list()) {
  make_gate("z90", qubit, device_overrides)
}

operation_s <- function(qubit, device_overrides = list()) {
  make_gate("s", qubit, device_overrides)
}

operation_s_dagger <- function(qubit, device_overrides = list()) {
  make_gate("s_dagger", qubit, device_overrides)
}

operation_t <- function(qubit, device_overrides = list()) {
  make_gate("t", qubit, device_overrides)
}

operation_t_dagger <- function(qubit, device_overrides = list()) {
  make_gate("t_dagger", qubit, device_overrides)
}

operation_h <- function(qubits, device_overrides = list()) {
  make_gate("h", qubits, device_overrides)
}

operation_reset <- function(qubits, device_overrides = list()) {
  make_gate("reset", qubits, device_overrides)
}

operation_cz <- function(control, target, device_overrides = list()) {
  make_gate("cz", c(control, target), device_overrides)
}

operation_cnot <- function(control, target, device_overrides = list()) {
  make_gate("cnot", c(control, target), device_overrides)
}

operation_rxy <- function(theta, phi, qubit, device_overrides = list()) {
  new_operation(qrace_control_operation_rxy(theta, phi, qubit, make_overrides(device_overrides)))
}

operation_rz <- function(theta, qubit, device_overrides = list()) {
  new_operation(qrace_control_operation_rz(theta, qubit, make_overrides(device_overrides)))
}

operation_measure <- function(
  qubits,
  acq_label = NULL,
  acq_protocol = NULL,
  average_segment_repetitions = TRUE,
  feedback_trigger_label = NULL,
  device_overrides = list()
) {
  new_operation(qrace_control_operation_measure(
    qubits,
    acq_label,
    acq_protocol,
    average_segment_repetitions,
    feedback_trigger_label,
    make_overrides(device_overrides)
  ))
}

operation_conditional_reset <- function(qubit, acq_label = NULL, average_segment_repetitions = TRUE) {
  new_operation(qrace_control_operation_conditional_reset(qubit, acq_label, average_segment_repetitions))
}

operation_idle_pulse <- function(duration) {
  new_operation(qrace_control_operation_idle_pulse(duration))
}

operation_square_pulse <- function(amplitude, duration, port, clock = NULL, phase = 0) {
  new_operation(qrace_control_operation_square_pulse(make_complex(amplitude), duration, port, clock, phase))
}

operation_drag_pulse <- function(amplitude, beta, duration, port, clock, sigma = NULL, phase = 0) {
  new_operation(qrace_control_operation_drag_pulse(amplitude, beta, duration, port, clock, sigma, phase))
}

operation_gauss_pulse <- function(amplitude, duration, port, clock = NULL, sigma = NULL, phase = 0) {
  new_operation(qrace_control_operation_gauss_pulse(amplitude, duration, port, clock, sigma, phase))
}

operation_ramp_pulse <- function(amplitude, duration, port, clock = NULL, phase = 0) {
  new_operation(qrace_control_operation_ramp_pulse(amplitude, duration, port, clock, phase))
}

operation_soft_square_pulse <- function(amplitude, duration, port, clock = NULL, phase = 0) {
  new_operation(qrace_control_operation_soft_square_pulse(amplitude, duration, port, clock, phase))
}

operation_numerical_pulse <- function(
  samples,
  t_samples,
  port,
  clock = NULL,
  amplitude = 1,
  interpolation = "linear",
  phase = 0
) {
  new_operation(qrace_control_operation_numerical_pulse(
    lapply(samples, make_complex),
    t_samples,
    port,
    clock,
    make_complex(amplitude),
    get_number(INTERPOLATIONS, interpolation, "interpolation"),
    phase
  ))
}

operation_voltage_offset <- function(offset_path_i, offset_path_q, port, clock = NULL) {
  new_operation(qrace_control_operation_voltage_offset(offset_path_i, offset_path_q, port, clock))
}

operation_shift_clock_phase <- function(phase_shift, clock) {
  new_operation(qrace_control_operation_shift_clock_phase(phase_shift, clock))
}

operation_set_clock_phase <- function(phase, clock) {
  new_operation(qrace_control_operation_set_clock_phase(phase, clock))
}

operation_reset_clock_phase <- function(clock) {
  new_operation(qrace_control_operation_reset_clock_phase(clock))
}

operation_set_clock_frequency <- function(clock, frequency = NULL) {
  new_operation(qrace_control_operation_set_clock_frequency(clock, frequency))
}

operation_read_clock_phase <- function(clock, reading) {
  new_operation(qrace_control_operation_read_clock_phase(clock, reading))
}

operation_shift_clock_phase_by_readings <- function(clock, phase_shift, readings) {
  new_operation(qrace_control_operation_shift_clock_phase_by_readings(
    phase_shift,
    clock,
    names(readings),
    as.numeric(readings)
  ))
}

operation_set_clock_phase_by_readings <- function(clock, phase, readings) {
  new_operation(qrace_control_operation_set_clock_phase_by_readings(
    phase,
    clock,
    names(readings),
    as.numeric(readings)
  ))
}

operation_stretch_delay <- function(duration, stretches) {
  new_operation(qrace_control_operation_stretch_delay(duration, names(stretches), as.numeric(stretches)))
}

operation_synchronize <- function() {
  new_operation(qrace_control_operation_synchronize())
}

operation_iq_integration <- function(
  port,
  clock,
  acq_label,
  duration = NULL,
  weights_a = numeric(),
  weights_b = numeric(),
  average_segment_repetitions = TRUE
) {
  new_operation(qrace_control_operation_iq_integration(
    port,
    clock,
    duration,
    acq_label,
    weights_a,
    weights_b,
    average_segment_repetitions
  ))
}

operation_thresholded_iq_integration <- function(
  port,
  clock,
  duration,
  acq_label,
  acq_rotation = 0,
  acq_threshold = 0,
  average_segment_repetitions = TRUE,
  feedback_trigger_label = NULL
) {
  new_operation(qrace_control_operation_thresholded_iq_integration(
    port,
    clock,
    duration,
    acq_label,
    acq_rotation,
    acq_threshold,
    average_segment_repetitions,
    feedback_trigger_label
  ))
}

operation_trace <- function(port, clock, duration, acq_label) {
  new_operation(qrace_control_operation_trace(duration, port, clock, acq_label))
}

operation_trigger_count <- function(
  port,
  clock,
  duration,
  acq_label,
  average_segment_repetitions = TRUE,
  fine_start_delay = 0,
  fine_end_delay = 0
) {
  new_operation(qrace_control_operation_trigger_count(
    port,
    clock,
    duration,
    acq_label,
    average_segment_repetitions,
    fine_start_delay,
    fine_end_delay
  ))
}

operation_trigger_count_distribution <- function(
  port,
  clock,
  duration,
  acq_label,
  fine_start_delay = 0,
  fine_end_delay = 0
) {
  new_operation(qrace_control_operation_trigger_count_distribution(
    port,
    clock,
    duration,
    acq_label,
    fine_start_delay,
    fine_end_delay
  ))
}

operation_thresholded_trigger_count <- function(
  port,
  clock,
  duration,
  threshold,
  acq_label,
  feedback_trigger_condition = "greater_than_equal_to",
  average_segment_repetitions = TRUE,
  feedback_trigger_label = NULL
) {
  new_operation(qrace_control_operation_thresholded_trigger_count(
    port,
    clock,
    duration,
    threshold,
    get_number(TRIGGER_CONDITIONS, feedback_trigger_condition, "feedback_trigger_condition"),
    acq_label,
    average_segment_repetitions,
    feedback_trigger_label
  ))
}

operation_timetag <- function(
  duration,
  port,
  acq_label,
  clock = NULL,
  average_segment_repetitions = TRUE,
  time_source = "first",
  time_ref = "start",
  time_ref_port = NULL,
  fine_start_delay = 0,
  fine_end_delay = 0
) {
  new_operation(qrace_control_operation_timetag(
    duration,
    port,
    clock,
    acq_label,
    average_segment_repetitions,
    get_number(TIME_SOURCES, time_source, "time_source"),
    get_number(TIME_REFS, time_ref, "time_ref"),
    time_ref_port,
    fine_start_delay,
    fine_end_delay
  ))
}

operation_timetag_trace <- function(
  duration,
  port,
  acq_label,
  clock = NULL,
  time_ref = "start",
  time_ref_port = NULL,
  fine_start_delay = 0,
  fine_end_delay = 0
) {
  new_operation(qrace_control_operation_timetag_trace(
    duration,
    port,
    clock,
    acq_label,
    get_number(TIME_REFS, time_ref, "time_ref"),
    time_ref_port,
    fine_start_delay,
    fine_end_delay
  ))
}

operation_marker_pulse <- function(duration, port, clock = NULL, fine_start_delay = 0, fine_end_delay = 0) {
  new_operation(qrace_control_operation_marker_pulse(duration, port, clock, fine_start_delay, fine_end_delay))
}

operation_timestamp <- function(port, clock = NULL) {
  new_operation(qrace_control_operation_timestamp(port, clock))
}

operation_loop <- function(body, repetitions, strategy = NULL) {
  new_operation(qrace_control_operation_loop(
    get_operation_handle(body),
    repetitions,
    if (is.null(strategy)) 0 else get_number(LOOP_STRATEGIES, strategy, "strategy")
  ))
}

operation_stepped <- function(operation, step) {
  new_operation(qrace_control_operation_stepped(get_operation_handle(operation), step))
}

operation_conditional <- function(
  body,
  feedback_trigger_label,
  other_feedback_trigger_labels = character(),
  feedback_trigger_operator = "or"
) {
  new_operation(qrace_control_operation_conditional(
    get_operation_handle(body),
    c(feedback_trigger_label, other_feedback_trigger_labels),
    get_number(TRIGGER_OPERATORS, feedback_trigger_operator, "feedback_trigger_operator")
  ))
}

new_operation <- function(handle) {
  new_object("operation", handle)
}

# A schedule is done as one operation.
get_operation_handle <- function(operation) {
  if (inherits(operation, "qrace_control_schedule")) {
    return(qrace_control_operation_schedule(operation$handle))
  }
  check_object(operation, "operation")$handle
}

make_gate <- function(gate, qubits, device_overrides) {
  new_operation(qrace_control_operation_gate(gate, qubits, make_overrides(device_overrides)))
}

# The number C has for a choice of an enum that the layer takes as a number.
get_number <- function(choices, choice, argument) {
  number <- if (is.character(choice) && length(choice) == 1) match(choice, choices) else NA
  if (is.na(number)) {
    stop("`", argument, "` must be one of ", paste0('"', choices, '"', collapse = ", "), call. = FALSE)
  }
  number
}

make_complex <- function(number) {
  # `as.complex` would take `TRUE` for 1.
  if (!is.numeric(number) && !is.complex(number)) {
    stop("an amplitude or a sample must be a number, not ", class(number)[[1]], call. = FALSE)
  }
  number <- as.complex(number)
  QraceControlComplex(re = Re(number), im = Im(number))
}

make_overrides <- function(device_overrides) {
  lapply(get_names(device_overrides, "device_overrides"), function(name) {
    value <- device_overrides[[name]]
    kind <- if (is.logical(value)) "flag" else if (is.character(value)) "text" else "number"
    QraceControlDeviceOverride(
      name = name,
      kind = get_number(OVERRIDE_KINDS, kind, "kind"),
      number = if (kind == "number") value else 0,
      text = if (kind == "text") value else NULL,
      flag = kind == "flag" && value
    )
  })
}
