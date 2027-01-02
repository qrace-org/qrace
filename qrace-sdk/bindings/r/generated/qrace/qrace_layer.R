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
# Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

# The version of the library this was generated from.
QRACE_VERSION <- "2027.1.6"

# Gives back what a call gave, or stops if it failed.
qrace_check <- function(result) {
  if (inherits(result, "qrace_failure")) {
    stop(library_failure(result$status, result$message, result$line, result$column, result$detail))
  }
  result
}

# A complex number: a real and an imaginary part.
QraceComplex <- function(re = NULL, im = NULL) {
  list(re = re, im = im)
}

# Two qubits of a device that a gate can be on, whichever is the first.
QraceCoupling <- function(qubit1 = NULL, qubit2 = NULL) {
  list(qubit1 = qubit1, qubit2 = qubit2)
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_backend_free <- function(handle) {
  invisible(.Call(C_qrace_backend_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_backends_free <- function(handle) {
  invisible(.Call(C_qrace_backends_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_bookings_free <- function(handle) {
  invisible(.Call(C_qrace_bookings_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_circuits_free <- function(handle) {
  invisible(.Call(C_qrace_circuits_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_counts_free <- function(handle) {
  invisible(.Call(C_qrace_counts_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_draw_options_free <- function(handle) {
  invisible(.Call(C_qrace_draw_options_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_fitted_circuit_free <- function(handle) {
  invisible(.Call(C_qrace_fitted_circuit_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_gradient_free <- function(handle) {
  invisible(.Call(C_qrace_gradient_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_histogram_options_free <- function(handle) {
  invisible(.Call(C_qrace_histogram_options_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_histogram_runs_free <- function(handle) {
  invisible(.Call(C_qrace_histogram_runs_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_instructions_free <- function(handle) {
  invisible(.Call(C_qrace_instructions_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_job_free <- function(handle) {
  invisible(.Call(C_qrace_job_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_job_data_free <- function(handle) {
  invisible(.Call(C_qrace_job_data_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_job_result_free <- function(handle) {
  invisible(.Call(C_qrace_job_result_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_latex_options_free <- function(handle) {
  invisible(.Call(C_qrace_latex_options_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_measured_bits_free <- function(handle) {
  invisible(.Call(C_qrace_measured_bits_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_measured_state_free <- function(handle) {
  invisible(.Call(C_qrace_measured_state_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_noise_model_free <- function(handle) {
  invisible(.Call(C_qrace_noise_model_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_projects_free <- function(handle) {
  invisible(.Call(C_qrace_projects_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_provider_free <- function(handle) {
  invisible(.Call(C_qrace_provider_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_quantum_circuit_free <- function(handle) {
  invisible(.Call(C_qrace_quantum_circuit_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_requests_free <- function(handle) {
  invisible(.Call(C_qrace_requests_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_run_options_free <- function(handle) {
  invisible(.Call(C_qrace_run_options_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_simulation_options_free <- function(handle) {
  invisible(.Call(C_qrace_simulation_options_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_simulation_result_free <- function(handle) {
  invisible(.Call(C_qrace_simulation_result_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_sparse_pauli_op_free <- function(handle) {
  invisible(.Call(C_qrace_sparse_pauli_op_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_statevector_free <- function(handle) {
  invisible(.Call(C_qrace_statevector_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_svg_options_free <- function(handle) {
  invisible(.Call(C_qrace_svg_options_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_target_free <- function(handle) {
  invisible(.Call(C_qrace_target_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_transpile_options_free <- function(handle) {
  invisible(.Call(C_qrace_transpile_options_free, handle))
}

# Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
# inverse subtracts.
#
# The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
# `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
# qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
# `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_adder <- function(num_state_qubits) {
  qrace_check(.Call(C_qrace_adder, num_state_qubits))
}

# Cancels a booking of the backend that has not started.
qrace_backend_cancel_booking <- function(backend, booking_id) {
  qrace_check(.Call(C_qrace_backend_cancel_booking, backend, booking_id))
}

# Moves a booking of the backend that has not started to other times, in seconds since 1970, in
# UTC. One that cannot be moved there stays as it is.
qrace_backend_change_booking <- function(backend, booking_id, starts_at, ends_at) {
  qrace_check(.Call(C_qrace_backend_change_booking, backend, booking_id, starts_at, ends_at))
}

# Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
# only the jobs of the token's user. The token must be for no project.
#
# On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
# failure it is null.
qrace_backend_create_booking <- function(backend, starts_at, ends_at) {
  qrace_check(.Call(C_qrace_backend_create_booking, backend, starts_at, ends_at))
}

# Asks the cloud what the backend allows in a booking, and writes it to `*rules`.
qrace_backend_get_booking_rules <- function(backend) {
  qrace_check(.Call(C_qrace_backend_get_booking_rules, backend))
}

# Asks the cloud for the bookings of the backend that have not ended, by when they start.
#
# On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
qrace_backend_get_bookings <- function(backend) {
  qrace_check(.Call(C_qrace_backend_get_bookings, backend))
}

# Writes to `*info` what the server said of the backend when it was asked for it.
qrace_backend_get_info <- function(backend) {
  qrace_check(.Call(C_qrace_backend_get_info, backend))
}

# Asks the cloud for those bookings of the backend that are the token's user's own and have not
# ended, by when they start.
#
# On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
qrace_backend_get_my_bookings <- function(backend) {
  qrace_check(.Call(C_qrace_backend_get_my_bookings, backend))
}

# Asks the server for the gates of the backend and the qubits it couples, as its latest
# calibration has them: what to transpile a circuit to before it is run.
#
# On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
qrace_backend_get_target <- function(backend) {
  qrace_check(.Call(C_qrace_backend_get_target, backend))
}

# Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
# default ones.
#
# Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
# not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.
#
# On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
qrace_backend_run <- function(backend, circuits, options) {
  qrace_check(.Call(C_qrace_backend_run, backend, circuits, options))
}

# Gives the backend at `index`, from 0, as a handle of its own.
#
# On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
qrace_backends_get_backend <- function(backends, index) {
  qrace_check(.Call(C_qrace_backends_get_backend, backends, index))
}

# Writes to `*count` how many backends there are.
qrace_backends_get_count <- function(backends) {
  qrace_check(.Call(C_qrace_backends_get_count, backends))
}

# Writes to `*booking` the booking at `index`, from 0.
qrace_bookings_get_booking <- function(bookings, index) {
  qrace_check(.Call(C_qrace_bookings_get_booking, bookings, index))
}

# Writes to `*count` how many bookings there are.
qrace_bookings_get_count <- function(bookings) {
  qrace_check(.Call(C_qrace_bookings_get_count, bookings))
}

# Adds a copy of a circuit to the end of the list.
qrace_circuits_add <- function(circuits, circuit) {
  qrace_check(.Call(C_qrace_circuits_add, circuits, circuit))
}

# Makes a list of circuits, empty, to be sent as one job.
#
# On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
qrace_circuits_new <- function() {
  qrace_check(.Call(C_qrace_circuits_new))
}

# Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
# becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
# lacks and the program uses.
#
# On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
# program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
# gate `QRACE_UNSUPPORTED`.
qrace_convert_qasm2 <- function(qasm) {
  qrace_check(.Call(C_qrace_convert_qasm2, qasm))
}

# Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
# `keys[i]`. They are drawn and asked of an observable as those of a simulation are.
#
# On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
# and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
qrace_counts_from_list <- function(keys, values) {
  qrace_check(.Call(C_qrace_counts_from_list, keys, values))
}

# Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
# as text: `00` before `01`.
qrace_counts_get <- function(counts, index) {
  qrace_check(.Call(C_qrace_counts_get, counts, index))
}

# Writes to `*count` how many keys the counts have: how many values of the bits were
# measured, or how many operations of different names a circuit has.
qrace_counts_get_count <- function(counts) {
  qrace_check(.Call(C_qrace_counts_get_count, counts))
}

# Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
# a register of bits. Each line ends with a line break.
#
# `options` is null, or how to draw it. On success `*drawing` is text to free with
# `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
# with both its sides.
qrace_draw <- function(circuit, options) {
  qrace_check(.Call(C_qrace_draw, circuit, options))
}

# Draws what 1 to 4 runs counted as one such chart, to compare them: each key has a bar of each
# run side by side, in the colour that the name of the run has above the chart.
#
# `options` is null, or how to draw it. On success `*svg` is text to free with
# `qrace_free_string`; on failure it is null.
qrace_draw_histogram_of_runs_svg <- function(runs, options) {
  qrace_check(.Call(C_qrace_draw_histogram_of_runs_svg, runs, options))
}

# Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
# high as its count. It is one `<svg>` element that needs no other file.
#
# `options` is null, or how to draw it. On success `*svg` is text to free with
# `qrace_free_string`; on failure it is null.
qrace_draw_histogram_svg <- function(counts, options) {
  qrace_check(.Call(C_qrace_draw_histogram_svg, counts, options))
}

# Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
# has in it. It uses the package quantikz, of version 1 or later.
#
# `options` is null, or how to draw it. On success `*latex` is text to free with
# `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
# sides.
qrace_draw_latex <- function(circuit, options) {
  qrace_check(.Call(C_qrace_draw_latex, circuit, options))
}

# Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
#
# On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
# null.
qrace_draw_options_new <- function() {
  qrace_check(.Call(C_qrace_draw_options_new))
}

# Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
# `«`. A `fold` of -1 is for lines as long as the circuit.
qrace_draw_options_set_fold <- function(options, fold) {
  qrace_check(.Call(C_qrace_draw_options_set_fold, options, fold))
}

# Draws a circuit as the text of an SVG file, for a page: one `<svg>` element that needs no
# other file, with in each column what `qrace_draw` has in it.
#
# `options` is null, or how to draw it. On success `*svg` is text to free with
# `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
# with both its sides.
qrace_draw_svg <- function(circuit, options) {
  qrace_check(.Call(C_qrace_draw_svg, circuit, options))
}

# Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
# of `ry`: `2 * (reps + 1)` parameters for each qubit.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_efficient_su2 <- function(num_qubits, entanglement, reps) {
  qrace_check(.Call(C_qrace_efficient_su2, num_qubits, entanglement, reps))
}

# Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
# noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
# they are many.
#
# `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
# what it leaves is then the state after that. The observable is on every qubit of the circuit.
qrace_estimate_expectation_value <- function(circuit, observable, options) {
  qrace_check(.Call(C_qrace_estimate_expectation_value, circuit, observable, options))
}

# Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
# is null. It may outlive the fitted circuit.
qrace_fitted_circuit_get_circuit <- function(fitted) {
  qrace_check(.Call(C_qrace_fitted_circuit_get_circuit, fitted))
}

# Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
# and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
# is freed. On a failure neither is written.
qrace_fitted_circuit_get_final_layout <- function(fitted) {
  qrace_check(.Call(C_qrace_fitted_circuit_get_final_layout, fitted))
}

# Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
# `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
# freed. On a failure neither is written.
qrace_fitted_circuit_get_initial_layout <- function(fitted) {
  qrace_check(.Call(C_qrace_fitted_circuit_get_initial_layout, fitted))
}

# Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
# indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
# OpenQASM 3.
#
# On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
qrace_format_qasm <- function(qasm) {
  qrace_check(.Call(C_qrace_format_qasm, qasm))
}

# Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
# counts them under. The circuit is the one that ran: that of a fitted circuit.
#
# On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
# that is measured into and has no values, or not as many as the others, is
# `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
# measures is `QRACE_UNSUPPORTED`.
qrace_get_counts_of_shots <- function(circuit, measured) {
  qrace_check(.Call(C_qrace_get_counts_of_shots, circuit, measured))
}

# Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
# mean over many shots, exactly.
#
# The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
# and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
qrace_get_expectation_value <- function(circuit, observable) {
  qrace_check(.Call(C_qrace_get_expectation_value, circuit, observable))
}

# Writes to `*value` the mean of an observable over the shots that were counted.
#
# The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
# its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
# the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
qrace_get_expectation_value_of_counts <- function(counts, observable) {
  qrace_check(.Call(C_qrace_get_expectation_value_of_counts, counts, observable))
}

# Works out how fast the value of an observable that a circuit is expected to measure grows with
# each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
# parameter is given one.
#
# The circuit is one that `qrace_get_statevector` takes, whose gates change smoothly with its
# parameters: any other is `QRACE_INVALID_INPUT`. It is run once forward and once back, whatever
# the number of its parameters. On success `*gradient` is a handle to free with
# `qrace_gradient_free`; on failure it is null.
qrace_get_gradient <- function(circuit, names, values, observable) {
  qrace_check(.Call(C_qrace_get_gradient, circuit, names, values, observable))
}

# Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
#
# On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
# null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
# state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
qrace_get_statevector <- function(circuit) {
  qrace_check(.Call(C_qrace_get_statevector, circuit))
}

# The version of the library that is loaded, as `2027.1.6`. It may be another than the one a
# program was compiled with.
#
# On success `*version` is text to free with `qrace_free_string`; on failure it is null.
qrace_get_version <- function() {
  qrace_check(.Call(C_qrace_get_version))
}

# Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
# `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
# freed. On a failure neither is written.
qrace_gradient_get_values <- function(gradient) {
  qrace_check(.Call(C_qrace_gradient_get_values, gradient))
}

# Makes one step of a search: `oracle`, and then what turns the state about the one the search
# starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
# it is null.
#
# The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
# says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_grover_operator <- function(oracle, state_preparation) {
  qrace_check(.Call(C_qrace_grover_operator, oracle, state_preparation))
}

# Makes the circuit that turns the sign of the amplitude of each marked value, and of no
# other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
# 0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_grover_oracle <- function(marked_states) {
  qrace_check(.Call(C_qrace_grover_oracle, marked_states))
}

# Makes the options a histogram has unless told otherwise: its own size, for a light page.
#
# On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
# is null.
qrace_histogram_options_new <- function() {
  qrace_check(.Call(C_qrace_histogram_options_new))
}

# Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
# is not above 0, or is above 1000, is refused.
qrace_histogram_options_set_scale <- function(options, scale) {
  qrace_check(.Call(C_qrace_histogram_options_set_scale, options, scale))
}

# Sets whether a bar is as high as the part of the shots that had its key, and not as their
# count.
qrace_histogram_options_set_should_show_probabilities <- function(options, should_show_probabilities) {
  qrace_check(.Call(
    C_qrace_histogram_options_set_should_show_probabilities,
    options,
    should_show_probabilities
  ))
}

# Sets whether the chart is for a light page or a dark one.
qrace_histogram_options_set_theme <- function(options, theme) {
  qrace_check(.Call(C_qrace_histogram_options_set_theme, options, theme))
}

# Adds a copy of what a run counted to the end of the list, with the name it has in the chart.
qrace_histogram_runs_add <- function(runs, name, counts) {
  qrace_check(.Call(C_qrace_histogram_runs_add, runs, name, counts))
}

# Makes a list of runs, empty, to be drawn in one chart.
#
# On success `*runs` is a handle to free with `qrace_histogram_runs_free`; on failure it is null.
qrace_histogram_runs_new <- function() {
  qrace_check(.Call(C_qrace_histogram_runs_new))
}

# Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
# many there are. Those an `if_else` reads come before them, and one may come twice.
#
# The array is the instructions', valid until they are freed.
qrace_instructions_get_clbits <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_clbits, instructions, index))
}

# Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
# how many there are: none for any other instruction.
#
# The array is the instructions', valid until they are freed.
qrace_instructions_get_condition_clbits <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_condition_clbits, instructions, index))
}

# Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
# `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
# number. For any other number the `else` is done.
#
# The array is the instructions', valid until they are freed.
qrace_instructions_get_condition_values <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_condition_values, instructions, index))
}

# Writes to `*count` how many instructions there are.
qrace_instructions_get_count <- function(instructions) {
  qrace_check(.Call(C_qrace_instructions_get_count, instructions))
}

# Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
# without an `else`, or for one that is no `if_else`.
#
# On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
# is null.
qrace_instructions_get_else_block <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_else_block, instructions, index))
}

# Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
# no `if_else`.
#
# On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
# is null.
qrace_instructions_get_if_block <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_if_block, instructions, index))
}

# Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
# `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
#
# It is zero-terminated text the instructions own, valid until they are freed.
qrace_instructions_get_name <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_name, instructions, index))
}

# Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
# there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
# `set_bit` gives a bit.
#
# The array is the instructions', valid until they are freed.
qrace_instructions_get_params <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_params, instructions, index))
}

# Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
# many there are. The controls of a gate come first, and one of an `if_else` may come twice.
#
# The array is the instructions', valid until they are freed.
qrace_instructions_get_qubits <- function(instructions, index) {
  qrace_check(.Call(C_qrace_instructions_get_qubits, instructions, index))
}

# Asks the backend to cancel the job.
qrace_job_cancel <- function(job) {
  qrace_check(.Call(C_qrace_job_cancel, job))
}

# Writes to `*info` how the job was measured.
qrace_job_data_get_info <- function(data) {
  qrace_check(.Call(C_qrace_job_data_get_info, data))
}

# Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
# circuit come first, in the order they were made.
qrace_job_data_get_measurement <- function(data, index) {
  qrace_check(.Call(C_qrace_job_data_get_measurement, data, index))
}

# Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
# at `QRACE_MEAS_RAW`, the signal at each nanosecond.
#
# `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
# the data are freed.
qrace_job_data_get_points <- function(data, index) {
  qrace_check(.Call(C_qrace_job_data_get_points, data, index))
}

# Reads a file that `qrace_job_save_data` wrote.
#
# On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
qrace_job_data_read <- function(path) {
  qrace_check(.Call(C_qrace_job_data_read, path))
}

# Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
# the points that the bits were worked out from.
#
# On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
qrace_job_get_data <- function(job) {
  qrace_check(.Call(C_qrace_job_get_data, job))
}

# Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.
#
# It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
qrace_job_get_id <- function(job) {
  qrace_check(.Call(C_qrace_job_get_id, job))
}

# Waits until the job has ended, and gives what its circuits measured. A job that failed or was
# cancelled is refused with the reason.
#
# On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
qrace_job_get_result <- function(job) {
  qrace_check(.Call(C_qrace_job_get_result, job))
}

# Asks the server how far the job is, and writes it to `*job_status`.
qrace_job_get_status <- function(job) {
  qrace_check(.Call(C_qrace_job_get_status, job))
}

# Writes to `*count` how many circuits the job had.
qrace_job_result_get_circuit_count <- function(result) {
  qrace_check(.Call(C_qrace_job_result_get_circuit_count, result))
}

# Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
# counts at `QRACE_MEAS_CLASSIFIED` only.
#
# On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
qrace_job_result_get_counts <- function(result, index) {
  qrace_check(.Call(C_qrace_job_result_get_counts, result, index))
}

# Writes to `*meas_level` how far the backend worked out what it measured.
qrace_job_result_get_meas_level <- function(result) {
  qrace_check(.Call(C_qrace_job_result_get_meas_level, result))
}

# Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
# measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
qrace_job_result_get_measured_bit_count <- function(result, index) {
  qrace_check(.Call(C_qrace_job_result_get_measured_bit_count, result, index))
}

# Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
# for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.
#
# On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
qrace_job_result_get_memory <- function(result, index) {
  qrace_check(.Call(C_qrace_job_result_get_memory, result, index))
}

# Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
# at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
# signal at each nanosecond.
#
# `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
# until the result is freed.
qrace_job_result_get_points <- function(result, index, measured_bit) {
  qrace_check(.Call(C_qrace_job_result_get_points, result, index, measured_bit))
}

# Writes to `*shots` how many times each circuit was run.
qrace_job_result_get_shots <- function(result) {
  qrace_check(.Call(C_qrace_job_result_get_shots, result))
}

# Waits until the job has ended, and saves the file of all that it measured, over any file at
# `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
qrace_job_save_data <- function(job, path) {
  qrace_check(.Call(C_qrace_job_save_data, job, path))
}

# Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
# is then. A job that has not ended is no failure: it may be waited for again.
qrace_job_wait <- function(job, timeout) {
  qrace_check(.Call(C_qrace_job_wait, job, timeout))
}

# Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
#
# On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
# null.
qrace_latex_options_new <- function() {
  qrace_check(.Call(C_qrace_latex_options_new))
}

# Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
# marked with `…`. A `fold` of -1 is for one row as long as the circuit.
qrace_latex_options_set_fold <- function(options, fold) {
  qrace_check(.Call(C_qrace_latex_options_set_fold, options, fold))
}

# Makes measured bits with no bit in them.
#
# On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
# is null.
qrace_measured_bits_new <- function() {
  qrace_check(.Call(C_qrace_measured_bits_new))
}

# Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
# it, shot by shot, as qrace-control gives it. The bits take a copy.
qrace_measured_bits_set <- function(measured, name, values) {
  qrace_check(.Call(C_qrace_measured_bits_set, measured, name, values))
}

# Gives the state after the measurement, as one of its own.
#
# On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
# measured state; on failure it is null.
qrace_measured_state_get_statevector <- function(measured) {
  qrace_check(.Call(C_qrace_measured_state_get_statevector, measured))
}

# Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
# the last character. On failure `*value` is null.
qrace_measured_state_get_value <- function(measured) {
  qrace_check(.Call(C_qrace_measured_state_get_value, measured))
}

# Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
# stay.
#
# The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
# `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
# is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_multiplier <- function(num_state_qubits) {
  qrace_check(.Call(C_qrace_multiplier, num_state_qubits))
}

# Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
# the one added last counts.
#
# `gate` is the name of the gates it is for, such as `cx`, or null for every gate and for qubits
# that wait or are read. It is for every qubit if `qubit_count` is 0, for that qubit if it is 1, and
# for the gates on exactly those qubits if it is more. The model takes a copy of `local`, which has
# no local noise of its own.
qrace_noise_model_add_local <- function(noise, gate, qubits, local) {
  qrace_check(.Call(C_qrace_noise_model_add_local, noise, gate, qubits, local))
}

# Makes a noise model without noise, to set the noise of.
#
# On success `*noise` is a handle to free with `qrace_noise_model_free`; on failure it is null.
qrace_noise_model_new <- function() {
  qrace_check(.Call(C_qrace_noise_model_new))
}

# Sets the chance that a gate flips a qubit it is on: an X after it.
qrace_noise_model_set_bit_flip <- function(noise, chance) {
  qrace_check(.Call(C_qrace_noise_model_set_bit_flip, noise, chance))
}

# Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
qrace_noise_model_set_depolarizing <- function(noise, chance) {
  qrace_check(.Call(C_qrace_noise_model_set_depolarizing, noise, chance))
}

# Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
# nothing on each, and not nothing on both. Each of these 15 is as likely.
qrace_noise_model_set_depolarizing_pair <- function(noise, chance) {
  qrace_check(.Call(C_qrace_noise_model_set_depolarizing_pair, noise, chance))
}

# Sets the same chance as `qrace_noise_model_set_depolarizing` for a gate on two qubits or more,
# for each of its qubits.
qrace_noise_model_set_depolarizing_two_qubit <- function(noise, chance) {
  qrace_check(.Call(C_qrace_noise_model_set_depolarizing_two_qubit, noise, chance))
}

# Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
qrace_noise_model_set_phase_flip <- function(noise, chance) {
  qrace_check(.Call(C_qrace_noise_model_set_phase_flip, noise, chance))
}

# Sets the chance that a qubit at 0 is read as 1.
qrace_noise_model_set_readout_0_as_1 <- function(noise, chance) {
  qrace_check(.Call(C_qrace_noise_model_set_readout_0_as_1, noise, chance))
}

# Sets the chance that a qubit at 1 is read as 0.
qrace_noise_model_set_readout_1_as_0 <- function(noise, chance) {
  qrace_check(.Call(C_qrace_noise_model_set_readout_1_as_0, noise, chance))
}

# Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
# three times are in seconds.
#
# `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
# the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
# long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
qrace_noise_model_set_relaxation <- function(noise, t1, t2, gate_seconds) {
  qrace_check(.Call(C_qrace_noise_model_set_relaxation, noise, t1, t2, gate_seconds))
}

# Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
# measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
# search starts from every value alike. More steps than this make it less likely again.
#
# More than 52 qubits are `QRACE_UNSUPPORTED`.
qrace_optimal_num_iterations <- function(num_solutions, num_qubits) {
  qrace_check(.Call(C_qrace_optimal_num_iterations, num_solutions, num_qubits))
}

# Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
# by a part `φ` of a whole turn and changes in no other way.
#
# The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
# divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
# The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
# and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
# `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_phase_estimation <- function(num_evaluation_qubits, unitary) {
  qrace_check(.Call(C_qrace_phase_estimation, num_evaluation_qubits, unitary))
}

# Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
# value of the qubits, as `qrace_statevector_get_amplitudes` gives them.
#
# The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
# than 16 qubits is `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_prepare_state <- function(amplitudes) {
  qrace_check(.Call(C_qrace_prepare_state, amplitudes))
}

# Writes to `*count` how many projects there are.
qrace_projects_get_count <- function(projects) {
  qrace_check(.Call(C_qrace_projects_get_count, projects))
}

# Writes to `*project` the project at `index`, from 0.
qrace_projects_get_project <- function(projects, index) {
  qrace_check(.Call(C_qrace_projects_get_project, projects, index))
}

# Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
# read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
# for no project.
#
# On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
# failure it is null.
qrace_provider_create_time_request <- function(provider, project_id, qpu_seconds, reason) {
  qrace_check(.Call(C_qrace_provider_create_time_request, provider, project_id, qpu_seconds, reason))
}

# Asks the server for the quantum computer of a name.
#
# On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
qrace_provider_get_backend <- function(provider, name) {
  qrace_check(.Call(C_qrace_provider_get_backend, provider, name))
}

# Asks the server for the quantum computers it knows, those that are offline too.
#
# On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
qrace_provider_get_backends <- function(provider) {
  qrace_check(.Call(C_qrace_provider_get_backends, provider))
}

# Gives the same runner as a provider for one of the client's own users: the jobs that it sends and
# finds are that user's alone. It is for a program that sends jobs for others, as a server does.
# `provider` must have been made with a key.
#
# On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
qrace_provider_get_for_user <- function(provider, user) {
  qrace_check(.Call(C_qrace_provider_get_for_user, provider, user))
}

# Asks the server for a job that was sent before, by its id, from this program or another. The
# bits of its counts are in one register, as the server does not know the names of others.
#
# On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
qrace_provider_get_job <- function(provider, job_id) {
  qrace_check(.Call(C_qrace_provider_get_job, provider, job_id))
}

# Asks the cloud for the projects of the token's user, by name. The token must be for no project.
#
# On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
qrace_provider_get_projects <- function(provider) {
  qrace_check(.Call(C_qrace_provider_get_projects, provider))
}

# Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
# must be for no project.
#
# On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
qrace_provider_get_requests <- function(provider) {
  qrace_check(.Call(C_qrace_provider_get_requests, provider))
}

# Makes a provider of the cloud at `url`, such as `https://cloud.example.com/api/v1`. `token` is one
# that its page Tokens gave. Nothing is sent yet.
#
# On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
qrace_provider_new <- function(url, token) {
  qrace_check(.Call(C_qrace_provider_new, url, token))
}

# Makes a provider of the runner at `url`, such as `http://192.168.1.20:8010`, with no cloud in
# between. The admin of the runner must have registered the public key of `client`; `key_file`
# is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
# that not every user of this computer can read. The key signs each request and is never sent.
# Nothing is sent yet.
#
# On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
qrace_provider_new_with_key <- function(url, client, key_file) {
  qrace_check(.Call(C_qrace_provider_new_with_key, url, client, key_file))
}

# Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
# times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
#
# Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
# cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
# is `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_qaoa_ansatz <- function(cost_operator, reps) {
  qrace_check(.Call(C_qrace_qaoa_ansatz, cost_operator, reps))
}

# Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
# `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
# `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_qft <- function(num_qubits) {
  qrace_check(.Call(C_qrace_qft, num_qubits))
}

# Adds `size` bits under a name. They are numbered after the bits there are.
qrace_quantum_circuit_add_classical_register <- function(circuit, size, name) {
  qrace_check(.Call(C_qrace_quantum_circuit_add_classical_register, circuit, size, name))
}

# Adds `size` qubits under a name. They are numbered after the qubits there are.
qrace_quantum_circuit_add_quantum_register <- function(circuit, size, name) {
  qrace_check(.Call(C_qrace_quantum_circuit_add_quantum_register, circuit, size, name))
}

# Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
# what the `h`, `cx` and `rz` of a wrapper call.
#
# `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
# order: controls before targets. `rz` is `("rz", &phi, 1, &qubit, 1)`.
qrace_quantum_circuit_append <- function(circuit, name, params, qubits) {
  qrace_check(.Call(C_qrace_quantum_circuit_append, circuit, name, params, qubits))
}

# Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
# `2 * theta + pi / 2`.
#
# A name in `params` that the program does not have is a new parameter of the circuit, for
# `qrace_quantum_circuit_assign_parameters` to give a value.
qrace_quantum_circuit_append_expressions <- function(circuit, name, params, qubits) {
  qrace_check(.Call(C_qrace_quantum_circuit_append_expressions, circuit, name, params, qubits))
}

# Makes the circuit with parameters given values: `values[i]` is for the parameter
# `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.
#
# An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
# `*assigned` is a handle to free with `qrace_quantum_circuit_free`; on failure it is null. A
# name that is no parameter of the circuit is `QRACE_INVALID_INPUT`, and so are names and values
# that are not as many.
qrace_quantum_circuit_assign_parameters <- function(circuit, names, values) {
  qrace_check(.Call(C_qrace_quantum_circuit_assign_parameters, circuit, names, values))
}

# Keeps what is before it on these qubits apart from what is after it, in a drawing and when
# gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
qrace_quantum_circuit_barrier <- function(circuit, qubits) {
  qrace_check(.Call(C_qrace_quantum_circuit_barrier, circuit, qubits))
}

# Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
# bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
# bits.
#
# `circuit` keeps its program and its parameters. `other` is written as the instructions it
# comes to, so its parameters need values. On success `*composed` is a handle to free with
# `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
# `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
qrace_quantum_circuit_compose <- function(circuit, other, qubits, clbits) {
  qrace_check(.Call(C_qrace_quantum_circuit_compose, circuit, other, qubits, clbits))
}

# Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
# They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
# bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
#
# On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
# is null.
qrace_quantum_circuit_control <- function(circuit, num_ctrl_qubits) {
  qrace_check(.Call(C_qrace_quantum_circuit_control, circuit, num_ctrl_qubits))
}

# Makes a circuit that is the same as another, and apart from it: a change to one is no change
# to the other. One may then be simulated on a thread while the other is added to.
#
# On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_quantum_circuit_copy <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_copy, circuit))
}

# Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
# `measure`. A barrier is counted too. The circuit is evaluated for it.
#
# On success `*counts` is a handle to read as the counts of a simulation are and to free with
# `qrace_counts_free`; on failure it is null.
qrace_quantum_circuit_count_ops <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_count_ops, circuit))
}

# Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
# `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
qrace_quantum_circuit_delay <- function(circuit, duration, qubits, unit) {
  qrace_check(.Call(C_qrace_quantum_circuit_delay, circuit, duration, qubits, unit))
}

# Writes to `*depth` how many steps the circuit takes if operations on different qubits are
# done at once: the longest row of operations that each wait for the one before. A barrier is
# no step.
#
# The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
# drawn.
qrace_quantum_circuit_depth <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_depth, circuit))
}

# Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
# is read too, converted first as `qrace_convert_qasm2` converts one.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_quantum_circuit_from_qasm <- function(qasm) {
  qrace_check(.Call(C_qrace_quantum_circuit_from_qasm, qasm))
}

# Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
# from beside it, and its statements are part of the circuit.
#
# `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
# `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
# line and column of the `include`, and its message names the file and the place in it. A
# program that holds a zero byte, where a text of C ends, is refused.
qrace_quantum_circuit_from_qasm_file <- function(path) {
  qrace_check(.Call(C_qrace_quantum_circuit_from_qasm_file, path))
}

# Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
# of their bits.
qrace_quantum_circuit_get_creg <- function(circuit, index) {
  qrace_check(.Call(C_qrace_quantum_circuit_get_creg, circuit, index))
}

# Writes to `*count` how many classical registers the circuit has.
qrace_quantum_circuit_get_creg_count <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_get_creg_count, circuit))
}

# Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
# the gates of `stdgates.inc`, and its angles are worked out.
#
# On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
# null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
# anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
qrace_quantum_circuit_get_instructions <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_get_instructions, circuit))
}

# Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
# order the program declares them.
#
# The name is zero-terminated text the circuit owns: do not free it. It is valid until the
# circuit is freed.
qrace_quantum_circuit_get_parameter <- function(circuit, index) {
  qrace_check(.Call(C_qrace_quantum_circuit_get_parameter, circuit, index))
}

# Writes to `*count` how many parameters the circuit has: the inputs of its program that are
# yet to be given a value, as `input float theta;`.
qrace_quantum_circuit_get_parameter_count <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_get_parameter_count, circuit))
}

# Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
# of their qubits: those of a program that names hardware qubits come first, `$0` and up.
qrace_quantum_circuit_get_qreg <- function(circuit, index) {
  qrace_check(.Call(C_qrace_quantum_circuit_get_qreg, circuit, index))
}

# Writes to `*count` how many quantum registers the circuit has.
qrace_quantum_circuit_get_qreg_count <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_get_qreg_count, circuit))
}

# Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
# measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
#
# On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
# is null.
qrace_quantum_circuit_inverse <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_inverse, circuit))
}

# Measures a qubit into a bit.
qrace_quantum_circuit_measure <- function(circuit, qubit, clbit) {
  qrace_check(.Call(C_qrace_quantum_circuit_measure, circuit, qubit, clbit))
}

# Measures every qubit into a new register of bits, `meas`, after a barrier.
qrace_quantum_circuit_measure_all <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_measure_all, circuit))
}

# Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
# `c`, with the gates of `stdgates.inc`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
qrace_quantum_circuit_new <- function(num_qubits, num_clbits) {
  qrace_check(.Call(C_qrace_quantum_circuit_new, num_qubits, num_clbits))
}

# Writes to `*num_clbits` how many bits the circuit has.
qrace_quantum_circuit_num_clbits <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_num_clbits, circuit))
}

# Writes to `*num_qubits` how many qubits the circuit has.
qrace_quantum_circuit_num_qubits <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_num_qubits, circuit))
}

# Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
# more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.
#
# On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
# is null.
qrace_quantum_circuit_power <- function(circuit, exponent) {
  qrace_check(.Call(C_qrace_quantum_circuit_power, circuit, exponent))
}

# Puts a qubit back to 0.
qrace_quantum_circuit_reset <- function(circuit, qubit) {
  qrace_check(.Call(C_qrace_quantum_circuit_reset, circuit, qubit))
}

# Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
# delays. The circuit is evaluated for it.
qrace_quantum_circuit_size <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_size, circuit))
}

# Writes the circuit as the text of an OpenQASM 3 program.
#
# On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
qrace_quantum_circuit_to_qasm <- function(circuit) {
  qrace_check(.Call(C_qrace_quantum_circuit_to_qasm, circuit))
}

# Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
# again. It has real amplitudes only.
#
# Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
# each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.
#
# On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
# null.
qrace_real_amplitudes <- function(num_qubits, entanglement, reps) {
  qrace_check(.Call(C_qrace_real_amplitudes, num_qubits, entanglement, reps))
}

# Writes to `*count` how many requests there are.
qrace_requests_get_count <- function(requests) {
  qrace_check(.Call(C_qrace_requests_get_count, requests))
}

# Writes to `*request` the request at `index`, from 0.
qrace_requests_get_request <- function(requests, index) {
  qrace_check(.Call(C_qrace_requests_get_request, requests, index))
}

# Makes the options of a job: 1024 shots, of which the bits are sent.
#
# On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
qrace_run_options_new <- function() {
  qrace_check(.Call(C_qrace_run_options_new))
}

# Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
# called.
qrace_run_options_set_meas_level <- function(options, meas_level) {
  qrace_check(.Call(C_qrace_run_options_set_meas_level, options, meas_level))
}

# Sets whether the backend sends the points of each shot, as it does at
# `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
# `QRACE_MEAS_RAW`. Bits always come shot by shot.
qrace_run_options_set_meas_return <- function(options, meas_return) {
  qrace_check(.Call(C_qrace_run_options_set_meas_return, options, meas_return))
}

# Sets the project whose time the job takes, by its id. A token that is for a project says it already,
# and a runner has no projects.
qrace_run_options_set_project_id <- function(options, project_id) {
  qrace_check(.Call(C_qrace_run_options_set_project_id, options, project_id))
}

# Sets how many times each circuit is run.
qrace_run_options_set_shots <- function(options, shots) {
  qrace_check(.Call(C_qrace_run_options_set_shots, options, shots))
}

# Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
# its bits measured.
#
# `options` is null, or what is asked of the run. On success `*result` is a handle to free
# with `qrace_simulation_result_free`; on failure it is null. A circuit of more qubits than the
# options allow is `QRACE_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
# times are not possible, is `QRACE_INVALID_INPUT`.
qrace_simulate <- function(circuit, options) {
  qrace_check(.Call(C_qrace_simulate, circuit, options))
}

# Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
# each run, at most 28 qubits, and no noise.
#
# On success `*options` is a handle to free with `qrace_simulation_options_free`; on failure it
# is null.
qrace_simulation_options_new <- function() {
  qrace_check(.Call(C_qrace_simulation_options_new))
}

# Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
# takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
# is unless set are 4 GiB.
qrace_simulation_options_set_max_qubits <- function(options, max_qubits) {
  qrace_check(.Call(C_qrace_simulation_options_set_max_qubits, options, max_qubits))
}

# Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
# freed after. Gates are exact unless this is set.
qrace_simulation_options_set_noise <- function(options, noise) {
  qrace_check(.Call(C_qrace_simulation_options_set_noise, options, noise))
}

# Sets what the random numbers start from: the same seed gives the same counts. Options whose
# seed is not set give each run a seed of its own, which its result names.
qrace_simulation_options_set_seed <- function(options, seed) {
  qrace_check(.Call(C_qrace_simulation_options_set_seed, options, seed))
}

# Sets how many times the circuit is run. A simulation with no shots is refused.
qrace_simulation_options_set_shots <- function(options, shots) {
  qrace_check(.Call(C_qrace_simulation_options_set_shots, options, shots))
}

# Gives how many shots measured each value of the bits, as counts of their own.
#
# On success `*counts` is a handle to free with `qrace_counts_free`, which may outlive the
# result; on failure it is null.
qrace_simulation_result_get_counts <- function(result) {
  qrace_check(.Call(C_qrace_simulation_result_get_counts, result))
}

# Writes to `*seed` the seed the run used: given again, it gives the same counts again.
qrace_simulation_result_get_seed <- function(result) {
  qrace_check(.Call(C_qrace_simulation_result_get_seed, result))
}

# Writes to `*shots` how many times the circuit was run.
qrace_simulation_result_get_shots <- function(result) {
  qrace_check(.Call(C_qrace_simulation_result_get_shots, result))
}

# Makes an observable that is the same as another, and apart from it: a gradient or an
# expectation value may be worked out with one on a thread while the other is used, or freed.
#
# On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
qrace_sparse_pauli_op_copy <- function(observable) {
  qrace_check(.Call(C_qrace_sparse_pauli_op_copy, observable))
}

# Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.
#
# The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
# handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
qrace_sparse_pauli_op_from_list <- function(labels, coefficients) {
  qrace_check(.Call(C_qrace_sparse_pauli_op_from_list, labels, coefficients))
}

# Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
# they were given in.
qrace_sparse_pauli_op_get_term <- function(observable, index) {
  qrace_check(.Call(C_qrace_sparse_pauli_op_get_term, observable, index))
}

# Writes to `*count` how many Pauli strings the observable is the sum of.
qrace_sparse_pauli_op_get_term_count <- function(observable) {
  qrace_check(.Call(C_qrace_sparse_pauli_op_get_term_count, observable))
}

# Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
# strings has.
qrace_sparse_pauli_op_num_qubits <- function(observable) {
  qrace_check(.Call(C_qrace_sparse_pauli_op_num_qubits, observable))
}

# Gives the state that the gates of a circuit leave of a state, which stays as it is.
#
# On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
# circuit is on as many qubits as the state, and one that measures or resets a qubit is
# `QRACE_INVALID_INPUT`.
qrace_statevector_evolve <- function(statevector, circuit) {
  qrace_check(.Call(C_qrace_statevector_evolve, statevector, circuit))
}

# Writes to `*value` what a state is expected to measure of an observable: its mean over many
# shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
qrace_statevector_expectation_value <- function(statevector, observable) {
  qrace_check(.Call(C_qrace_statevector_expectation_value, statevector, observable))
}

# Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
# a 1, and `r` and `l` for those with an `s` after the `h`.
#
# On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
# null.
qrace_statevector_from_label <- function(label) {
  qrace_check(.Call(C_qrace_statevector_from_label, label))
}

# Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
# `qrace_statevector_get_amplitudes` gives.
#
# An index past the last amplitude is `QRACE_INVALID_INPUT`.
qrace_statevector_get_amplitude <- function(statevector, index) {
  qrace_check(.Call(C_qrace_statevector_get_amplitude, statevector, index))
}

# Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
# there are: 2 to the power of the qubits.
#
# The amplitude at an index is that of the value of the qubits whose number the index is,
# where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
# state is freed. On a failure neither is written.
qrace_statevector_get_amplitudes <- function(statevector) {
  qrace_check(.Call(C_qrace_statevector_get_amplitudes, statevector))
}

# Gives how many bytes the amplitudes of the state take, or 0 if it is null.
#
# It is for a language whose garbage collector has to be told what a handle holds.
qrace_statevector_get_memory_size <- function(statevector) {
  qrace_check(.Call(C_qrace_statevector_get_memory_size, statevector))
}

# Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
# `*probabilities_count` how many there are: 2 to the power of the qubits.
#
# The probability at an index is that of the value whose number the index is, as with
# `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
# freed. The first call works it out, and takes half as much memory again as the state does.
# On a failure neither is written.
qrace_statevector_get_probabilities <- function(statevector) {
  qrace_check(.Call(C_qrace_statevector_get_probabilities, statevector))
}

# Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.
#
# `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
# with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
# failure it is null.
qrace_statevector_measure <- function(statevector, qubits, seed) {
  qrace_check(.Call(C_qrace_statevector_measure, statevector, qubits, seed))
}

# Writes to `*num_qubits` how many qubits the state is of.
qrace_statevector_num_qubits <- function(statevector) {
  qrace_check(.Call(C_qrace_statevector_num_qubits, statevector))
}

# Measures every qubit of `shots` copies of a state, and counts what they were.
#
# `seed` is null, or what the random numbers start from: the same one gives the same counts. On
# success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
qrace_statevector_sample_counts <- function(statevector, shots, seed) {
  qrace_check(.Call(C_qrace_statevector_sample_counts, statevector, shots, seed))
}

# Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
# its own size, for a light page.
#
# On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
# null.
qrace_svg_options_new <- function() {
  qrace_check(.Call(C_qrace_svg_options_new))
}

# Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
# marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
qrace_svg_options_set_fold <- function(options, fold) {
  qrace_check(.Call(C_qrace_svg_options_set_fold, options, fold))
}

# Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
# that is not above 0, or is above 1000, is refused.
qrace_svg_options_set_scale <- function(options, scale) {
  qrace_check(.Call(C_qrace_svg_options_set_scale, options, scale))
}

# Sets whether the drawing is for a light page or a dark one.
qrace_svg_options_set_theme <- function(options, theme) {
  qrace_check(.Call(C_qrace_svg_options_set_theme, options, theme))
}

# Sets the most units a row is wide, before the drawing is scaled: a longer one goes on in a row
# below, as it does after the columns of the fold. A row has one column at least. A width that is
# not above 0, or is no finite number, is refused.
qrace_svg_options_set_width <- function(options, width) {
  qrace_check(.Call(C_qrace_svg_options_set_width, options, width))
}

# Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
# on a thread while the other is used, or freed.
#
# On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
qrace_target_copy <- function(target) {
  qrace_check(.Call(C_qrace_target_copy, target))
}

# Makes the device a device configuration of qrace-control describes, from the text of its JSON or
# YAML file. Qubits and couplings that are not calibrated are left out.
#
# On success `*target` is a handle to free with `qrace_target_free`; on failure it
# is null.
qrace_target_from_device_config <- function(text) {
  qrace_check(.Call(C_qrace_target_from_device_config, text))
}

# Writes to `*coupling` the coupling at an index.
qrace_target_get_coupling <- function(target, index) {
  qrace_check(.Call(C_qrace_target_get_coupling, target, index))
}

# Writes to `*count` how many couplings the device has.
qrace_target_get_coupling_count <- function(target) {
  qrace_check(.Call(C_qrace_target_get_coupling_count, target))
}

# Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
# are. The array is the target's, and valid until the target is freed. On a failure neither is
# written.
qrace_target_get_qubits <- function(target) {
  qrace_check(.Call(C_qrace_target_get_qubits, target))
}

# Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
# has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.
#
# On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
qrace_target_new <- function(num_qubits, couplings, basis_gates) {
  qrace_check(.Call(C_qrace_target_new, num_qubits, couplings, basis_gates))
}

# Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
# with the gates of the device only, on qubits it couples.
#
# `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
# `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
# `QRACE_INVALID_INPUT`.
qrace_transpile <- function(circuit, target, options) {
  qrace_check(.Call(C_qrace_transpile, circuit, target, options))
}

# Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
# layout that is chosen, and a reset of the qubits it uses at its start.
#
# On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
# is null.
qrace_transpile_options_new <- function() {
  qrace_check(.Call(C_qrace_transpile_options_new))
}

# Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
qrace_transpile_options_set_initial_layout <- function(options, qubits) {
  qrace_check(.Call(C_qrace_transpile_options_set_initial_layout, options, qubits))
}

# Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
# level.
qrace_transpile_options_set_optimization_level <- function(options, level) {
  qrace_check(.Call(C_qrace_transpile_options_set_optimization_level, options, level))
}

# Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
# them as its last one left them.
qrace_transpile_options_set_should_reset_qubits <- function(options, should_reset_qubits) {
  qrace_check(.Call(C_qrace_transpile_options_set_should_reset_qubits, options, should_reset_qubits))
}

