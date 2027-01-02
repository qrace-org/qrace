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
#
# Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

# The version of the library this was generated from.
QRACE_CONTROL_VERSION <- "2027.1.8"

# The most modules an SPI rack holds: they are at the addresses 1 to 15.
QRACE_CONTROL_SPI_MAX_MODULES <- 15

# Gives back what a call gave, or stops if it failed.
qrace_control_check <- function(result) {
  if (inherits(result, "qrace_control_failure")) {
    stop(library_failure(result$status, result$message, result$line, result$column, result$detail))
  }
  result
}

# What one acquisition label measured. Its pointers are into a `QraceControlResults`, and valid until
# that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
# value nothing was acquired for is NaN.
# label: The acquisition label, zero-terminated.
# repetitions: How many repetitions the values hold: 1 if they were averaged into one.
# values: The values, or the I of points in the IQ plane.
# imaginary: The Q of points in the IQ plane, as many as `values`.
# counts: Of a distribution: each count of triggers, and how many repetitions had it.
# trace_ends: Of time traces: where each window's times end in `values`.
QraceControlAcquisitionResult <- function(
  label = NULL,
  protocol = NULL,
  bin_mode = NULL,
  repetitions = NULL,
  kind = NULL,
  values = NULL,
  imaginary = NULL,
  counts = NULL,
  occurrences = NULL,
  trace_ends = NULL
) {
  list(
    label = label,
    protocol = protocol,
    bin_mode = bin_mode,
    repetitions = repetitions,
    kind = kind,
    values = values,
    imaginary = imaginary,
    counts = counts,
    occurrences = occurrences,
    trace_ends = trace_ends
  )
}

# Room for what a program acquires, by name.
# name: Zero-terminated.
# index: The number the program refers to it by, or null for the cluster to pick one.
QraceControlAcquisitionSpec <- function(name = NULL, num_bins = NULL, index = NULL) {
  list(name = name, num_bins = num_bins, index = index)
}

# The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
# those of path 1 (Q). A list of none may be null, with a length of 0.
QraceControlChannelMap <- function(path0 = NULL, path1 = NULL) {
  list(path0 = path0, path1 = path1)
}

# A complex number.
QraceControlComplex <- function(re = NULL, im = NULL) {
  list(re = re, im = im)
}

# A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
# such as `amp180`. `kind`, a `QraceControlOverrideKind`, says which of the values it is.
# name: Zero-terminated.
# text: Zero-terminated, or null if `kind` is not `QRACE_CONTROL_OVERRIDE_TEXT`.
QraceControlDeviceOverride <- function(name = NULL, kind = NULL, number = NULL, text = NULL, flag = NULL) {
  list(name = name, kind = kind, number = number, text = text, flag = flag)
}

# Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
# labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
# before it ends, or at the start of the schedule for the first.
# label: The name others refer to it by, or null.
# ref_op: The label of the operation it is placed against, or null for the one before it.
# ref_pt: A `QraceControlReferencePoint`, or 0 for the end.
# ref_pt_new: A `QraceControlReferencePoint`, or 0 for the start.
QraceControlPlacement <- function(
  label = NULL,
  rel_time = NULL,
  ref_op = NULL,
  ref_pt = NULL,
  ref_pt_new = NULL
) {
  list(label = label, rel_time = rel_time, ref_op = ref_op, ref_pt = ref_pt, ref_pt_new = ref_pt_new)
}

# One more place an operation may go: as `QraceControlPlacement`, from the operation labelled
# `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
# the latest of its places.
QraceControlTimingConstraint <- function(
  rel_time = NULL,
  ref_schedulable = NULL,
  ref_pt = NULL,
  ref_pt_new = NULL
) {
  list(rel_time = rel_time, ref_schedulable = ref_schedulable, ref_pt = ref_pt, ref_pt_new = ref_pt_new)
}

# A waveform or a weight of a sequence, by name.
# name: Zero-terminated.
# data: The samples, each between -1 and 1; null if `length` is 0.
# index: The number the program refers to it by, or null for the cluster to pick one.
QraceControlWaveform <- function(name = NULL, data = NULL, index = NULL) {
  list(name = name, data = data, index = index)
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_acquisitions_free <- function(handle) {
  invisible(.Call(C_qrace_control_acquisitions_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_channels_free <- function(handle) {
  invisible(.Call(C_qrace_control_channels_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_cluster_instructions_free <- function(handle) {
  invisible(.Call(C_qrace_control_cluster_instructions_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_compiled_instructions_free <- function(handle) {
  invisible(.Call(C_qrace_control_compiled_instructions_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_conversion_options_free <- function(handle) {
  invisible(.Call(C_qrace_control_conversion_options_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_device_config_free <- function(handle) {
  invisible(.Call(C_qrace_control_device_config_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_hardware_config_free <- function(handle) {
  invisible(.Call(C_qrace_control_hardware_config_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_numbers_free <- function(handle) {
  invisible(.Call(C_qrace_control_numbers_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_operation_free <- function(handle) {
  invisible(.Call(C_qrace_control_operation_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_outputs_free <- function(handle) {
  invisible(.Call(C_qrace_control_outputs_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_qblox_close <- function(handle) {
  invisible(.Call(C_qrace_control_qblox_close, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_ramp_control_free <- function(handle) {
  invisible(.Call(C_qrace_control_ramp_control_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_results_free <- function(handle) {
  invisible(.Call(C_qrace_control_results_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_run_control_free <- function(handle) {
  invisible(.Call(C_qrace_control_run_control_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_schedule_free <- function(handle) {
  invisible(.Call(C_qrace_control_schedule_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_schedule_builder_free <- function(handle) {
  invisible(.Call(C_qrace_control_schedule_builder_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_sequence_free <- function(handle) {
  invisible(.Call(C_qrace_control_sequence_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_sequencer_report_free <- function(handle) {
  invisible(.Call(C_qrace_control_sequencer_report_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_spi_rack_close <- function(handle) {
  invisible(.Call(C_qrace_control_spi_rack_close, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_control_timed_schedule_free <- function(handle) {
  invisible(.Call(C_qrace_control_timed_schedule_free, handle))
}

# Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
# strings. Its pointers are valid until the acquisitions are freed.
qrace_control_acquisitions_get <- function(acquisitions, index) {
  qrace_control_check(.Call(C_qrace_control_acquisitions_get, acquisitions, index))
}

# Writes to `*count` how many acquisitions there are.
qrace_control_acquisitions_get_count <- function(acquisitions) {
  qrace_control_check(.Call(C_qrace_control_acquisitions_get_count, acquisitions))
}

# Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
# freed.
qrace_control_channels_get <- function(channels) {
  qrace_control_check(.Call(C_qrace_control_channels_get, channels))
}

# Reads one cluster's instructions from JSON, as `qrace_control_cluster_instructions_to_json` writes them.
# An attribute they do not have, or one of the wrong type, is `QRACE_CONTROL_INVALID_INPUT`. Free them with
# `qrace_control_cluster_instructions_free`.
qrace_control_cluster_instructions_read <- function(text, format) {
  qrace_control_check(.Call(C_qrace_control_cluster_instructions_read, text, format))
}

# Writes one cluster's instructions to `*json`. Free it with `qrace_control_free_string`.
qrace_control_cluster_instructions_to_json <- function(instructions) {
  qrace_control_check(.Call(C_qrace_control_cluster_instructions_to_json, instructions))
}

# Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
#
# `options` is null, or as for `qrace_control_convert_to_schedule`. On success `*compiled` is a handle to
# free with `qrace_control_compiled_instructions_free`; on failure it is null.
qrace_control_compile <- function(qasm, device, hardware, repetitions, options) {
  qrace_control_check(.Call(C_qrace_control_compile, qasm, device, hardware, repetitions, options))
}

# Compiles a schedule of gates and pulse-level operations to a timed schedule, which
# `qrace_control_qblox_compile` takes.
#
# On success `*timed` is a handle to free with `qrace_control_timed_schedule_free`; on failure it is null.
qrace_control_compile_to_device <- function(schedule, device) {
  qrace_control_check(.Call(C_qrace_control_compile_to_device, schedule, device))
}

# Writes to `*instructions` a handle of the instructions of the cluster `name`, which
# `qrace_control_qblox_prepare` takes. Free it with `qrace_control_cluster_instructions_free`. Fails with
# `QRACE_CONTROL_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
qrace_control_compiled_instructions_get_cluster <- function(compiled, name) {
  qrace_control_check(.Call(C_qrace_control_compiled_instructions_get_cluster, compiled, name))
}

# Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
# `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
# to. The string is valid until the instructions are freed.
qrace_control_compiled_instructions_get_generic <- function(compiled, index) {
  qrace_control_check(.Call(C_qrace_control_compiled_instructions_get_generic, compiled, index))
}

# Writes to `*count` how many settings there are of the local oscillators outside the clusters.
qrace_control_compiled_instructions_get_generic_count <- function(compiled) {
  qrace_control_check(.Call(C_qrace_control_compiled_instructions_get_generic_count, compiled))
}

# Writes to `*name` the name of the cluster at `index`, from 0, which
# `qrace_control_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
# freed.
qrace_control_compiled_instructions_get_name <- function(compiled, index) {
  qrace_control_check(.Call(C_qrace_control_compiled_instructions_get_name, compiled, index))
}

# Writes to `*count` how many clusters were compiled for.
qrace_control_compiled_instructions_get_name_count <- function(compiled) {
  qrace_control_check(.Call(C_qrace_control_compiled_instructions_get_name_count, compiled))
}

# Writes compiled instructions to `*json`: an object from cluster name to that cluster's
# instructions, and beside them, under `generic`, what to set the local oscillators outside the
# clusters to, if any. Free it with `qrace_control_free_string`.
qrace_control_compiled_instructions_to_json <- function(compiled) {
  qrace_control_check(.Call(C_qrace_control_compiled_instructions_to_json, compiled))
}

# Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
#
# `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
# them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
# and `options` is null or those it was compiled with. On success `*outputs` is a handle to
# free with `qrace_control_outputs_free`; on failure it is null.
qrace_control_compute_outputs <- function(qasm, options, results, repetitions) {
  qrace_control_check(.Call(C_qrace_control_compute_outputs, qasm, options, results, repetitions))
}

# Gives an `input` of the program that is a `bool`, or an array of them.
#
# With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
# array of those dimensions, each at least 1, whose values are given one after the other, the
# last dimension varying fastest, and `count` of them is the product of the dimensions. A name
# that was given before is `QRACE_CONTROL_INVALID_INPUT`.
qrace_control_conversion_options_add_bools <- function(options, name, values, dimensions) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_add_bools, options, name, values, dimensions))
}

# Gives an `input` of the program that is a number, a duration in seconds among them, or an
# array of them, as `qrace_control_conversion_options_add_bools` does a `bool`. A value that is not finite
# is `QRACE_CONTROL_INVALID_INPUT`.
qrace_control_conversion_options_add_floats <- function(options, name, values, dimensions) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_add_floats, options, name, values, dimensions))
}

# Gives the text of a file the program includes, by the name it is included as. A name that was
# given before is `QRACE_CONTROL_INVALID_INPUT`.
qrace_control_conversion_options_add_include <- function(options, name, text) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_add_include, options, name, text))
}

# Gives an `input` of the program that is a whole number, or an array of them, as
# `qrace_control_conversion_options_add_bools` does a `bool`.
qrace_control_conversion_options_add_integers <- function(options, name, values, dimensions) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_add_integers, options, name, values, dimensions))
}

# Makes conversion options with nothing in them, to be given what a program takes with the
# functions below. On success `*options` is a handle to free with `qrace_control_conversion_options_free`;
# on failure it is null.
qrace_control_conversion_options_new <- function() {
  qrace_control_check(.Call(C_qrace_control_conversion_options_new))
}

# Gives the device the program is for, which says how long its gates take: a `durationof` or a
# `stretch` of them needs it, to be converted or to have its outputs worked out. `qrace_control_compile`
# uses the device it compiles for, whatever is given here. The options keep a copy.
qrace_control_conversion_options_set_device <- function(options, device) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_set_device, options, device))
}

# Says how a `for` over a range is converted whose passes differ only in what a loop of the
# instrument can step: `strategy` is a `QraceControlLoopStrategy`. It is such a loop unless the
# strategy is `QRACE_CONTROL_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
qrace_control_conversion_options_set_loop_strategy <- function(options, strategy) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_set_loop_strategy, options, strategy))
}

# Sets the most operations the schedule may have; a program that needs more is
# `QRACE_CONTROL_STATUS_UNSUPPORTED`.
qrace_control_conversion_options_set_max_operations <- function(options, max_operations) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_set_max_operations, options, max_operations))
}

# Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
# options.
qrace_control_conversion_options_set_time_step <- function(options, time_step) {
  qrace_control_check(.Call(C_qrace_control_conversion_options_set_time_step, options, time_step))
}

# Converts an OpenQASM 3 program to a schedule of gates that is run once, which
# `qrace_control_compile_to_device` takes.
#
# `options` is null, or the values of the program's inputs and the files it includes. On success
# `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
qrace_control_convert_to_schedule <- function(qasm, options) {
  qrace_control_check(.Call(C_qrace_control_convert_to_schedule, qasm, options))
}

# Reads a device configuration from JSON or YAML text, as `qrace_control_hardware_config_read` reads a
# hardware configuration. Free it with `qrace_control_device_config_free`.
qrace_control_device_config_read <- function(text, format) {
  qrace_control_check(.Call(C_qrace_control_device_config_read, text, format))
}

# Writes a device configuration to `*json`. Free it with `qrace_control_free_string`.
qrace_control_device_config_to_json <- function(config) {
  qrace_control_check(.Call(C_qrace_control_device_config_to_json, config))
}

# Writes the version of the library that is loaded to `*version`, as `2027.1.8`. It may be
# another than the one a program was compiled with. Free it with `qrace_control_free_string`.
qrace_control_get_version <- function() {
  qrace_control_check(.Call(C_qrace_control_get_version))
}

# Reads a hardware configuration from JSON or YAML text.
#
# On success `*config` is a handle to free with `qrace_control_hardware_config_free`; on failure it is
# null. A configuration with an attribute it should not have, one of the wrong type or one out of
# its range is `QRACE_CONTROL_INVALID_INPUT`.
qrace_control_hardware_config_read <- function(text, format) {
  qrace_control_check(.Call(C_qrace_control_hardware_config_read, text, format))
}

# Writes a hardware configuration to `*json`. Free it with `qrace_control_free_string`.
qrace_control_hardware_config_to_json <- function(config) {
  qrace_control_check(.Call(C_qrace_control_hardware_config_to_json, config))
}

# Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
# the numbers are freed, and null if there are none.
qrace_control_numbers_get <- function(numbers) {
  qrace_control_check(.Call(C_qrace_control_numbers_get, numbers))
}

# Makes an operation that does `body` only if the measurements with the `labels`, one at least,
# came to 1 as `operator`, a `QraceControlTriggerOperator`, says: with one label, if its last
# measurement came to 1. The body is copied.
qrace_control_operation_conditional <- function(body, labels, operator) {
  qrace_control_check(.Call(C_qrace_control_operation_conditional, body, labels, operator))
}

# Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
# `acq_label` and `average_segment_repetitions` are as for `qrace_control_operation_measure`.
qrace_control_operation_conditional_reset <- function(qubit, acq_label, average_segment_repetitions) {
  qrace_control_check(.Call(
    C_qrace_control_operation_conditional_reset,
    qubit,
    acq_label,
    average_segment_repetitions
  ))
}

# Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
# duration if it is null. The clock is not optional.
qrace_control_operation_drag_pulse <- function(amplitude, beta, duration, port, clock, sigma, phase) {
  qrace_control_check(.Call(
    C_qrace_control_operation_drag_pulse,
    amplitude,
    beta,
    duration,
    port,
    clock,
    sigma,
    phase
  ))
}

# Makes a gate that is no more than its qubits: `qubits` are one for
# a gate on one qubit, the control and the target for `QRACE_CONTROL_GATE_CZ` and `QRACE_CONTROL_GATE_CNOT`, and
# one or more for `QRACE_CONTROL_GATE_H` and `QRACE_CONTROL_GATE_RESET`. `overrides` replace values of the device
# configuration for this gate.
#
# On success `*operation` is a handle to free with `qrace_control_operation_free`; on failure it is null.
# Each function that makes an operation does so, and fails with `QRACE_CONTROL_INVALID_INPUT` for a value
# the operation cannot have.
qrace_control_operation_gate <- function(gate, qubits, overrides) {
  qrace_control_check(.Call(C_qrace_control_operation_gate, gate, qubits, overrides))
}

# Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
qrace_control_operation_gauss_pulse <- function(amplitude, duration, port, clock, sigma, phase) {
  qrace_control_check(.Call(
    C_qrace_control_operation_gauss_pulse,
    amplitude,
    duration,
    port,
    clock,
    sigma,
    phase
  ))
}

# Makes nothing, for `duration` seconds.
qrace_control_operation_idle_pulse <- function(duration) {
  qrace_control_check(.Call(C_qrace_control_operation_idle_pulse, duration))
}

# Makes an integration of the input against weights: real ones for each path, spread evenly
# over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
# weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
qrace_control_operation_iq_integration <- function(
  port,
  clock,
  duration,
  acq_label,
  weights_a,
  weights_b,
  average_segment_repetitions
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_iq_integration,
    port,
    clock,
    duration,
    acq_label,
    weights_a,
    weights_b,
    average_segment_repetitions
  ))
}

# Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
# a `QraceControlLoopStrategy`, says. The body is copied.
qrace_control_operation_loop <- function(body, repetitions, strategy) {
  qrace_control_check(.Call(C_qrace_control_operation_loop, body, repetitions, strategy))
}

# Makes a digital output high for a while.
qrace_control_operation_marker_pulse <- function(duration, port, clock, fine_start_delay, fine_end_delay) {
  qrace_control_check(.Call(
    C_qrace_control_operation_marker_pulse,
    duration,
    port,
    clock,
    fine_start_delay,
    fine_end_delay
  ))
}

# Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
# null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
# if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
# false. `feedback_trigger_label` is the name its result is sent under to a conditional
# operation, or null.
qrace_control_operation_measure <- function(
  qubits,
  acq_label,
  acq_protocol,
  average_segment_repetitions,
  feedback_trigger_label,
  overrides
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_measure,
    qubits,
    acq_label,
    acq_protocol,
    average_segment_repetitions,
    feedback_trigger_label,
    overrides
  ))
}

# Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
# pulse, interpolated onto the instrument's time grid as `interpolation`, a
# `QraceControlInterpolation`, says. `amplitude` scales them; null is 1.
qrace_control_operation_numerical_pulse <- function(
  samples,
  t_samples,
  port,
  clock,
  amplitude,
  interpolation,
  phase
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_numerical_pulse,
    samples,
    t_samples,
    port,
    clock,
    amplitude,
    interpolation,
    phase
  ))
}

# Makes a line from zero to the amplitude.
qrace_control_operation_ramp_pulse <- function(amplitude, duration, port, clock, phase) {
  qrace_control_check(.Call(C_qrace_control_operation_ramp_pulse, amplitude, duration, port, clock, phase))
}

# Makes a reading of the phase a clock has by then, under a name.
qrace_control_operation_read_clock_phase <- function(clock, reading) {
  qrace_control_check(.Call(C_qrace_control_operation_read_clock_phase, clock, reading))
}

# Makes a reset of the phase of a clock to 0.
qrace_control_operation_reset_clock_phase <- function(clock) {
  qrace_control_check(.Call(C_qrace_control_operation_reset_clock_phase, clock))
}

# Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
qrace_control_operation_rxy <- function(theta, phi, qubit, overrides) {
  qrace_control_check(.Call(C_qrace_control_operation_rxy, theta, phi, qubit, overrides))
}

# Makes a rotation by `theta` about z.
qrace_control_operation_rz <- function(theta, qubit, overrides) {
  qrace_control_check(.Call(C_qrace_control_operation_rz, theta, qubit, overrides))
}

# Makes a schedule an operation of another, done as one. It is copied.
qrace_control_operation_schedule <- function(schedule) {
  qrace_control_check(.Call(C_qrace_control_operation_schedule, schedule))
}

# Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
qrace_control_operation_set_clock_frequency <- function(clock, frequency) {
  qrace_control_check(.Call(C_qrace_control_operation_set_clock_frequency, clock, frequency))
}

# Makes a setting of the phase of a clock, whatever it was shifted by before.
qrace_control_operation_set_clock_phase <- function(phase, clock) {
  qrace_control_check(.Call(C_qrace_control_operation_set_clock_phase, phase, clock))
}

# Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
# readings times its factor.
qrace_control_operation_set_clock_phase_by_readings <- function(phase, clock, names, factors) {
  qrace_control_check(.Call(
    C_qrace_control_operation_set_clock_phase_by_readings,
    phase,
    clock,
    names,
    factors
  ))
}

# Makes a shift of the phase of a clock.
qrace_control_operation_shift_clock_phase <- function(phase_shift, clock) {
  qrace_control_check(.Call(C_qrace_control_operation_shift_clock_phase, phase_shift, clock))
}

# Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
# readings times its factor.
qrace_control_operation_shift_clock_phase_by_readings <- function(phase_shift, clock, names, factors) {
  qrace_control_check(.Call(
    C_qrace_control_operation_shift_clock_phase_by_readings,
    phase_shift,
    clock,
    names,
    factors
  ))
}

# Makes a square with Hann-shaped edges.
qrace_control_operation_soft_square_pulse <- function(amplitude, duration, port, clock, phase) {
  qrace_control_check(.Call(
    C_qrace_control_operation_soft_square_pulse,
    amplitude,
    duration,
    port,
    clock,
    phase
  ))
}

# Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
# that has a default clock.
qrace_control_operation_square_pulse <- function(amplitude, duration, port, clock, phase) {
  qrace_control_check(.Call(C_qrace_control_operation_square_pulse, amplitude, duration, port, clock, phase))
}

# Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
# is given in the first pass, and `step` more in each pass after it. The parameter is the
# amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
# `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
# copied.
qrace_control_operation_stepped <- function(operation, step) {
  qrace_control_check(.Call(C_qrace_control_operation_stepped, operation, step))
}

# Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
# which compiling for a device solves.
qrace_control_operation_stretch_delay <- function(duration, names, factors) {
  qrace_control_check(.Call(C_qrace_control_operation_stretch_delay, duration, names, factors))
}

# Makes a point where lines meet, which the lines with a stretch end at.
qrace_control_operation_synchronize <- function() {
  qrace_control_check(.Call(C_qrace_control_operation_synchronize))
}

# Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
# compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
# to a conditional operation, or null.
qrace_control_operation_thresholded_iq_integration <- function(
  port,
  clock,
  duration,
  acq_label,
  acq_rotation,
  acq_threshold,
  average_segment_repetitions,
  feedback_trigger_label
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_thresholded_iq_integration,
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

# Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
# `feedback_trigger_condition`, a `QraceControlTriggerCondition`, names.
qrace_control_operation_thresholded_trigger_count <- function(
  port,
  clock,
  duration,
  threshold,
  feedback_trigger_condition,
  acq_label,
  average_segment_repetitions,
  feedback_trigger_label
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_thresholded_trigger_count,
    port,
    clock,
    duration,
    threshold,
    feedback_trigger_condition,
    acq_label,
    average_segment_repetitions,
    feedback_trigger_label
  ))
}

# Makes the mark of the instant that time tags with `QRACE_CONTROL_TIME_REF_TIMESTAMP` are counted from.
qrace_control_operation_timestamp <- function(port, clock) {
  qrace_control_check(.Call(C_qrace_control_operation_timestamp, port, clock))
}

# Makes a record of the time of one trigger on an input: the one `time_source`, a
# `QraceControlTimeSource`, names, counted from what `time_ref`, a `QraceControlTimeRef`, names. A null clock is
# `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
# trigger the time is counted from with `QRACE_CONTROL_TIME_REF_PORT`, and null otherwise.
qrace_control_operation_timetag <- function(
  duration,
  port,
  clock,
  acq_label,
  average_segment_repetitions,
  time_source,
  time_ref,
  time_ref_port,
  fine_start_delay,
  fine_end_delay
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_timetag,
    duration,
    port,
    clock,
    acq_label,
    average_segment_repetitions,
    time_source,
    time_ref,
    time_ref_port,
    fine_start_delay,
    fine_end_delay
  ))
}

# Makes a record of the times of all the triggers on an input, as `qrace_control_operation_timetag`
# counts them.
qrace_control_operation_timetag_trace <- function(
  duration,
  port,
  clock,
  acq_label,
  time_ref,
  time_ref_port,
  fine_start_delay,
  fine_end_delay
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_timetag_trace,
    duration,
    port,
    clock,
    acq_label,
    time_ref,
    time_ref_port,
    fine_start_delay,
    fine_end_delay
  ))
}

# Makes a recording of the raw input.
qrace_control_operation_trace <- function(duration, port, clock, acq_label) {
  qrace_control_check(.Call(C_qrace_control_operation_trace, duration, port, clock, acq_label))
}

# Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
# the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
# nanosecond.
qrace_control_operation_trigger_count <- function(
  port,
  clock,
  duration,
  acq_label,
  average_segment_repetitions,
  fine_start_delay,
  fine_end_delay
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_trigger_count,
    port,
    clock,
    duration,
    acq_label,
    average_segment_repetitions,
    fine_start_delay,
    fine_end_delay
  ))
}

# Makes a count of the triggers on an input that keeps how many repetitions had each count.
qrace_control_operation_trigger_count_distribution <- function(
  port,
  clock,
  duration,
  acq_label,
  fine_start_delay,
  fine_end_delay
) {
  qrace_control_check(.Call(
    C_qrace_control_operation_trigger_count_distribution,
    port,
    clock,
    duration,
    acq_label,
    fine_start_delay,
    fine_end_delay
  ))
}

# Makes a constant output level, which holds until it is set again.
qrace_control_operation_voltage_offset <- function(offset_path_i, offset_path_q, port, clock) {
  qrace_control_check(.Call(
    C_qrace_control_operation_voltage_offset,
    offset_path_i,
    offset_path_q,
    port,
    clock
  ))
}

# Writes to `*output` the output at `index`, from 0; they are in the order of their names as
# strings. Its pointers are valid until the outputs are freed.
qrace_control_outputs_get <- function(outputs, index) {
  qrace_control_check(.Call(C_qrace_control_outputs_get, outputs, index))
}

# Writes to `*count` how many outputs there are.
qrace_control_outputs_get_count <- function(outputs) {
  qrace_control_check(.Call(C_qrace_control_outputs_get_count, outputs))
}

# Reads what a program, and the files it includes, declare, without converting it.
#
# `options` is null, or gives the files the program includes. `*json` becomes an object of
# `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
# `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
# `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
# Free it with
# `qrace_control_free_string`.
qrace_control_qasm_inspect <- function(qasm, options) {
  qrace_control_check(.Call(C_qrace_control_qasm_inspect, qasm, options))
}

# Parses an OpenQASM 3 program.
#
# `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
# an object with its type under `node`. Free it with `qrace_control_free_string`.
qrace_control_qasm_parse <- function(qasm) {
  qrace_control_check(.Call(C_qrace_control_qasm_parse, qasm))
}

# Arms the sequencers of prepared instructions, to be started by
# `qrace_control_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
# and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
# when each is armed before any is started.
qrace_control_qblox_arm <- function(cluster, instructions) {
  qrace_control_check(.Call(C_qrace_control_qblox_arm, cluster, instructions))
}

# Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
qrace_control_qblox_arm_sequencer <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_arm_sequencer, cluster, slot, sequencer))
}

# Empties the cluster's error queue. Fails with `QRACE_CONTROL_INSTRUMENT_ERROR` if it held anything.
qrace_control_qblox_check_error_queue <- function(cluster) {
  qrace_control_check(.Call(C_qrace_control_qblox_check_error_queue, cluster))
}

# Compiles a timed schedule for the Qblox clusters of a hardware configuration.
#
# On success `*compiled` is a handle to free with `qrace_control_compiled_instructions_free`; on failure it
# is null. `qrace_control_compiled_instructions_get_cluster` gives the instructions of each cluster.
qrace_control_qblox_compile <- function(schedule, hardware) {
  qrace_control_check(.Call(C_qrace_control_qblox_compile, schedule, hardware))
}

# Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
#
# `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
# On success `*cluster` is a handle to close with `qrace_control_qblox_close`; on failure it is null.
qrace_control_qblox_connect <- function(address, timeout_ms) {
  qrace_control_check(.Call(C_qrace_control_qblox_connect, address, timeout_ms))
}

# Clears what a sequencer acquired, keeping its acquisitions.
qrace_control_qblox_delete_acquisition_data <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_delete_acquisition_data, cluster, slot, sequencer))
}

# Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
# `qrace_control_qblox_get_channel_map` does for outputs. Readout modules only.
qrace_control_qblox_get_acquisition_channel_map <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_acquisition_channel_map, cluster, slot, sequencer))
}

# Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
# which `qrace_control_acquisitions_get_count` and `qrace_control_acquisitions_get` read as arrays. Free it with
# `qrace_control_acquisitions_free`; on failure it is null.
qrace_control_qblox_get_acquisitions <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_acquisitions, cluster, slot, sequencer))
}

# Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
# `qrace_control_channels_get` reads. Free it with `qrace_control_channels_free`; on failure it is null.
qrace_control_qblox_get_channel_map <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_channel_map, cluster, slot, sequencer))
}

# Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
# valid until the cluster is closed.
qrace_control_qblox_get_identity <- function(cluster) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_identity, cluster))
}

# Writes to `*json` the configuration of a channel of a QTM. Free it with `qrace_control_free_string`.
# Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that is not a QTM.
qrace_control_qblox_get_io_channel_config <- function(cluster, slot, channel) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_io_channel_config, cluster, slot, channel))
}

# Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
# JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
# channel's `scope_mode` says. Free it with `qrace_control_free_string`.
qrace_control_qblox_get_io_channel_scope_data <- function(cluster, slot, channel) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_io_channel_scope_data, cluster, slot, channel))
}

# Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
# valid until the cluster is closed.
qrace_control_qblox_get_module <- function(cluster, index) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_module, cluster, index))
}

# Writes to `*count` how many modules were in the cluster when it was connected to.
qrace_control_qblox_get_module_count <- function(cluster) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_module_count, cluster))
}

# Writes a setting of a module to `*value`. The parameters are those of
# `qrace_control_qblox_set_module_parameter`.
qrace_control_qblox_get_module_parameter <- function(cluster, slot, parameter, index) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_module_parameter, cluster, slot, parameter, index))
}

# Writes to `*results` a handle of what a run of the instructions measured, by acquisition
# label, which `qrace_control_results_get_count` and `qrace_control_results_get` read as arrays. Call it after
# `qrace_control_qblox_wait_done`. Free it with `qrace_control_results_free`; on failure it is null.
qrace_control_qblox_get_results <- function(cluster, instructions) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_results, cluster, instructions))
}

# Writes to `*control` a handle to what stops the run of the cluster. Free it with
# `qrace_control_run_control_free`; on failure it is null.
#
# Ask for it before the run is waited for: the cluster is used by one thread at a time. The
# control is then used from another thread.
qrace_control_qblox_get_run_control <- function(cluster) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_run_control, cluster))
}

# Writes to `*json` the configuration of a readout module's scope, which records raw input.
# Free it with `qrace_control_free_string`. Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that does not
# acquire.
qrace_control_qblox_get_scope_config <- function(cluster, slot) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_scope_config, cluster, slot))
}

# Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
# with `qrace_control_free_string`.
qrace_control_qblox_get_sequencer_config <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_sequencer_config, cluster, slot, sequencer))
}

# Writes to `*report` a handle of a sequencer's status, state and flags, which
# `qrace_control_sequencer_report_get` reads. Free it with `qrace_control_sequencer_report_free`; on failure it is
# null.
qrace_control_qblox_get_sequencer_status <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_get_sequencer_status, cluster, slot, sequencer))
}

# Joins the bits of a register into one number for each repetition: bit `k` of the number is
# what `register[k]` was measured as.
#
# `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
# them; arrays a kind of values does not use may be null. `register` is the name of a register of
# bits, or of one bit. On success `*numbers` is a handle, which `qrace_control_numbers_get` reads, to free
# with `qrace_control_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
# kind of values its protocol and bin mode do not have, or whose label is given twice is
# `QRACE_CONTROL_INVALID_INPUT`, as is what is not a bit of the register.
qrace_control_qblox_join_bits <- function(results, register) {
  qrace_control_check(.Call(C_qrace_control_qblox_join_bits, results, register))
}

# Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
# program, waveforms, weights and acquisitions.
qrace_control_qblox_prepare <- function(cluster, instructions) {
  qrace_control_check(.Call(C_qrace_control_qblox_prepare, cluster, instructions))
}

# Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
qrace_control_qblox_set_acquisition_channel_map <- function(cluster, slot, sequencer, map) {
  qrace_control_check(.Call(C_qrace_control_qblox_set_acquisition_channel_map, cluster, slot, sequencer, map))
}

# Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
qrace_control_qblox_set_channel_map <- function(cluster, slot, sequencer, map) {
  qrace_control_check(.Call(C_qrace_control_qblox_set_channel_map, cluster, slot, sequencer, map))
}

# Sets a setting of a module that is one number. `index` says which output, input or oscillator
# of the module.
qrace_control_qblox_set_module_parameter <- function(cluster, slot, parameter, index, value) {
  qrace_control_check(.Call(C_qrace_control_qblox_set_module_parameter, cluster, slot, parameter, index, value))
}

# Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
qrace_control_qblox_set_reference_source <- function(cluster, is_internal) {
  qrace_control_check(.Call(C_qrace_control_qblox_set_reference_source, cluster, is_internal))
}

# Starts the sequencers of prepared instructions together: `qrace_control_qblox_arm`, then
# `qrace_control_qblox_start_all_sequencers`.
qrace_control_qblox_start <- function(cluster, instructions) {
  qrace_control_check(.Call(C_qrace_control_qblox_start, cluster, instructions))
}

# Starts every armed sequencer of every module together.
qrace_control_qblox_start_all_sequencers <- function(cluster) {
  qrace_control_check(.Call(C_qrace_control_qblox_start_all_sequencers, cluster))
}

# Starts an armed sequencer.
qrace_control_qblox_start_sequencer <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_start_sequencer, cluster, slot, sequencer))
}

# Stops every sequencer of every module, armed ones included.
qrace_control_qblox_stop_all_sequencers <- function(cluster) {
  qrace_control_check(.Call(C_qrace_control_qblox_stop_all_sequencers, cluster))
}

# Stops a sequencer.
qrace_control_qblox_stop_sequencer <- function(cluster, slot, sequencer) {
  qrace_control_check(.Call(C_qrace_control_qblox_stop_sequencer, cluster, slot, sequencer))
}

# Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
# `qrace_control_qblox_get_acquisitions` finds it.
qrace_control_qblox_store_scope_acquisition <- function(cluster, slot, sequencer, name) {
  qrace_control_check(.Call(C_qrace_control_qblox_store_scope_acquisition, cluster, slot, sequencer, name))
}

# Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
# `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
# set it to. Fails with `QRACE_CONTROL_INVALID_INPUT` if the configuration has no such value.
qrace_control_qblox_update_io_channel_config <- function(cluster, slot, channel, changes_json) {
  qrace_control_check(.Call(
    C_qrace_control_qblox_update_io_channel_config,
    cluster,
    slot,
    channel,
    changes_json
  ))
}

# Sets some values of a scope's configuration, as `qrace_control_qblox_update_sequencer_config` does
# for a sequencer.
qrace_control_qblox_update_scope_config <- function(cluster, slot, changes_json) {
  qrace_control_check(.Call(C_qrace_control_qblox_update_scope_config, cluster, slot, changes_json))
}

# Sets some values of a sequencer's configuration and leaves the rest as it is.
#
# `changes_json` is an object: each key is a JSON pointer into the configuration, such as
# `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `QRACE_CONTROL_INVALID_INPUT` if
# the configuration has no such value.
qrace_control_qblox_update_sequencer_config <- function(cluster, slot, sequencer, changes_json) {
  qrace_control_check(.Call(
    C_qrace_control_qblox_update_sequencer_config,
    cluster,
    slot,
    sequencer,
    changes_json
  ))
}

# Replaces the sequence of a sequencer.
qrace_control_qblox_upload_sequence <- function(cluster, slot, sequencer, sequence) {
  qrace_control_check(.Call(C_qrace_control_qblox_upload_sequence, cluster, slot, sequencer, sequence))
}

# Waits until every sequencer of the instructions has stopped. Fails with `QRACE_CONTROL_TIMEOUT`
# if one is still running after `timeout_ms`, with `QRACE_CONTROL_INSTRUMENT_ERROR` if one stopped on an
# error, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
qrace_control_qblox_wait_done <- function(cluster, instructions, timeout_ms) {
  qrace_control_check(.Call(C_qrace_control_qblox_wait_done, cluster, instructions, timeout_ms))
}

# Waits until a sequencer is no longer running, then writes its status to `*report` as
# `qrace_control_qblox_get_sequencer_status` does. Fails with `QRACE_CONTROL_TIMEOUT` if it is still running after
# `timeout_ms`, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
qrace_control_qblox_wait_for_sequencer <- function(cluster, slot, sequencer, timeout_ms) {
  qrace_control_check(.Call(C_qrace_control_qblox_wait_for_sequencer, cluster, slot, sequencer, timeout_ms))
}

# Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
# that has a ramp, or `qrace_control_spi_rack_set_dacs_zero`.
qrace_control_ramp_control_is_ramping <- function(control) {
  qrace_control_check(.Call(C_qrace_control_ramp_control_is_ramping, control))
}

# Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
# on, and the call that ramps returns `QRACE_CONTROL_STOPPED`. `qrace_control_spi_rack_set_dacs_zero` is stopped
# as a whole. Does nothing if no ramp is under way.
qrace_control_ramp_control_stop <- function(control) {
  qrace_control_check(.Call(C_qrace_control_ramp_control_stop, control))
}

# Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
# in their order as strings. Its pointers are valid until the results are freed.
qrace_control_results_get <- function(results, index) {
  qrace_control_check(.Call(C_qrace_control_results_get, results, index))
}

# Writes to `*count` how many acquisition labels the results hold.
qrace_control_results_get_count <- function(results) {
  qrace_control_check(.Call(C_qrace_control_results_get_count, results))
}

# Stops the run that was armed last: the call that waits for it stops every sequencer of the
# cluster and returns `QRACE_CONTROL_STOPPED`, and so does one that waits for it later. The next run is
# not stopped.
qrace_control_run_control_stop <- function(control) {
  qrace_control_check(.Call(C_qrace_control_run_control_stop, control))
}

# Adds an operation where `placement` says, or, if it is null, where the one before it ends.
# `constraints` are more places it may go. The operation is copied. The placement is checked
# here: a label another operation has is `QRACE_CONTROL_INVALID_INPUT`. That each label it is placed
# against is one an operation has is checked when the schedule is built.
qrace_control_schedule_builder_add <- function(builder, operation, placement, constraints) {
  qrace_control_check(.Call(C_qrace_control_schedule_builder_add, builder, operation, placement, constraints))
}

# Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
# left as it is, to add to and build again.
#
# On success `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
qrace_control_schedule_builder_build <- function(builder) {
  qrace_control_check(.Call(C_qrace_control_schedule_builder_build, builder))
}

# Starts a schedule called `name`, which may be null for none, run `repetitions` times.
#
# On success `*builder` is a handle to free with `qrace_control_schedule_builder_free`; on failure it is
# null.
qrace_control_schedule_builder_new <- function(name, repetitions) {
  qrace_control_check(.Call(C_qrace_control_schedule_builder_new, name, repetitions))
}

# Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
# configuration's.
qrace_control_schedule_builder_set_clock <- function(builder, clock, frequency) {
  qrace_control_check(.Call(C_qrace_control_schedule_builder_set_clock, builder, clock, frequency))
}

# Gives the schedule a length, in seconds: its operations end within it, and what follows it
# waits for all of it.
qrace_control_schedule_builder_set_duration <- function(builder, duration) {
  qrace_control_check(.Call(C_qrace_control_schedule_builder_set_duration, builder, duration))
}

# Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
# `clocks` and `operations`. Free it with `qrace_control_schedule_free`.
qrace_control_schedule_read <- function(text, format) {
  qrace_control_check(.Call(C_qrace_control_schedule_read, text, format))
}

# Writes a schedule to `*json`. Free it with `qrace_control_free_string`.
qrace_control_schedule_to_json <- function(schedule) {
  qrace_control_check(.Call(C_qrace_control_schedule_to_json, schedule))
}

# Makes a copy of a schedule that is run `repetitions` times, at least once. On success
# `*repeated` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
qrace_control_schedule_with_repetitions <- function(schedule, repetitions) {
  qrace_control_check(.Call(C_qrace_control_schedule_with_repetitions, schedule, repetitions))
}

# Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
# `qrace_control_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
# null.
#
# On success `*sequence` is a handle to free with `qrace_control_sequence_free`; on failure it is null. A
# program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
# a sample outside -1 to 1 are `QRACE_CONTROL_INVALID_INPUT`.
qrace_control_sequence_new <- function(program, waveforms, weights, acquisitions) {
  qrace_control_check(.Call(C_qrace_control_sequence_new, program, waveforms, weights, acquisitions))
}

# Reads what a sequencer runs from JSON, in the layout of qblox-instruments' sequence files:
# `program`, and `waveforms`, `weights` and `acquisitions` by name, each of which may be left
# out; one that is `null` counts as left out. It is checked as `qrace_control_sequence_new` checks it. An attribute a sequence lacks, a name that
# is given twice and a list where an object belongs are refused. Free it with
# `qrace_control_sequence_free`.
qrace_control_sequence_read <- function(text, format) {
  qrace_control_check(.Call(C_qrace_control_sequence_read, text, format))
}

# Writes to `*status` the status a report holds. Its pointers are valid until the report is
# freed.
qrace_control_sequencer_report_get <- function(report) {
  qrace_control_check(.Call(C_qrace_control_sequencer_report_get, report))
}

# Adds the couplers of an SPI configuration, to set the current of each by its name: the S4g that
# each is on, unless it was added before, and the ramp of its DAC. Nothing that the rack outputs
# changes. `spi_config` is the text of an `spi_config.toml`, which qrace-tuner reads too.
qrace_control_spi_rack_add_couplers <- function(rack, spi_config) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_add_couplers, rack, spi_config))
}

# Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
# Nothing they output changes. A module is added before its DACs are used.
qrace_control_spi_rack_add_spi_module <- function(rack, address, module_type) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_add_spi_module, rack, address, module_type))
}

# Makes a DAC go to each new value at once, which is how a DAC starts.
qrace_control_spi_rack_clear_ramp <- function(rack, module, dac) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_clear_ramp, rack, module, dac))
}

# Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
# unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
# the TCP socket of an emulated rack.
#
# `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
# handle to close with `qrace_control_spi_rack_close`; on failure it is null.
qrace_control_spi_rack_connect <- function(port, timeout_ms) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_connect, port, timeout_ms))
}

# Writes the positive and the negative battery voltage, in volts, to `*positive` and
# `*negative`.
qrace_control_spi_rack_get_battery_voltages <- function(rack) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_battery_voltages, rack))
}

# Writes the current, in amperes, that biases a coupler to `*current`.
qrace_control_spi_rack_get_coupler_current <- function(rack, coupler) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_coupler_current, rack, coupler))
}

# Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
qrace_control_spi_rack_get_current <- function(rack, module, dac) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_current, rack, module, dac))
}

# Writes the firmware version of the controller to `*text`, as plain text. Free it with
# `qrace_control_free_string`.
qrace_control_spi_rack_get_firmware_version <- function(rack) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_firmware_version, rack))
}

# Writes the modules that were added to `*modules`.
qrace_control_spi_rack_get_modules <- function(rack) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_modules, rack))
}

# Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
qrace_control_spi_rack_get_ramp <- function(rack, module, dac) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_ramp, rack, module, dac))
}

# Writes a handle to what stops the ramps of a rack to `*control`. Free it with
# `qrace_control_ramp_control_free`; on failure it is null.
#
# Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
# holds it until it is done. The control is then used from another thread.
qrace_control_spi_rack_get_ramp_control <- function(rack) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_ramp_control, rack))
}

# Writes the span of a DAC to `*span`.
qrace_control_spi_rack_get_span <- function(rack, module, dac) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_span, rack, module, dac))
}

# Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
qrace_control_spi_rack_get_stepsize <- function(rack, module, dac) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_stepsize, rack, module, dac))
}

# Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
qrace_control_spi_rack_get_temperature <- function(rack) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_temperature, rack))
}

# Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
qrace_control_spi_rack_get_voltage <- function(rack, module, dac) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_get_voltage, rack, module, dac))
}

# Sets the current, in amperes, that biases a coupler. It must be within the coupler's
# `max_current`, either way. This returns when the coupler's ramp is done.
qrace_control_spi_rack_set_coupler_current <- function(rack, coupler, current) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_set_coupler_current, rack, coupler, current))
}

# Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
# must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
# done.
qrace_control_spi_rack_set_current <- function(rack, module, dac, current) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_set_current, rack, module, dac, current))
}

# Sets every DAC of every module that was added to 0, each by its ramp if it has one.
qrace_control_spi_rack_set_dacs_zero <- function(rack) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_set_dacs_zero, rack))
}

# Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
# `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
# to cross the widest span of the module is taken for a mistake, and refused.
qrace_control_spi_rack_set_ramp <- function(rack, module, dac, rate, max_step) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_set_ramp, rack, module, dac, rate, max_step))
}

# Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
# hold that.
qrace_control_spi_rack_set_span <- function(rack, module, dac, span) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_set_span, rack, module, dac, span))
}

# Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
# be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
qrace_control_spi_rack_set_voltage <- function(rack, module, dac, voltage) {
  qrace_control_check(.Call(C_qrace_control_spi_rack_set_voltage, rack, module, dac, voltage))
}

# Reads a timed schedule from JSON. Free it with `qrace_control_timed_schedule_free`.
qrace_control_timed_schedule_read <- function(text, format) {
  qrace_control_check(.Call(C_qrace_control_timed_schedule_read, text, format))
}

# Writes a timed schedule to `*json`. Free it with `qrace_control_free_string`.
qrace_control_timed_schedule_to_json <- function(schedule) {
  qrace_control_check(.Call(C_qrace_control_timed_schedule_to_json, schedule))
}

