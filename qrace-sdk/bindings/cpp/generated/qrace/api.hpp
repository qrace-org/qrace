// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>
#include <optional>
#include <string>
#include <vector>

#include <qrace.h>
#include <qrace/error.hpp>

#include "enums.hpp"
#include "handles.hpp"
#include "runtime.hpp"
#include "structs.hpp"

namespace qrace::generated {

/// The version of the library this was generated from.
inline constexpr const char* version = "2027.1.6";

inline void check(::QraceStatus status) {
    if (status == 0) {
        return;
    }
    const std::string message = from_native<std::optional<std::string>>(::qrace_last_error_message()).value_or("");
    throw ::qrace::detail::LibraryError(
        static_cast<std::int32_t>(status),
        message,
        ::qrace_last_error_line(),
        ::qrace_last_error_column(),
        std::nullopt
    );
}

inline std::optional<std::string> take_text(char* text) {
    const std::unique_ptr<char, void (*)(char*)> owner(text, ::qrace_free_string);
    return from_native<std::optional<std::string>>(text);
}

/// Makes the circuit that adds a number to another: `b` becomes `a + b`, and `a` stays. Its
/// inverse subtracts.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `carry`, one qubit that is flipped where the sum is too large for `b`, and `helper`, one
/// qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
/// `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit adder(std::size_t num_state_qubits) {
    Arena arena;
    const auto num_state_qubits_native = to_native(num_state_qubits, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_adder(num_state_qubits_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Cancels a booking of the backend that has not started.
inline void backend_cancel_booking(const Backend& backend, const std::optional<std::string>& booking_id) {
    Arena arena;
    auto* backend_native = backend.get();
    const auto booking_id_native = to_native(booking_id, arena);
    check(::qrace_backend_cancel_booking(backend_native, booking_id_native));
}

/// Moves a booking of the backend that has not started to other times, in seconds since 1970, in
/// UTC. One that cannot be moved there stays as it is.
inline void backend_change_booking(
    const Backend& backend,
    const std::optional<std::string>& booking_id,
    double starts_at,
    double ends_at
) {
    Arena arena;
    auto* backend_native = backend.get();
    const auto booking_id_native = to_native(booking_id, arena);
    const auto starts_at_native = to_native(starts_at, arena);
    const auto ends_at_native = to_native(ends_at, arena);
    check(::qrace_backend_change_booking(backend_native, booking_id_native, starts_at_native, ends_at_native));
}

/// Books the backend from `starts_at` to `ends_at`, in seconds since 1970, in UTC. Meanwhile it runs
/// only the jobs of the token's user. The token must be for no project.
///
/// On success `*booking_id` is the id of the booking, text to free with `qrace_free_string`; on
/// failure it is null.
inline std::optional<std::string> backend_create_booking(const Backend& backend, double starts_at, double ends_at) {
    Arena arena;
    auto* backend_native = backend.get();
    const auto starts_at_native = to_native(starts_at, arena);
    const auto ends_at_native = to_native(ends_at, arena);
    char* booking_id_native = nullptr;
    check(::qrace_backend_create_booking(backend_native, starts_at_native, ends_at_native, &booking_id_native));
    return take_text(booking_id_native);
}

/// Asks the cloud what the backend allows in a booking, and writes it to `*rules`.
inline BookingRules backend_get_booking_rules(const Backend& backend) {
    auto* backend_native = backend.get();
    Native<BookingRules> rules_native{};
    check(::qrace_backend_get_booking_rules(backend_native, &rules_native));
    return from_native<BookingRules>(rules_native);
}

/// Asks the cloud for the bookings of the backend that have not ended, by when they start.
///
/// On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
inline Bookings backend_get_bookings(const Backend& backend) {
    auto* backend_native = backend.get();
    ::QraceBookings* bookings_native = nullptr;
    check(::qrace_backend_get_bookings(backend_native, &bookings_native));
    return Bookings(bookings_native);
}

/// Writes to `*info` what the server said of the backend when it was asked for it.
inline BackendInfo backend_get_info(const Backend& backend) {
    auto* backend_native = backend.get();
    Native<BackendInfo> info_native{};
    check(::qrace_backend_get_info(backend_native, &info_native));
    return from_native<BackendInfo>(info_native);
}

/// Asks the cloud for those bookings of the backend that are the token's user's own and have not
/// ended, by when they start.
///
/// On success `*bookings` is a handle to free with `qrace_bookings_free`; on failure it is null.
inline Bookings backend_get_my_bookings(const Backend& backend) {
    auto* backend_native = backend.get();
    ::QraceBookings* bookings_native = nullptr;
    check(::qrace_backend_get_my_bookings(backend_native, &bookings_native));
    return Bookings(bookings_native);
}

/// Asks the server for the gates of the backend and the qubits it couples, as its latest
/// calibration has them: what to transpile a circuit to before it is run.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
inline Target backend_get_target(const Backend& backend) {
    auto* backend_native = backend.get();
    ::QraceTarget* target_native = nullptr;
    check(::qrace_backend_get_target(backend_native, &target_native));
    return Target(target_native);
}

/// Sends circuits to be run, as one job, without waiting for it. `options` may be null for the
/// default ones.
///
/// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
/// not couple: a circuit of several qubits is best transpiled to `qrace_backend_get_target` first.
///
/// On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
inline Job backend_run(const Backend& backend, const Circuits& circuits, const RunOptions& options) {
    auto* backend_native = backend.get();
    auto* circuits_native = circuits.get();
    auto* options_native = options.get();
    ::QraceJob* job_native = nullptr;
    check(::qrace_backend_run(backend_native, circuits_native, options_native, &job_native));
    return Job(job_native);
}

/// Gives the backend at `index`, from 0, as a handle of its own.
///
/// On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
inline Backend backends_get_backend(const Backends& backends, std::size_t index) {
    Arena arena;
    auto* backends_native = backends.get();
    const auto index_native = to_native(index, arena);
    ::QraceBackend* backend_native = nullptr;
    check(::qrace_backends_get_backend(backends_native, index_native, &backend_native));
    return Backend(backend_native);
}

/// Writes to `*count` how many backends there are.
inline std::size_t backends_get_count(const Backends& backends) {
    auto* backends_native = backends.get();
    Native<std::size_t> count_native{};
    check(::qrace_backends_get_count(backends_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*booking` the booking at `index`, from 0.
inline Booking bookings_get_booking(const Bookings& bookings, std::size_t index) {
    Arena arena;
    auto* bookings_native = bookings.get();
    const auto index_native = to_native(index, arena);
    Native<Booking> booking_native{};
    check(::qrace_bookings_get_booking(bookings_native, index_native, &booking_native));
    return from_native<Booking>(booking_native);
}

/// Writes to `*count` how many bookings there are.
inline std::size_t bookings_get_count(const Bookings& bookings) {
    auto* bookings_native = bookings.get();
    Native<std::size_t> count_native{};
    check(::qrace_bookings_get_count(bookings_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Adds a copy of a circuit to the end of the list.
inline void circuits_add(const Circuits& circuits, const QuantumCircuit& circuit) {
    auto* circuits_native = circuits.get();
    auto* circuit_native = circuit.get();
    check(::qrace_circuits_add(circuits_native, circuit_native));
}

/// Makes a list of circuits, empty, to be sent as one job.
///
/// On success `*circuits` is a handle to free with `qrace_circuits_free`; on failure it is null.
inline Circuits circuits_new() {
    ::QraceCircuits* circuits_native = nullptr;
    check(::qrace_circuits_new(&circuits_native));
    return Circuits(circuits_native);
}

/// Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
/// becomes 3.0, and `qelib1.inc` becomes `stdgates.inc` with definitions of the gates that file
/// lacks and the program uses.
///
/// On success `*converted` is text to free with `qrace_free_string`; on failure it is null. A
/// program that does not say it is OpenQASM 2 is `QRACE_INVALID_INPUT`, and one with an `opaque`
/// gate `QRACE_UNSUPPORTED`.
inline std::optional<std::string> convert_qasm2(const std::optional<std::string>& qasm) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    char* converted_native = nullptr;
    check(::qrace_convert_qasm2(qasm_native, &converted_native));
    return take_text(converted_native);
}

/// Makes counts of keys from elsewhere, as those a device measured: `values[i]` is the count of
/// `keys[i]`. They are drawn and asked of an observable as those of a simulation are.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. Keys
/// and values that are not as many are `QRACE_INVALID_INPUT`, and so is a key given twice.
inline Counts counts_from_list(
    const std::vector<std::optional<std::string>>& keys,
    const std::vector<std::uint64_t>& values
) {
    Arena arena;
    const auto* keys_native = copy_array(keys, arena);
    const std::size_t key_count_native = get_length("key_count", {keys.size()});
    const auto* values_native = copy_array(values, arena);
    const std::size_t value_count_native = get_length("value_count", {values.size()});
    ::QraceCounts* counts_native = nullptr;
    check(::qrace_counts_from_list(keys_native, key_count_native, values_native, value_count_native, &counts_native));
    return Counts(counts_native);
}

/// Writes to `*entry` the key at `index`, from 0, and its count. The keys are in their order
/// as text: `00` before `01`.
inline Count counts_get(const Counts& counts, std::size_t index) {
    Arena arena;
    auto* counts_native = counts.get();
    const auto index_native = to_native(index, arena);
    Native<Count> entry_native{};
    check(::qrace_counts_get(counts_native, index_native, &entry_native));
    return from_native<Count>(entry_native);
}

/// Writes to `*count` how many keys the counts have: how many values of the bits were
/// measured, or how many operations of different names a circuit has.
inline std::size_t counts_get_count(const Counts& counts) {
    auto* counts_native = counts.get();
    Native<std::size_t> count_native{};
    check(::qrace_counts_get_count(counts_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
/// a register of bits. Each line ends with a line break.
///
/// `options` is null, or how to draw it. On success `*drawing` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
/// with both its sides.
inline std::optional<std::string> draw(const QuantumCircuit& circuit, const DrawOptions& options) {
    auto* circuit_native = circuit.get();
    auto* options_native = options.get();
    char* drawing_native = nullptr;
    check(::qrace_draw(circuit_native, options_native, &drawing_native));
    return take_text(drawing_native);
}

/// Draws what 1 to 4 runs counted as one such chart, to compare them: each key has a bar of each
/// run side by side, in the colour that the name of the run has above the chart.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null.
inline std::optional<std::string> draw_histogram_of_runs_svg(
    const HistogramRuns& runs,
    const HistogramOptions& options
) {
    auto* runs_native = runs.get();
    auto* options_native = options.get();
    char* svg_native = nullptr;
    check(::qrace_draw_histogram_of_runs_svg(runs_native, options_native, &svg_native));
    return take_text(svg_native);
}

/// Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
/// high as its count. It is one `<svg>` element that needs no other file.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null.
inline std::optional<std::string> draw_histogram_svg(const Counts& counts, const HistogramOptions& options) {
    auto* counts_native = counts.get();
    auto* options_native = options.get();
    char* svg_native = nullptr;
    check(::qrace_draw_histogram_svg(counts_native, options_native, &svg_native));
    return take_text(svg_native);
}

/// Draws a circuit as the text of a LaTeX file, for a paper, with in each column what `qrace_draw`
/// has in it. It uses the package quantikz, of version 1 or later.
///
/// `options` is null, or how to draw it. On success `*latex` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn with both its
/// sides.
inline std::optional<std::string> draw_latex(const QuantumCircuit& circuit, const LatexOptions& options) {
    auto* circuit_native = circuit.get();
    auto* options_native = options.get();
    char* latex_native = nullptr;
    check(::qrace_draw_latex(circuit_native, options_native, &latex_native));
    return take_text(latex_native);
}

/// Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
///
/// On success `*options` is a handle to free with `qrace_draw_options_free`; on failure it is
/// null.
inline DrawOptions draw_options_new() {
    ::QraceDrawOptions* options_native = nullptr;
    check(::qrace_draw_options_new(&options_native));
    return DrawOptions(options_native);
}

/// Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
/// `«`. A `fold` of -1 is for lines as long as the circuit.
inline void draw_options_set_fold(const DrawOptions& options, std::int32_t fold) {
    Arena arena;
    auto* options_native = options.get();
    const auto fold_native = to_native(fold, arena);
    check(::qrace_draw_options_set_fold(options_native, fold_native));
}

/// Draws a circuit as the text of an SVG file, for a page: one `<svg>` element that needs no
/// other file, with in each column what `qrace_draw` has in it.
///
/// `options` is null, or how to draw it. On success `*svg` is text to free with
/// `qrace_free_string`; on failure it is null. An `if` on what is measured is drawn
/// with both its sides.
inline std::optional<std::string> draw_svg(const QuantumCircuit& circuit, const SvgOptions& options) {
    auto* circuit_native = circuit.get();
    auto* options_native = options.get();
    char* svg_native = nullptr;
    check(::qrace_draw_svg(circuit_native, options_native, &svg_native));
    return take_text(svg_native);
}

/// Makes an ansatz as `qrace_real_amplitudes` does, with an `rz` on each qubit after each layer
/// of `ry`: `2 * (reps + 1)` parameters for each qubit.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit efficient_su2(std::size_t num_qubits, Entanglement entanglement, std::size_t reps) {
    Arena arena;
    const auto num_qubits_native = to_native(num_qubits, arena);
    const auto entanglement_native = to_native(entanglement, arena);
    const auto reps_native = to_native(reps, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_efficient_su2(num_qubits_native, entanglement_native, reps_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Writes to `*value` what an observable is expected to measure of the state a circuit leaves on the
/// noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
/// they are many.
///
/// `options` is null, or what is asked of the run. The circuit may measure and reset as it goes, and
/// what it leaves is then the state after that. The observable is on every qubit of the circuit.
inline double estimate_expectation_value(
    const QuantumCircuit& circuit,
    const SparsePauliOp& observable,
    const SimulationOptions& options
) {
    auto* circuit_native = circuit.get();
    auto* observable_native = observable.get();
    auto* options_native = options.get();
    Native<double> value_native{};
    check(::qrace_estimate_expectation_value(circuit_native, observable_native, options_native, &value_native));
    return from_native<double>(value_native);
}

/// Gives the circuit on the qubits of the device, which it names as hardware qubits: `$3`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null. It may outlive the fitted circuit.
inline QuantumCircuit fitted_circuit_get_circuit(const FittedCircuit& fitted) {
    auto* fitted_native = fitted.get();
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_fitted_circuit_get_circuit(fitted_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Writes to `*qubits` the qubit of the device that each qubit of the circuit is on at the end,
/// and to `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it
/// is freed. On a failure neither is written.
inline std::vector<std::size_t> fitted_circuit_get_final_layout(const FittedCircuit& fitted) {
    auto* fitted_native = fitted.get();
    const Native<std::size_t>* qubits_native = nullptr;
    std::size_t qubit_count_native = 0;
    check(::qrace_fitted_circuit_get_final_layout(fitted_native, &qubits_native, &qubit_count_native));
    return read_array<std::size_t>(qubits_native, qubit_count_native);
}

/// Writes to `*qubits` the qubit of the device that each qubit of the circuit starts on, and to
/// `*qubit_count` how many there are. The array is the fitted circuit's, and valid until it is
/// freed. On a failure neither is written.
inline std::vector<std::size_t> fitted_circuit_get_initial_layout(const FittedCircuit& fitted) {
    auto* fitted_native = fitted.get();
    const Native<std::size_t>* qubits_native = nullptr;
    std::size_t qubit_count_native = 0;
    check(::qrace_fitted_circuit_get_initial_layout(fitted_native, &qubits_native, &qubit_count_native));
    return read_array<std::size_t>(qubits_native, qubit_count_native);
}

/// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
/// indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
/// OpenQASM 3.
///
/// On success `*formatted` is text to free with `qrace_free_string`; on failure it is null.
inline std::optional<std::string> format_qasm(const std::optional<std::string>& qasm) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    char* formatted_native = nullptr;
    check(::qrace_format_qasm(qasm_native, &formatted_native));
    return take_text(formatted_native);
}

/// Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
/// counts them under. The circuit is the one that ran: that of a fitted circuit.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null. A bit
/// that is measured into and has no values, or not as many as the others, is
/// `QRACE_INVALID_INPUT`. A circuit that measures into a bit, or sets one, in an `if` on what it
/// measures is `QRACE_UNSUPPORTED`.
inline Counts get_counts_of_shots(const QuantumCircuit& circuit, const MeasuredBits& measured) {
    auto* circuit_native = circuit.get();
    auto* measured_native = measured.get();
    ::QraceCounts* counts_native = nullptr;
    check(::qrace_get_counts_of_shots(circuit_native, measured_native, &counts_native));
    return Counts(counts_native);
}

/// Writes to `*value` what an observable is expected to measure of the state a circuit leaves: its
/// mean over many shots, exactly.
///
/// The circuit is one that `qrace_get_statevector` takes, or one of Clifford gates alone, as `h`, `s`
/// and `cx` are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
inline double get_expectation_value(const QuantumCircuit& circuit, const SparsePauliOp& observable) {
    auto* circuit_native = circuit.get();
    auto* observable_native = observable.get();
    Native<double> value_native{};
    check(::qrace_get_expectation_value(circuit_native, observable_native, &value_native));
    return from_native<double>(value_native);
}

/// Writes to `*value` the mean of an observable over the shots that were counted.
///
/// The observable is of `I` and `Z` only, since a count says what each qubit was and nothing of
/// its phase: one with an `X` or a `Y` is `QRACE_INVALID_INPUT`. The last character of a key is
/// the bit of qubit 0, so qubit `i` is to be measured into bit `i`.
inline double get_expectation_value_of_counts(const Counts& counts, const SparsePauliOp& observable) {
    auto* counts_native = counts.get();
    auto* observable_native = observable.get();
    Native<double> value_native{};
    check(::qrace_get_expectation_value_of_counts(counts_native, observable_native, &value_native));
    return from_native<double>(value_native);
}

/// Works out how fast the value of an observable that a circuit is expected to measure grows with
/// each of its parameters, where the parameter `names[i]` has the value `values[i]`. Every
/// parameter is given one.
///
/// The circuit is one that `qrace_get_statevector` takes, whose gates change smoothly with its
/// parameters: any other is `QRACE_INVALID_INPUT`. It is run once forward and once back, whatever
/// the number of its parameters. On success `*gradient` is a handle to free with
/// `qrace_gradient_free`; on failure it is null.
inline Gradient get_gradient(
    const QuantumCircuit& circuit,
    const std::vector<std::optional<std::string>>& names,
    const std::vector<double>& values,
    const SparsePauliOp& observable
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto* names_native = copy_array(names, arena);
    const std::size_t name_count_native = get_length("name_count", {names.size()});
    const auto* values_native = copy_array(values, arena);
    const std::size_t value_count_native = get_length("value_count", {values.size()});
    auto* observable_native = observable.get();
    ::QraceGradient* gradient_native = nullptr;
    check(::qrace_get_gradient(circuit_native, names_native, name_count_native, values_native, value_count_native, observable_native, &gradient_native));
    return Gradient(gradient_native);
}

/// Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
/// null. Any other circuit is `QRACE_INVALID_INPUT`, since it leaves a different
/// state from shot to shot, and one of more than 28 qubits is `QRACE_UNSUPPORTED`.
inline Statevector get_statevector(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    ::QraceStatevector* statevector_native = nullptr;
    check(::qrace_get_statevector(circuit_native, &statevector_native));
    return Statevector(statevector_native);
}

/// The version of the library that is loaded, as `2027.1.6`. It may be another than the one a
/// program was compiled with.
///
/// On success `*version` is text to free with `qrace_free_string`; on failure it is null.
inline std::optional<std::string> get_version() {
    char* version_native = nullptr;
    check(::qrace_get_version(&version_native));
    return take_text(version_native);
}

/// Writes to `*values` the numbers of a gradient, in the order of the circuit's parameters, and to
/// `*value_count` how many there are. The array is the gradient's, and valid until the gradient is
/// freed. On a failure neither is written.
inline std::vector<double> gradient_get_values(const Gradient& gradient) {
    auto* gradient_native = gradient.get();
    const Native<double>* values_native = nullptr;
    std::size_t value_count_native = 0;
    check(::qrace_gradient_get_values(gradient_native, &values_native, &value_count_native));
    return read_array<double>(values_native, value_count_native);
}

/// Makes one step of a search: `oracle`, and then what turns the state about the one the search
/// starts from. That is what `state_preparation` makes of qubits at 0, or every value alike if
/// it is null.
///
/// The search is the start, and then this step as many times as `qrace_optimal_num_iterations`
/// says. A circuit that is not of gates only is `QRACE_INVALID_INPUT`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit grover_operator(const QuantumCircuit& oracle, const QuantumCircuit& state_preparation) {
    auto* oracle_native = oracle.get();
    auto* state_preparation_native = state_preparation.get();
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_grover_operator(oracle_native, state_preparation_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Makes the circuit that turns the sign of the amplitude of each marked value, and of no
/// other: what `qrace_grover_operator` looks for. A value is written as a key of counts is, qubit
/// 0 last: `011`. More than 400,000 digits together are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit grover_oracle(const std::vector<std::optional<std::string>>& marked_states) {
    Arena arena;
    const auto* marked_states_native = copy_array(marked_states, arena);
    const std::size_t marked_state_count_native = get_length("marked_state_count", {marked_states.size()});
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_grover_oracle(marked_states_native, marked_state_count_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Makes the options a histogram has unless told otherwise: its own size, for a light page.
///
/// On success `*options` is a handle to free with `qrace_histogram_options_free`; on failure it
/// is null.
inline HistogramOptions histogram_options_new() {
    ::QraceHistogramOptions* options_native = nullptr;
    check(::qrace_histogram_options_new(&options_native));
    return HistogramOptions(options_native);
}

/// Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
/// is not above 0, or is above 1000, is refused.
inline void histogram_options_set_scale(const HistogramOptions& options, double scale) {
    Arena arena;
    auto* options_native = options.get();
    const auto scale_native = to_native(scale, arena);
    check(::qrace_histogram_options_set_scale(options_native, scale_native));
}

/// Sets whether a bar is as high as the part of the shots that had its key, and not as their
/// count.
inline void histogram_options_set_should_show_probabilities(
    const HistogramOptions& options,
    bool should_show_probabilities
) {
    Arena arena;
    auto* options_native = options.get();
    const auto should_show_probabilities_native = to_native(should_show_probabilities, arena);
    check(::qrace_histogram_options_set_should_show_probabilities(options_native, should_show_probabilities_native));
}

/// Sets whether the chart is for a light page or a dark one.
inline void histogram_options_set_theme(const HistogramOptions& options, Theme theme) {
    Arena arena;
    auto* options_native = options.get();
    const auto theme_native = to_native(theme, arena);
    check(::qrace_histogram_options_set_theme(options_native, theme_native));
}

/// Adds a copy of what a run counted to the end of the list, with the name it has in the chart.
inline void histogram_runs_add(
    const HistogramRuns& runs,
    const std::optional<std::string>& name,
    const Counts& counts
) {
    Arena arena;
    auto* runs_native = runs.get();
    const auto name_native = to_native(name, arena);
    auto* counts_native = counts.get();
    check(::qrace_histogram_runs_add(runs_native, name_native, counts_native));
}

/// Makes a list of runs, empty, to be drawn in one chart.
///
/// On success `*runs` is a handle to free with `qrace_histogram_runs_free`; on failure it is null.
inline HistogramRuns histogram_runs_new() {
    ::QraceHistogramRuns* runs_native = nullptr;
    check(::qrace_histogram_runs_new(&runs_native));
    return HistogramRuns(runs_native);
}

/// Writes to `*clbits` the bits that the instruction at `index` writes, and to `*clbit_count` how
/// many there are. Those an `if_else` reads come before them, and one may come twice.
///
/// The array is the instructions', valid until they are freed.
inline std::vector<std::size_t> instructions_get_clbits(const Instructions& instructions, std::size_t index) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    const Native<std::size_t>* clbits_native = nullptr;
    std::size_t clbit_count_native = 0;
    check(::qrace_instructions_get_clbits(instructions_native, index_native, &clbits_native, &clbit_count_native));
    return read_array<std::size_t>(clbits_native, clbit_count_native);
}

/// Writes to `*clbits` the bits that the `if_else` at `index` is decided by, and to `*clbit_count`
/// how many there are: none for any other instruction.
///
/// The array is the instructions', valid until they are freed.
inline std::vector<std::size_t> instructions_get_condition_clbits(const Instructions& instructions, std::size_t index) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    const Native<std::size_t>* clbits_native = nullptr;
    std::size_t clbit_count_native = 0;
    check(::qrace_instructions_get_condition_clbits(instructions_native, index_native, &clbits_native, &clbit_count_native));
    return read_array<std::size_t>(clbits_native, clbit_count_native);
}

/// Writes to `*values` the numbers for which the `if_else` at `index` does its first block, and to
/// `*value_count` how many there are. The first of the bits that decide is the lowest bit of a
/// number. For any other number the `else` is done.
///
/// The array is the instructions', valid until they are freed.
inline std::vector<std::uint64_t> instructions_get_condition_values(
    const Instructions& instructions,
    std::size_t index
) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    const Native<std::uint64_t>* values_native = nullptr;
    std::size_t value_count_native = 0;
    check(::qrace_instructions_get_condition_values(instructions_native, index_native, &values_native, &value_count_native));
    return read_array<std::uint64_t>(values_native, value_count_native);
}

/// Writes to `*count` how many instructions there are.
inline std::size_t instructions_get_count(const Instructions& instructions) {
    auto* instructions_native = instructions.get();
    Native<std::size_t> count_native{};
    check(::qrace_instructions_get_count(instructions_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Gives what the `if_else` at `index` does if its condition does not hold: no instructions for one
/// without an `else`, or for one that is no `if_else`.
///
/// On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
/// is null.
inline Instructions instructions_get_else_block(const Instructions& instructions, std::size_t index) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    ::QraceInstructions* block_native = nullptr;
    check(::qrace_instructions_get_else_block(instructions_native, index_native, &block_native));
    return Instructions(block_native);
}

/// Gives what the `if_else` at `index` does if its condition holds: no instructions for one that is
/// no `if_else`.
///
/// On success `*block` is a handle of its own, to free with `qrace_instructions_free`; on failure it
/// is null.
inline Instructions instructions_get_if_block(const Instructions& instructions, std::size_t index) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    ::QraceInstructions* block_native = nullptr;
    check(::qrace_instructions_get_if_block(instructions_native, index_native, &block_native));
    return Instructions(block_native);
}

/// Writes to `*name` what the instruction at `index` is called: the name of a gate, or `gphase`,
/// `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
///
/// It is zero-terminated text the instructions own, valid until they are freed.
inline std::optional<std::string> instructions_get_name(const Instructions& instructions, std::size_t index) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    Native<std::optional<std::string>> name_native{};
    check(::qrace_instructions_get_name(instructions_native, index_native, &name_native));
    return from_native<std::optional<std::string>>(name_native);
}

/// Writes to `*params` the numbers of the instruction at `index`, and to `*param_count` how many
/// there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
/// `set_bit` gives a bit.
///
/// The array is the instructions', valid until they are freed.
inline std::vector<double> instructions_get_params(const Instructions& instructions, std::size_t index) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    const Native<double>* params_native = nullptr;
    std::size_t param_count_native = 0;
    check(::qrace_instructions_get_params(instructions_native, index_native, &params_native, &param_count_native));
    return read_array<double>(params_native, param_count_native);
}

/// Writes to `*qubits` the qubits that the instruction at `index` is on, and to `*qubit_count` how
/// many there are. The controls of a gate come first, and one of an `if_else` may come twice.
///
/// The array is the instructions', valid until they are freed.
inline std::vector<std::size_t> instructions_get_qubits(const Instructions& instructions, std::size_t index) {
    Arena arena;
    auto* instructions_native = instructions.get();
    const auto index_native = to_native(index, arena);
    const Native<std::size_t>* qubits_native = nullptr;
    std::size_t qubit_count_native = 0;
    check(::qrace_instructions_get_qubits(instructions_native, index_native, &qubits_native, &qubit_count_native));
    return read_array<std::size_t>(qubits_native, qubit_count_native);
}

/// Asks the backend to cancel the job.
inline void job_cancel(const Job& job) {
    auto* job_native = job.get();
    check(::qrace_job_cancel(job_native));
}

/// Writes to `*info` how the job was measured.
inline JobDataInfo job_data_get_info(const JobData& data) {
    auto* data_native = data.get();
    Native<JobDataInfo> info_native{};
    check(::qrace_job_data_get_info(data_native, &info_native));
    return from_native<JobDataInfo>(info_native);
}

/// Writes to `*measurement` what the measurement at `index`, from 0, was of. Those of the first
/// circuit come first, in the order they were made.
inline Measurement job_data_get_measurement(const JobData& data, std::size_t index) {
    Arena arena;
    auto* data_native = data.get();
    const auto index_native = to_native(index, arena);
    Native<Measurement> measurement_native{};
    check(::qrace_job_data_get_measurement(data_native, index_native, &measurement_native));
    return from_native<Measurement>(measurement_native);
}

/// Gives the points of the measurement at `index`, from 0: one for each shot, or only their mean;
/// at `QRACE_MEAS_RAW`, the signal at each nanosecond.
///
/// `*points` is an array of the data's, of `*point_count` points: do not free it. It is valid until
/// the data are freed.
inline std::vector<Complex> job_data_get_points(const JobData& data, std::size_t index) {
    Arena arena;
    auto* data_native = data.get();
    const auto index_native = to_native(index, arena);
    const Native<Complex>* points_native = nullptr;
    std::size_t point_count_native = 0;
    check(::qrace_job_data_get_points(data_native, index_native, &points_native, &point_count_native));
    return read_array<Complex>(points_native, point_count_native);
}

/// Reads a file that `qrace_job_save_data` wrote.
///
/// On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
inline JobData job_data_read(const std::optional<std::string>& path) {
    Arena arena;
    const auto path_native = to_native(path, arena);
    ::QraceJobData* data_native = nullptr;
    check(::qrace_job_data_read(path_native, &data_native));
    return JobData(data_native);
}

/// Waits until the job has ended, and gets all that it measured: also at `QRACE_MEAS_CLASSIFIED`,
/// the points that the bits were worked out from.
///
/// On success `*data` is a handle to free with `qrace_job_data_free`; on failure it is null.
inline JobData job_get_data(const Job& job) {
    auto* job_native = job.get();
    ::QraceJobData* data_native = nullptr;
    check(::qrace_job_get_data(job_native, &data_native));
    return JobData(data_native);
}

/// Writes to `*job_id` the id that the server knows the job by, for `qrace_provider_get_job`.
///
/// It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
inline std::optional<std::string> job_get_id(const Job& job) {
    auto* job_native = job.get();
    Native<std::optional<std::string>> job_id_native{};
    check(::qrace_job_get_id(job_native, &job_id_native));
    return from_native<std::optional<std::string>>(job_id_native);
}

/// Waits until the job has ended, and gives what its circuits measured. A job that failed or was
/// cancelled is refused with the reason.
///
/// On success `*result` is a handle to free with `qrace_job_result_free`; on failure it is null.
inline JobResult job_get_result(const Job& job) {
    auto* job_native = job.get();
    ::QraceJobResult* result_native = nullptr;
    check(::qrace_job_get_result(job_native, &result_native));
    return JobResult(result_native);
}

/// Asks the server how far the job is, and writes it to `*job_status`.
inline JobStatus job_get_status(const Job& job) {
    auto* job_native = job.get();
    Native<JobStatus> job_status_native{};
    check(::qrace_job_get_status(job_native, &job_status_native));
    return from_native<JobStatus>(job_status_native);
}

/// Writes to `*count` how many circuits the job had.
inline std::size_t job_result_get_circuit_count(const JobResult& result) {
    auto* result_native = result.get();
    Native<std::size_t> count_native{};
    check(::qrace_job_result_get_circuit_count(result_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Gives how many shots gave each value of the bits of the circuit at `index`, from 0. There are
/// counts at `QRACE_MEAS_CLASSIFIED` only.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
inline Counts job_result_get_counts(const JobResult& result, std::size_t index) {
    Arena arena;
    auto* result_native = result.get();
    const auto index_native = to_native(index, arena);
    ::QraceCounts* counts_native = nullptr;
    check(::qrace_job_result_get_counts(result_native, index_native, &counts_native));
    return Counts(counts_native);
}

/// Writes to `*meas_level` how far the backend worked out what it measured.
inline MeasLevel job_result_get_meas_level(const JobResult& result) {
    auto* result_native = result.get();
    Native<MeasLevel> meas_level_native{};
    check(::qrace_job_result_get_meas_level(result_native, &meas_level_native));
    return from_native<MeasLevel>(meas_level_native);
}

/// Writes to `*count` how many bits of the circuit at `index`, from 0, have points: those that it
/// measured. There are points at `QRACE_MEAS_KERNELED` and at `QRACE_MEAS_RAW` only.
inline std::size_t job_result_get_measured_bit_count(const JobResult& result, std::size_t index) {
    Arena arena;
    auto* result_native = result.get();
    const auto index_native = to_native(index, arena);
    Native<std::size_t> count_native{};
    check(::qrace_job_result_get_measured_bit_count(result_native, index_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Gives the value of the bits of each shot of the circuit at `index`, from 0, as a line of text
/// for each, in the order the shots were run. They are at `QRACE_MEAS_CLASSIFIED` only.
///
/// On success `*memory` is text to free with `qrace_free_string`; on failure it is null.
inline std::optional<std::string> job_result_get_memory(const JobResult& result, std::size_t index) {
    Arena arena;
    auto* result_native = result.get();
    const auto index_native = to_native(index, arena);
    char* memory_native = nullptr;
    check(::qrace_job_result_get_memory(result_native, index_native, &memory_native));
    return take_text(memory_native);
}

/// Gives the points of a measured bit of the circuit at `index`, both from 0, the lowest bit first:
/// at `QRACE_MEAS_KERNELED` a point for each shot, or only their mean; at `QRACE_MEAS_RAW` the
/// signal at each nanosecond.
///
/// `*points` is an array of the result's, of `*point_count` points: do not free it. It is valid
/// until the result is freed.
inline std::vector<Complex> job_result_get_points(
    const JobResult& result,
    std::size_t index,
    std::size_t measured_bit
) {
    Arena arena;
    auto* result_native = result.get();
    const auto index_native = to_native(index, arena);
    const auto measured_bit_native = to_native(measured_bit, arena);
    const Native<Complex>* points_native = nullptr;
    std::size_t point_count_native = 0;
    check(::qrace_job_result_get_points(result_native, index_native, measured_bit_native, &points_native, &point_count_native));
    return read_array<Complex>(points_native, point_count_native);
}

/// Writes to `*shots` how many times each circuit was run.
inline std::uint64_t job_result_get_shots(const JobResult& result) {
    auto* result_native = result.get();
    Native<std::uint64_t> shots_native{};
    check(::qrace_job_result_get_shots(result_native, &shots_native));
    return from_native<std::uint64_t>(shots_native);
}

/// Waits until the job has ended, and saves the file of all that it measured, over any file at
/// `path`. It is a `.npz` file, which `qrace_job_data_read` reads, and so does numpy.
inline void job_save_data(const Job& job, const std::optional<std::string>& path) {
    Arena arena;
    auto* job_native = job.get();
    const auto path_native = to_native(path, arena);
    check(::qrace_job_save_data(job_native, path_native));
}

/// Waits until the job has ended, or for `timeout` seconds, and writes to `*job_status` how far it
/// is then. A job that has not ended is no failure: it may be waited for again.
inline JobStatus job_wait(const Job& job, double timeout) {
    Arena arena;
    auto* job_native = job.get();
    const auto timeout_native = to_native(timeout, arena);
    Native<JobStatus> job_status_native{};
    check(::qrace_job_wait(job_native, timeout_native, &job_status_native));
    return from_native<JobStatus>(job_status_native);
}

/// Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
///
/// On success `*options` is a handle to free with `qrace_latex_options_free`; on failure it is
/// null.
inline LatexOptions latex_options_new() {
    ::QraceLatexOptions* options_native = nullptr;
    check(::qrace_latex_options_new(&options_native));
    return LatexOptions(options_native);
}

/// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
/// marked with `…`. A `fold` of -1 is for one row as long as the circuit.
inline void latex_options_set_fold(const LatexOptions& options, std::int32_t fold) {
    Arena arena;
    auto* options_native = options.get();
    const auto fold_native = to_native(fold, arena);
    check(::qrace_latex_options_set_fold(options_native, fold_native));
}

/// Makes measured bits with no bit in them.
///
/// On success `*measured` is a handle to free with `qrace_measured_bits_free`; on failure it
/// is null.
inline MeasuredBits measured_bits_new() {
    ::QraceMeasuredBits* measured_native = nullptr;
    check(::qrace_measured_bits_new(&measured_native));
    return MeasuredBits(measured_native);
}

/// Sets what a bit was measured as: under its name, `c[0]`, a 0 or a 1 for every measurement into
/// it, shot by shot, as qrace-control gives it. The bits take a copy.
inline void measured_bits_set(
    const MeasuredBits& measured,
    const std::optional<std::string>& name,
    const std::vector<double>& values
) {
    Arena arena;
    auto* measured_native = measured.get();
    const auto name_native = to_native(name, arena);
    const auto* values_native = copy_array(values, arena);
    const std::size_t value_count_native = get_length("value_count", {values.size()});
    check(::qrace_measured_bits_set(measured_native, name_native, values_native, value_count_native));
}

/// Gives the state after the measurement, as one of its own.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`, which may outlive the
/// measured state; on failure it is null.
inline Statevector measured_state_get_statevector(const MeasuredState& measured) {
    auto* measured_native = measured.get();
    ::QraceStatevector* statevector_native = nullptr;
    check(::qrace_measured_state_get_statevector(measured_native, &statevector_native));
    return Statevector(statevector_native);
}

/// Gives what the qubits were, as text to free with `qrace_free_string`: the first that was measured is
/// the last character. On failure `*value` is null.
inline std::optional<std::string> measured_state_get_value(const MeasuredState& measured) {
    auto* measured_native = measured.get();
    char* value_native = nullptr;
    check(::qrace_measured_state_get_value(measured_native, &value_native));
    return take_text(value_native);
}

/// Makes the circuit that multiplies two numbers: `product` becomes `a * b`, and `a` and `b`
/// stay.
///
/// The registers are `a` and `b`, of `num_state_qubits` each with the lowest bit first, then
/// `product`, twice as long, and `helper`, one qubit. The last two have to be 0, and `helper`
/// is 0 again after. More than 128 qubits a number are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit multiplier(std::size_t num_state_qubits) {
    Arena arena;
    const auto num_state_qubits_native = to_native(num_state_qubits, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_multiplier(num_state_qubits_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
/// the one added last counts.
///
/// `gate` is the name of the gates it is for, such as `cx`, or null for every gate and for qubits
/// that wait or are read. It is for every qubit if `qubit_count` is 0, for that qubit if it is 1, and
/// for the gates on exactly those qubits if it is more. The model takes a copy of `local`, which has
/// no local noise of its own.
inline void noise_model_add_local(
    const NoiseModel& noise,
    const std::optional<std::string>& gate,
    const std::vector<std::size_t>& qubits,
    const NoiseModel& local
) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto gate_native = to_native(gate, arena);
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    auto* local_native = local.get();
    check(::qrace_noise_model_add_local(noise_native, gate_native, qubits_native, qubit_count_native, local_native));
}

/// Makes a noise model without noise, to set the noise of.
///
/// On success `*noise` is a handle to free with `qrace_noise_model_free`; on failure it is null.
inline NoiseModel noise_model_new() {
    ::QraceNoiseModel* noise_native = nullptr;
    check(::qrace_noise_model_new(&noise_native));
    return NoiseModel(noise_native);
}

/// Sets the chance that a gate flips a qubit it is on: an X after it.
inline void noise_model_set_bit_flip(const NoiseModel& noise, double chance) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto chance_native = to_native(chance, arena);
    check(::qrace_noise_model_set_bit_flip(noise_native, chance_native));
}

/// Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
inline void noise_model_set_depolarizing(const NoiseModel& noise, double chance) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto chance_native = to_native(chance, arena);
    check(::qrace_noise_model_set_depolarizing(noise_native, chance_native));
}

/// Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
/// nothing on each, and not nothing on both. Each of these 15 is as likely.
inline void noise_model_set_depolarizing_pair(const NoiseModel& noise, double chance) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto chance_native = to_native(chance, arena);
    check(::qrace_noise_model_set_depolarizing_pair(noise_native, chance_native));
}

/// Sets the same chance as `qrace_noise_model_set_depolarizing` for a gate on two qubits or more,
/// for each of its qubits.
inline void noise_model_set_depolarizing_two_qubit(const NoiseModel& noise, double chance) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto chance_native = to_native(chance, arena);
    check(::qrace_noise_model_set_depolarizing_two_qubit(noise_native, chance_native));
}

/// Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
inline void noise_model_set_phase_flip(const NoiseModel& noise, double chance) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto chance_native = to_native(chance, arena);
    check(::qrace_noise_model_set_phase_flip(noise_native, chance_native));
}

/// Sets the chance that a qubit at 0 is read as 1.
inline void noise_model_set_readout_0_as_1(const NoiseModel& noise, double chance) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto chance_native = to_native(chance, arena);
    check(::qrace_noise_model_set_readout_0_as_1(noise_native, chance_native));
}

/// Sets the chance that a qubit at 1 is read as 0.
inline void noise_model_set_readout_1_as_0(const NoiseModel& noise, double chance) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto chance_native = to_native(chance, arena);
    check(::qrace_noise_model_set_readout_1_as_0(noise_native, chance_native));
}

/// Sets how a qubit loses its state as time passes, during a `delay` and during each gate. All
/// three times are in seconds.
///
/// `t1` is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, `t2` how long
/// the phase between 0 and 1 takes to fade to 37%, at most twice `t1`, and `gate_seconds` how
/// long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
inline void noise_model_set_relaxation(const NoiseModel& noise, double t1, double t2, double gate_seconds) {
    Arena arena;
    auto* noise_native = noise.get();
    const auto t1_native = to_native(t1, arena);
    const auto t2_native = to_native(t2, arena);
    const auto gate_seconds_native = to_native(gate_seconds, arena);
    check(::qrace_noise_model_set_relaxation(noise_native, t1_native, t2_native, gate_seconds_native));
}

/// Writes to `*num_iterations` how many steps of a search make a marked value most likely to be
/// measured, where `num_solutions` of the values of `num_qubits` qubits are marked and the
/// search starts from every value alike. More steps than this make it less likely again.
///
/// More than 52 qubits are `QRACE_UNSUPPORTED`.
inline std::uint32_t optimal_num_iterations(std::uint64_t num_solutions, std::size_t num_qubits) {
    Arena arena;
    const auto num_solutions_native = to_native(num_solutions, arena);
    const auto num_qubits_native = to_native(num_qubits, arena);
    Native<std::uint32_t> num_iterations_native{};
    check(::qrace_optimal_num_iterations(num_solutions_native, num_qubits_native, &num_iterations_native));
    return from_native<std::uint32_t>(num_iterations_native);
}

/// Makes the circuit that estimates the phase of `unitary`, on qubits in a state that it turns
/// by a part `φ` of a whole turn and changes in no other way.
///
/// The first `num_evaluation_qubits` qubits are measured afterwards: the number they make,
/// divided by `2^num_evaluation_qubits`, is `φ`, or most likely one of the two nearest to it.
/// The qubits of `unitary` follow them. More than 30 evaluation qubits are `QRACE_INVALID_INPUT`,
/// and so is a `unitary` that is not of gates only. More than 900,000 gates of it are
/// `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit phase_estimation(std::size_t num_evaluation_qubits, const QuantumCircuit& unitary) {
    Arena arena;
    const auto num_evaluation_qubits_native = to_native(num_evaluation_qubits, arena);
    auto* unitary_native = unitary.get();
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_phase_estimation(num_evaluation_qubits_native, unitary_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Makes the circuit that gives qubits at 0 a state. `amplitudes` has an amplitude for each
/// value of the qubits, as `qrace_statevector_get_amplitudes` gives them.
///
/// The squares of their sizes add up to 1, or they are `QRACE_INVALID_INPUT`. A state of more
/// than 16 qubits is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit prepare_state(const std::vector<Complex>& amplitudes) {
    Arena arena;
    const auto* amplitudes_native = copy_array(amplitudes, arena);
    const std::size_t amplitude_count_native = get_length("amplitude_count", {amplitudes.size()});
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_prepare_state(amplitudes_native, amplitude_count_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Writes to `*count` how many projects there are.
inline std::size_t projects_get_count(const Projects& projects) {
    auto* projects_native = projects.get();
    Native<std::size_t> count_native{};
    check(::qrace_projects_get_count(projects_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*project` the project at `index`, from 0.
inline Project projects_get_project(const Projects& projects, std::size_t index) {
    Arena arena;
    auto* projects_native = projects.get();
    const auto index_native = to_native(index, arena);
    Native<Project> project_native{};
    check(::qrace_projects_get_project(projects_native, index_native, &project_native));
    return from_native<Project>(project_native);
}

/// Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
/// read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
/// for no project.
///
/// On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
/// failure it is null.
inline std::optional<std::string> provider_create_time_request(
    const Provider& provider,
    const std::optional<std::string>& project_id,
    double qpu_seconds,
    const std::optional<std::string>& reason
) {
    Arena arena;
    auto* provider_native = provider.get();
    const auto project_id_native = to_native(project_id, arena);
    const auto qpu_seconds_native = to_native(qpu_seconds, arena);
    const auto reason_native = to_native(reason, arena);
    char* request_id_native = nullptr;
    check(::qrace_provider_create_time_request(provider_native, project_id_native, qpu_seconds_native, reason_native, &request_id_native));
    return take_text(request_id_native);
}

/// Asks the server for the quantum computer of a name.
///
/// On success `*backend` is a handle to free with `qrace_backend_free`; on failure it is null.
inline Backend provider_get_backend(const Provider& provider, const std::optional<std::string>& name) {
    Arena arena;
    auto* provider_native = provider.get();
    const auto name_native = to_native(name, arena);
    ::QraceBackend* backend_native = nullptr;
    check(::qrace_provider_get_backend(provider_native, name_native, &backend_native));
    return Backend(backend_native);
}

/// Asks the server for the quantum computers it knows, those that are offline too.
///
/// On success `*backends` is a handle to free with `qrace_backends_free`; on failure it is null.
inline Backends provider_get_backends(const Provider& provider) {
    auto* provider_native = provider.get();
    ::QraceBackends* backends_native = nullptr;
    check(::qrace_provider_get_backends(provider_native, &backends_native));
    return Backends(backends_native);
}

/// Gives the same runner as a provider for one of the client's own users: the jobs that it sends and
/// finds are that user's alone. It is for a program that sends jobs for others, as a server does.
/// `provider` must have been made with a key.
///
/// On success `*user_provider` is a handle to free with `qrace_provider_free`; on failure it is null.
inline Provider provider_get_for_user(const Provider& provider, const std::optional<std::string>& user) {
    Arena arena;
    auto* provider_native = provider.get();
    const auto user_native = to_native(user, arena);
    ::QraceProvider* user_provider_native = nullptr;
    check(::qrace_provider_get_for_user(provider_native, user_native, &user_provider_native));
    return Provider(user_provider_native);
}

/// Asks the server for a job that was sent before, by its id, from this program or another. The
/// bits of its counts are in one register, as the server does not know the names of others.
///
/// On success `*job` is a handle to free with `qrace_job_free`; on failure it is null.
inline Job provider_get_job(const Provider& provider, const std::optional<std::string>& job_id) {
    Arena arena;
    auto* provider_native = provider.get();
    const auto job_id_native = to_native(job_id, arena);
    ::QraceJob* job_native = nullptr;
    check(::qrace_provider_get_job(provider_native, job_id_native, &job_native));
    return Job(job_native);
}

/// Asks the cloud for the projects of the token's user, by name. The token must be for no project.
///
/// On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
inline Projects provider_get_projects(const Provider& provider) {
    auto* provider_native = provider.get();
    ::QraceProjects* projects_native = nullptr;
    check(::qrace_provider_get_projects(provider_native, &projects_native));
    return Projects(projects_native);
}

/// Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
/// must be for no project.
///
/// On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
inline Requests provider_get_requests(const Provider& provider) {
    auto* provider_native = provider.get();
    ::QraceRequests* requests_native = nullptr;
    check(::qrace_provider_get_requests(provider_native, &requests_native));
    return Requests(requests_native);
}

/// Makes a provider of the cloud at `url`, such as `https://cloud.example.com/api/v1`. `token` is one
/// that its page Tokens gave. Nothing is sent yet.
///
/// On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
inline Provider provider_new(const std::optional<std::string>& url, const std::optional<std::string>& token) {
    Arena arena;
    const auto url_native = to_native(url, arena);
    const auto token_native = to_native(token, arena);
    ::QraceProvider* provider_native = nullptr;
    check(::qrace_provider_new(url_native, token_native, &provider_native));
    return Provider(provider_native);
}

/// Makes a provider of the runner at `url`, such as `http://192.168.1.20:8010`, with no cloud in
/// between. The admin of the runner must have registered the public key of `client`; `key_file`
/// is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
/// that not every user of this computer can read. The key signs each request and is never sent.
/// Nothing is sent yet.
///
/// On success `*provider` is a handle to free with `qrace_provider_free`; on failure it is null.
inline Provider provider_new_with_key(
    const std::optional<std::string>& url,
    const std::optional<std::string>& client,
    const std::optional<std::string>& key_file
) {
    Arena arena;
    const auto url_native = to_native(url, arena);
    const auto client_native = to_native(client, arena);
    const auto key_file_native = to_native(key_file, arena);
    ::QraceProvider* provider_native = nullptr;
    check(::qrace_provider_new_with_key(url_native, client_native, key_file_native, &provider_native));
    return Provider(provider_native);
}

/// Makes the ansatz of QAOA for a cost to make the least: every value alike, and then `reps`
/// times the evolution under the cost, `e^(-i·gamma·C)`, and an `rx(2·beta)` on each qubit.
///
/// Its parameters are `beta_0`, `beta_1` and on, and then `gamma_0` and on. The strings of a
/// cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
/// is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit qaoa_ansatz(const SparsePauliOp& cost_operator, std::size_t reps) {
    Arena arena;
    auto* cost_operator_native = cost_operator.get();
    const auto reps_native = to_native(reps, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_qaoa_ansatz(cost_operator_native, reps_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Makes the Fourier transform of a state of `num_qubits` qubits: the amplitude of each number
/// `y` becomes the sum of `e^(2πi·x·y/N)/√N` times the amplitude of `x`, over all `N` numbers
/// `x`. Its inverse undoes it. More than 1024 qubits are `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit qft(std::size_t num_qubits) {
    Arena arena;
    const auto num_qubits_native = to_native(num_qubits, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_qft(num_qubits_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Adds `size` bits under a name. They are numbered after the bits there are.
inline void quantum_circuit_add_classical_register(
    const QuantumCircuit& circuit,
    std::size_t size,
    const std::optional<std::string>& name
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto size_native = to_native(size, arena);
    const auto name_native = to_native(name, arena);
    check(::qrace_quantum_circuit_add_classical_register(circuit_native, size_native, name_native));
}

/// Adds `size` qubits under a name. They are numbered after the qubits there are.
inline void quantum_circuit_add_quantum_register(
    const QuantumCircuit& circuit,
    std::size_t size,
    const std::optional<std::string>& name
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto size_native = to_native(size, arena);
    const auto name_native = to_native(name, arena);
    check(::qrace_quantum_circuit_add_quantum_register(circuit_native, size_native, name_native));
}

/// Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
/// what the `h`, `cx` and `rz` of a wrapper call.
///
/// `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
/// order: controls before targets. `rz` is `("rz", &phi, 1, &qubit, 1)`.
inline void quantum_circuit_append(
    const QuantumCircuit& circuit,
    const std::optional<std::string>& name,
    const std::vector<double>& params,
    const std::vector<std::size_t>& qubits
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto name_native = to_native(name, arena);
    const auto* params_native = copy_array(params, arena);
    const std::size_t param_count_native = get_length("param_count", {params.size()});
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    check(::qrace_quantum_circuit_append(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native));
}

/// Applies a gate by its name, with angles written as OpenQASM 3 writes them: `theta`, or
/// `2 * theta + pi / 2`.
///
/// A name in `params` that the program does not have is a new parameter of the circuit, for
/// `qrace_quantum_circuit_assign_parameters` to give a value.
inline void quantum_circuit_append_expressions(
    const QuantumCircuit& circuit,
    const std::optional<std::string>& name,
    const std::vector<std::optional<std::string>>& params,
    const std::vector<std::size_t>& qubits
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto name_native = to_native(name, arena);
    const auto* params_native = copy_array(params, arena);
    const std::size_t param_count_native = get_length("param_count", {params.size()});
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    check(::qrace_quantum_circuit_append_expressions(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native));
}

/// Makes the circuit with parameters given values: `values[i]` is for the parameter
/// `names[i]`. The parameters it is not given stay parameters, and `circuit` is not changed.
///
/// An integer is given as a whole number, and a `bool` or a `bit` as 0 or 1. On success
/// `*assigned` is a handle to free with `qrace_quantum_circuit_free`; on failure it is null. A
/// name that is no parameter of the circuit is `QRACE_INVALID_INPUT`, and so are names and values
/// that are not as many.
inline QuantumCircuit quantum_circuit_assign_parameters(
    const QuantumCircuit& circuit,
    const std::vector<std::optional<std::string>>& names,
    const std::vector<double>& values
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto* names_native = copy_array(names, arena);
    const std::size_t name_count_native = get_length("name_count", {names.size()});
    const auto* values_native = copy_array(values, arena);
    const std::size_t value_count_native = get_length("value_count", {values.size()});
    ::QraceQuantumCircuit* assigned_native = nullptr;
    check(::qrace_quantum_circuit_assign_parameters(circuit_native, names_native, name_count_native, values_native, value_count_native, &assigned_native));
    return QuantumCircuit(assigned_native);
}

/// Keeps what is before it on these qubits apart from what is after it, in a drawing and when
/// gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
inline void quantum_circuit_barrier(const QuantumCircuit& circuit, const std::vector<std::size_t>& qubits) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    check(::qrace_quantum_circuit_barrier(circuit_native, qubits_native, qubit_count_native));
}

/// Makes a circuit with another after it: qubit `n` of `other` is `qubits[n]` of `circuit`, and
/// bit `n` is `clbits[n]`. With no qubits given they are the first of `circuit`, and so with the
/// bits.
///
/// `circuit` keeps its program and its parameters. `other` is written as the instructions it
/// comes to, so its parameters need values. On success `*composed` is a handle to free with
/// `qrace_quantum_circuit_free`; on failure it is null. A `circuit` that defines a gate of
/// `stdgates.inc` itself is `QRACE_UNSUPPORTED`, and one with an `end` is `QRACE_INVALID_INPUT`.
inline QuantumCircuit quantum_circuit_compose(
    const QuantumCircuit& circuit,
    const QuantumCircuit& other,
    const std::vector<std::size_t>& qubits,
    const std::vector<std::size_t>& clbits
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    auto* other_native = other.get();
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    const auto* clbits_native = copy_array(clbits, arena);
    const std::size_t clbit_count_native = get_length("clbit_count", {clbits.size()});
    ::QraceQuantumCircuit* composed_native = nullptr;
    check(::qrace_quantum_circuit_compose(circuit_native, other_native, qubits_native, qubit_count_native, clbits_native, clbit_count_native, &composed_native));
    return QuantumCircuit(composed_native);
}

/// Makes the circuit that does what another does where `num_ctrl_qubits` more qubits are all 1.
/// They are its first qubits, in a register `control`. A circuit that measures, resets, sets a
/// bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
///
/// On success `*controlled` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
inline QuantumCircuit quantum_circuit_control(const QuantumCircuit& circuit, std::size_t num_ctrl_qubits) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto num_ctrl_qubits_native = to_native(num_ctrl_qubits, arena);
    ::QraceQuantumCircuit* controlled_native = nullptr;
    check(::qrace_quantum_circuit_control(circuit_native, num_ctrl_qubits_native, &controlled_native));
    return QuantumCircuit(controlled_native);
}

/// Makes a circuit that is the same as another, and apart from it: a change to one is no change
/// to the other. One may then be simulated on a thread while the other is added to.
///
/// On success `*copy` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit quantum_circuit_copy(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    ::QraceQuantumCircuit* copy_native = nullptr;
    check(::qrace_quantum_circuit_copy(circuit_native, &copy_native));
    return QuantumCircuit(copy_native);
}

/// Gives how many of each operation the circuit has, by name: 1 for the key `cx`, 2 for
/// `measure`. A barrier is counted too. The circuit is evaluated for it.
///
/// On success `*counts` is a handle to read as the counts of a simulation are and to free with
/// `qrace_counts_free`; on failure it is null.
inline Counts quantum_circuit_count_ops(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    ::QraceCounts* counts_native = nullptr;
    check(::qrace_quantum_circuit_count_ops(circuit_native, &counts_native));
    return Counts(counts_native);
}

/// Makes these qubits wait for a duration in a unit: `ns`, `us`, `ms` or `s`. With no qubits,
/// `qubit_count` 0, all of them wait. A duration below 0, or one that is no number, is refused.
inline void quantum_circuit_delay(
    const QuantumCircuit& circuit,
    double duration,
    const std::vector<std::size_t>& qubits,
    const std::optional<std::string>& unit
) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto duration_native = to_native(duration, arena);
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    const auto unit_native = to_native(unit, arena);
    check(::qrace_quantum_circuit_delay(circuit_native, duration_native, qubits_native, qubit_count_native, unit_native));
}

/// Writes to `*depth` how many steps the circuit takes if operations on different qubits are
/// done at once: the longest row of operations that each wait for the one before. A barrier is
/// no step.
///
/// The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
/// drawn.
inline std::size_t quantum_circuit_depth(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    Native<std::size_t> depth_native{};
    check(::qrace_quantum_circuit_depth(circuit_native, &depth_native));
    return from_native<std::size_t>(depth_native);
}

/// Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
/// is read too, converted first as `qrace_convert_qasm2` converts one.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit quantum_circuit_from_qasm(const std::optional<std::string>& qasm) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_quantum_circuit_from_qasm(qasm_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
/// from beside it, and its statements are part of the circuit.
///
/// `path` is where the file is, as UTF-8 text. On success `*circuit` is a handle to free with
/// `qrace_quantum_circuit_free`; on failure it is null. A mistake in an included file is at the
/// line and column of the `include`, and its message names the file and the place in it. A
/// program that holds a zero byte, where a text of C ends, is refused.
inline QuantumCircuit quantum_circuit_from_qasm_file(const std::optional<std::string>& path) {
    Arena arena;
    const auto path_native = to_native(path, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_quantum_circuit_from_qasm_file(path_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
/// of their bits.
inline Register quantum_circuit_get_creg(const QuantumCircuit& circuit, std::size_t index) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto index_native = to_native(index, arena);
    Native<Register> creg_native{};
    check(::qrace_quantum_circuit_get_creg(circuit_native, index_native, &creg_native));
    return from_native<Register>(creg_native);
}

/// Writes to `*count` how many classical registers the circuit has.
inline std::size_t quantum_circuit_get_creg_count(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    Native<std::size_t> count_native{};
    check(::qrace_quantum_circuit_get_creg_count(circuit_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
/// the gates of `stdgates.inc`, and its angles are worked out.
///
/// On success `*instructions` is a handle to free with `qrace_instructions_free`; on failure it is
/// null. A circuit with parameters that have no value is `QRACE_INVALID_INPUT`, and one that decides
/// anything but an `if` or a `switch` by what it measures is `QRACE_UNSUPPORTED`.
inline Instructions quantum_circuit_get_instructions(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    ::QraceInstructions* instructions_native = nullptr;
    check(::qrace_quantum_circuit_get_instructions(circuit_native, &instructions_native));
    return Instructions(instructions_native);
}

/// Writes to `*name` the name of the parameter at `index`, from 0. The parameters are in the
/// order the program declares them.
///
/// The name is zero-terminated text the circuit owns: do not free it. It is valid until the
/// circuit is freed.
inline std::optional<std::string> quantum_circuit_get_parameter(const QuantumCircuit& circuit, std::size_t index) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto index_native = to_native(index, arena);
    Native<std::optional<std::string>> name_native{};
    check(::qrace_quantum_circuit_get_parameter(circuit_native, index_native, &name_native));
    return from_native<std::optional<std::string>>(name_native);
}

/// Writes to `*count` how many parameters the circuit has: the inputs of its program that are
/// yet to be given a value, as `input float theta;`.
inline std::size_t quantum_circuit_get_parameter_count(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    Native<std::size_t> count_native{};
    check(::qrace_quantum_circuit_get_parameter_count(circuit_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
/// of their qubits: those of a program that names hardware qubits come first, `$0` and up.
inline Register quantum_circuit_get_qreg(const QuantumCircuit& circuit, std::size_t index) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto index_native = to_native(index, arena);
    Native<Register> qreg_native{};
    check(::qrace_quantum_circuit_get_qreg(circuit_native, index_native, &qreg_native));
    return from_native<Register>(qreg_native);
}

/// Writes to `*count` how many quantum registers the circuit has.
inline std::size_t quantum_circuit_get_qreg_count(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    Native<std::size_t> count_native{};
    check(::qrace_quantum_circuit_get_qreg_count(circuit_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
/// measures, resets, sets a bit or has an `if` or a `switch` on a bit is `QRACE_INVALID_INPUT`.
///
/// On success `*inverse` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
inline QuantumCircuit quantum_circuit_inverse(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    ::QraceQuantumCircuit* inverse_native = nullptr;
    check(::qrace_quantum_circuit_inverse(circuit_native, &inverse_native));
    return QuantumCircuit(inverse_native);
}

/// Measures a qubit into a bit.
inline void quantum_circuit_measure(const QuantumCircuit& circuit, std::size_t qubit, std::size_t clbit) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto qubit_native = to_native(qubit, arena);
    const auto clbit_native = to_native(clbit, arena);
    check(::qrace_quantum_circuit_measure(circuit_native, qubit_native, clbit_native));
}

/// Measures every qubit into a new register of bits, `meas`, after a barrier.
inline void quantum_circuit_measure_all(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    check(::qrace_quantum_circuit_measure_all(circuit_native));
}

/// Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
/// `c`, with the gates of `stdgates.inc`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null. More than 65536 qubits, or as many bits, is `QRACE_INVALID_INPUT`.
inline QuantumCircuit quantum_circuit_new(std::size_t num_qubits, std::size_t num_clbits) {
    Arena arena;
    const auto num_qubits_native = to_native(num_qubits, arena);
    const auto num_clbits_native = to_native(num_clbits, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_quantum_circuit_new(num_qubits_native, num_clbits_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Writes to `*num_clbits` how many bits the circuit has.
inline std::size_t quantum_circuit_num_clbits(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    Native<std::size_t> num_clbits_native{};
    check(::qrace_quantum_circuit_num_clbits(circuit_native, &num_clbits_native));
    return from_native<std::size_t>(num_clbits_native);
}

/// Writes to `*num_qubits` how many qubits the circuit has.
inline std::size_t quantum_circuit_num_qubits(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    Native<std::size_t> num_qubits_native{};
    check(::qrace_quantum_circuit_num_qubits(circuit_native, &num_qubits_native));
    return from_native<std::size_t>(num_qubits_native);
}

/// Makes the circuit that does another `exponent` times, or its inverse if that is below 0. One of
/// more than 1,000,000 instructions is `QRACE_UNSUPPORTED`.
///
/// On success `*power` is a handle to free with `qrace_quantum_circuit_free`; on failure it
/// is null.
inline QuantumCircuit quantum_circuit_power(const QuantumCircuit& circuit, std::int32_t exponent) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto exponent_native = to_native(exponent, arena);
    ::QraceQuantumCircuit* power_native = nullptr;
    check(::qrace_quantum_circuit_power(circuit_native, exponent_native, &power_native));
    return QuantumCircuit(power_native);
}

/// Puts a qubit back to 0.
inline void quantum_circuit_reset(const QuantumCircuit& circuit, std::size_t qubit) {
    Arena arena;
    auto* circuit_native = circuit.get();
    const auto qubit_native = to_native(qubit, arena);
    check(::qrace_quantum_circuit_reset(circuit_native, qubit_native));
}

/// Writes to `*size` how many operations the circuit has: its gates, measurements, resets and
/// delays. The circuit is evaluated for it.
inline std::size_t quantum_circuit_size(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    Native<std::size_t> size_native{};
    check(::qrace_quantum_circuit_size(circuit_native, &size_native));
    return from_native<std::size_t>(size_native);
}

/// Writes the circuit as the text of an OpenQASM 3 program.
///
/// On success `*qasm` is text to free with `qrace_free_string`; on failure it is null.
inline std::optional<std::string> quantum_circuit_to_qasm(const QuantumCircuit& circuit) {
    auto* circuit_native = circuit.get();
    char* qasm_native = nullptr;
    check(::qrace_quantum_circuit_to_qasm(circuit_native, &qasm_native));
    return take_text(qasm_native);
}

/// Makes an ansatz of `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
/// again. It has real amplitudes only.
///
/// Its parameters are `theta_0`, `theta_1` and on, in the order of the gates: `reps + 1` for
/// each qubit. An ansatz of more than 100,000 gates is `QRACE_UNSUPPORTED`.
///
/// On success `*circuit` is a handle to free with `qrace_quantum_circuit_free`; on failure it is
/// null.
inline QuantumCircuit real_amplitudes(std::size_t num_qubits, Entanglement entanglement, std::size_t reps) {
    Arena arena;
    const auto num_qubits_native = to_native(num_qubits, arena);
    const auto entanglement_native = to_native(entanglement, arena);
    const auto reps_native = to_native(reps, arena);
    ::QraceQuantumCircuit* circuit_native = nullptr;
    check(::qrace_real_amplitudes(num_qubits_native, entanglement_native, reps_native, &circuit_native));
    return QuantumCircuit(circuit_native);
}

/// Writes to `*count` how many requests there are.
inline std::size_t requests_get_count(const Requests& requests) {
    auto* requests_native = requests.get();
    Native<std::size_t> count_native{};
    check(::qrace_requests_get_count(requests_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*request` the request at `index`, from 0.
inline Request requests_get_request(const Requests& requests, std::size_t index) {
    Arena arena;
    auto* requests_native = requests.get();
    const auto index_native = to_native(index, arena);
    Native<Request> request_native{};
    check(::qrace_requests_get_request(requests_native, index_native, &request_native));
    return from_native<Request>(request_native);
}

/// Makes the options of a job: 1024 shots, of which the bits are sent.
///
/// On success `*options` is a handle to free with `qrace_run_options_free`; on failure it is null.
inline RunOptions run_options_new() {
    ::QraceRunOptions* options_native = nullptr;
    check(::qrace_run_options_new(&options_native));
    return RunOptions(options_native);
}

/// Sets how far the backend works out what it measures: `QRACE_MEAS_CLASSIFIED` unless this is
/// called.
inline void run_options_set_meas_level(const RunOptions& options, MeasLevel meas_level) {
    Arena arena;
    auto* options_native = options.get();
    const auto meas_level_native = to_native(meas_level, arena);
    check(::qrace_run_options_set_meas_level(options_native, meas_level_native));
}

/// Sets whether the backend sends the points of each shot, as it does at
/// `QRACE_MEAS_KERNELED` unless this is called, or only their mean, which is all there is at
/// `QRACE_MEAS_RAW`. Bits always come shot by shot.
inline void run_options_set_meas_return(const RunOptions& options, MeasReturnType meas_return) {
    Arena arena;
    auto* options_native = options.get();
    const auto meas_return_native = to_native(meas_return, arena);
    check(::qrace_run_options_set_meas_return(options_native, meas_return_native));
}

/// Sets the project whose time the job takes, by its id. A token that is for a project says it already,
/// and a runner has no projects.
inline void run_options_set_project_id(const RunOptions& options, const std::optional<std::string>& project_id) {
    Arena arena;
    auto* options_native = options.get();
    const auto project_id_native = to_native(project_id, arena);
    check(::qrace_run_options_set_project_id(options_native, project_id_native));
}

/// Sets how many times each circuit is run.
inline void run_options_set_shots(const RunOptions& options, std::uint64_t shots) {
    Arena arena;
    auto* options_native = options.get();
    const auto shots_native = to_native(shots, arena);
    check(::qrace_run_options_set_shots(options_native, shots_native));
}

/// Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
/// its bits measured.
///
/// `options` is null, or what is asked of the run. On success `*result` is a handle to free
/// with `qrace_simulation_result_free`; on failure it is null. A circuit of more qubits than the
/// options allow is `QRACE_UNSUPPORTED`, and noise whose chances are not from 0 to 1, or whose
/// times are not possible, is `QRACE_INVALID_INPUT`.
inline SimulationResult simulate(const QuantumCircuit& circuit, const SimulationOptions& options) {
    auto* circuit_native = circuit.get();
    auto* options_native = options.get();
    ::QraceSimulationResult* result_native = nullptr;
    check(::qrace_simulate(circuit_native, options_native, &result_native));
    return SimulationResult(result_native);
}

/// Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
/// each run, at most 28 qubits, and no noise.
///
/// On success `*options` is a handle to free with `qrace_simulation_options_free`; on failure it
/// is null.
inline SimulationOptions simulation_options_new() {
    ::QraceSimulationOptions* options_native = nullptr;
    check(::qrace_simulation_options_new(&options_native));
    return SimulationOptions(options_native);
}

/// Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
/// takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
/// is unless set are 4 GiB.
inline void simulation_options_set_max_qubits(const SimulationOptions& options, std::size_t max_qubits) {
    Arena arena;
    auto* options_native = options.get();
    const auto max_qubits_native = to_native(max_qubits, arena);
    check(::qrace_simulation_options_set_max_qubits(options_native, max_qubits_native));
}

/// Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
/// freed after. Gates are exact unless this is set.
inline void simulation_options_set_noise(const SimulationOptions& options, const NoiseModel& noise) {
    auto* options_native = options.get();
    auto* noise_native = noise.get();
    check(::qrace_simulation_options_set_noise(options_native, noise_native));
}

/// Sets what the random numbers start from: the same seed gives the same counts. Options whose
/// seed is not set give each run a seed of its own, which its result names.
inline void simulation_options_set_seed(const SimulationOptions& options, std::uint64_t seed) {
    Arena arena;
    auto* options_native = options.get();
    const auto seed_native = to_native(seed, arena);
    check(::qrace_simulation_options_set_seed(options_native, seed_native));
}

/// Sets how many times the circuit is run. A simulation with no shots is refused.
inline void simulation_options_set_shots(const SimulationOptions& options, std::uint64_t shots) {
    Arena arena;
    auto* options_native = options.get();
    const auto shots_native = to_native(shots, arena);
    check(::qrace_simulation_options_set_shots(options_native, shots_native));
}

/// Gives how many shots measured each value of the bits, as counts of their own.
///
/// On success `*counts` is a handle to free with `qrace_counts_free`, which may outlive the
/// result; on failure it is null.
inline Counts simulation_result_get_counts(const SimulationResult& result) {
    auto* result_native = result.get();
    ::QraceCounts* counts_native = nullptr;
    check(::qrace_simulation_result_get_counts(result_native, &counts_native));
    return Counts(counts_native);
}

/// Writes to `*seed` the seed the run used: given again, it gives the same counts again.
inline std::uint64_t simulation_result_get_seed(const SimulationResult& result) {
    auto* result_native = result.get();
    Native<std::uint64_t> seed_native{};
    check(::qrace_simulation_result_get_seed(result_native, &seed_native));
    return from_native<std::uint64_t>(seed_native);
}

/// Writes to `*shots` how many times the circuit was run.
inline std::uint64_t simulation_result_get_shots(const SimulationResult& result) {
    auto* result_native = result.get();
    Native<std::uint64_t> shots_native{};
    check(::qrace_simulation_result_get_shots(result_native, &shots_native));
    return from_native<std::uint64_t>(shots_native);
}

/// Makes an observable that is the same as another, and apart from it: a gradient or an
/// expectation value may be worked out with one on a thread while the other is used, or freed.
///
/// On success `*copy` is a handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
inline SparsePauliOp sparse_pauli_op_copy(const SparsePauliOp& observable) {
    auto* observable_native = observable.get();
    ::QraceSparsePauliOp* copy_native = nullptr;
    check(::qrace_sparse_pauli_op_copy(observable_native, &copy_native));
    return SparsePauliOp(copy_native);
}

/// Makes the sum of some Pauli strings: `labels[i]` is multiplied by `coefficients[i]`.
///
/// The strings are as long as one another, of 1 to 10,000 letters. On success `*observable` is a
/// handle to free with `qrace_sparse_pauli_op_free`; on failure it is null.
inline SparsePauliOp sparse_pauli_op_from_list(
    const std::vector<std::optional<std::string>>& labels,
    const std::vector<double>& coefficients
) {
    Arena arena;
    const auto* labels_native = copy_array(labels, arena);
    const std::size_t label_count_native = get_length("label_count", {labels.size()});
    const auto* coefficients_native = copy_array(coefficients, arena);
    const std::size_t coefficient_count_native = get_length("coefficient_count", {coefficients.size()});
    ::QraceSparsePauliOp* observable_native = nullptr;
    check(::qrace_sparse_pauli_op_from_list(labels_native, label_count_native, coefficients_native, coefficient_count_native, &observable_native));
    return SparsePauliOp(observable_native);
}

/// Writes to `*term` the Pauli string at `index`, from 0, and its number. They are in the order
/// they were given in.
inline PauliTerm sparse_pauli_op_get_term(const SparsePauliOp& observable, std::size_t index) {
    Arena arena;
    auto* observable_native = observable.get();
    const auto index_native = to_native(index, arena);
    Native<PauliTerm> term_native{};
    check(::qrace_sparse_pauli_op_get_term(observable_native, index_native, &term_native));
    return from_native<PauliTerm>(term_native);
}

/// Writes to `*count` how many Pauli strings the observable is the sum of.
inline std::size_t sparse_pauli_op_get_term_count(const SparsePauliOp& observable) {
    auto* observable_native = observable.get();
    Native<std::size_t> count_native{};
    check(::qrace_sparse_pauli_op_get_term_count(observable_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*num_qubits` how many qubits the observable is on: how many letters each of its
/// strings has.
inline std::size_t sparse_pauli_op_num_qubits(const SparsePauliOp& observable) {
    auto* observable_native = observable.get();
    Native<std::size_t> num_qubits_native{};
    check(::qrace_sparse_pauli_op_num_qubits(observable_native, &num_qubits_native));
    return from_native<std::size_t>(num_qubits_native);
}

/// Gives the state that the gates of a circuit leave of a state, which stays as it is.
///
/// On success `*evolved` is a handle to free with `qrace_statevector_free`; on failure it is null. The
/// circuit is on as many qubits as the state, and one that measures or resets a qubit is
/// `QRACE_INVALID_INPUT`.
inline Statevector statevector_evolve(const Statevector& statevector, const QuantumCircuit& circuit) {
    auto* statevector_native = statevector.get();
    auto* circuit_native = circuit.get();
    ::QraceStatevector* evolved_native = nullptr;
    check(::qrace_statevector_evolve(statevector_native, circuit_native, &evolved_native));
    return Statevector(evolved_native);
}

/// Writes to `*value` what a state is expected to measure of an observable: its mean over many
/// shots. An observable that is not on as many qubits as the state is `QRACE_INVALID_INPUT`.
inline double statevector_expectation_value(const Statevector& statevector, const SparsePauliOp& observable) {
    auto* statevector_native = statevector.get();
    auto* observable_native = observable.get();
    Native<double> value_native{};
    check(::qrace_statevector_expectation_value(statevector_native, observable_native, &value_native));
    return from_native<double>(value_native);
}

/// Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of
/// a 1, and `r` and `l` for those with an `s` after the `h`.
///
/// On success `*statevector` is a handle to free with `qrace_statevector_free`; on failure it is
/// null.
inline Statevector statevector_from_label(const std::optional<std::string>& label) {
    Arena arena;
    const auto label_native = to_native(label, arena);
    ::QraceStatevector* statevector_native = nullptr;
    check(::qrace_statevector_from_label(label_native, &statevector_native));
    return Statevector(statevector_native);
}

/// Writes to `*amplitude` one amplitude of the state: the one at `index` of the array
/// `qrace_statevector_get_amplitudes` gives.
///
/// An index past the last amplitude is `QRACE_INVALID_INPUT`.
inline Complex statevector_get_amplitude(const Statevector& statevector, std::size_t index) {
    Arena arena;
    auto* statevector_native = statevector.get();
    const auto index_native = to_native(index, arena);
    Native<Complex> amplitude_native{};
    check(::qrace_statevector_get_amplitude(statevector_native, index_native, &amplitude_native));
    return from_native<Complex>(amplitude_native);
}

/// Writes to `*amplitudes` the amplitudes of the state, and to `*amplitude_count` how many
/// there are: 2 to the power of the qubits.
///
/// The amplitude at an index is that of the value of the qubits whose number the index is,
/// where bit `q` of the number is qubit `q`. The array is the state's, and valid until the
/// state is freed. On a failure neither is written.
inline std::vector<Complex> statevector_get_amplitudes(const Statevector& statevector) {
    auto* statevector_native = statevector.get();
    const Native<Complex>* amplitudes_native = nullptr;
    std::size_t amplitude_count_native = 0;
    check(::qrace_statevector_get_amplitudes(statevector_native, &amplitudes_native, &amplitude_count_native));
    return read_array<Complex>(amplitudes_native, amplitude_count_native);
}

/// Gives how many bytes the amplitudes of the state take, or 0 if it is null.
///
/// It is for a language whose garbage collector has to be told what a handle holds.
inline std::size_t statevector_get_memory_size(const Statevector& statevector) {
    auto* statevector_native = statevector.get();
    const auto returned = ::qrace_statevector_get_memory_size(statevector_native);
    return from_native<std::size_t>(returned);
}

/// Writes to `*probabilities` how likely each value of the qubits is to be measured, and to
/// `*probabilities_count` how many there are: 2 to the power of the qubits.
///
/// The probability at an index is that of the value whose number the index is, as with
/// `qrace_statevector_get_amplitudes`. The array is the state's, and valid until the state is
/// freed. The first call works it out, and takes half as much memory again as the state does.
/// On a failure neither is written.
inline std::vector<double> statevector_get_probabilities(const Statevector& statevector) {
    auto* statevector_native = statevector.get();
    const Native<double>* probabilities_native = nullptr;
    std::size_t probabilities_count_native = 0;
    check(::qrace_statevector_get_probabilities(statevector_native, &probabilities_native, &probabilities_count_native));
    return read_array<double>(probabilities_native, probabilities_count_native);
}

/// Measures some qubits of a state, which stays as it is, or every one if `qubit_count` is 0.
///
/// `seed` is null, or what the random numbers start from. On success `*measured` is a handle to free
/// with `qrace_measured_state_free`, which says what the qubits were and gives the state after that; on
/// failure it is null.
inline MeasuredState statevector_measure(
    const Statevector& statevector,
    const std::vector<std::size_t>& qubits,
    const std::optional<std::uint64_t>& seed
) {
    Arena arena;
    auto* statevector_native = statevector.get();
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    const auto* seed_native = copy_optional(seed, arena);
    ::QraceMeasuredState* measured_native = nullptr;
    check(::qrace_statevector_measure(statevector_native, qubits_native, qubit_count_native, seed_native, &measured_native));
    return MeasuredState(measured_native);
}

/// Writes to `*num_qubits` how many qubits the state is of.
inline std::size_t statevector_num_qubits(const Statevector& statevector) {
    auto* statevector_native = statevector.get();
    Native<std::size_t> num_qubits_native{};
    check(::qrace_statevector_num_qubits(statevector_native, &num_qubits_native));
    return from_native<std::size_t>(num_qubits_native);
}

/// Measures every qubit of `shots` copies of a state, and counts what they were.
///
/// `seed` is null, or what the random numbers start from: the same one gives the same counts. On
/// success `*counts` is a handle to free with `qrace_counts_free`; on failure it is null.
inline Counts statevector_sample_counts(
    const Statevector& statevector,
    std::uint64_t shots,
    const std::optional<std::uint64_t>& seed
) {
    Arena arena;
    auto* statevector_native = statevector.get();
    const auto shots_native = to_native(shots, arena);
    const auto* seed_native = copy_optional(seed, arena);
    ::QraceCounts* counts_native = nullptr;
    check(::qrace_statevector_sample_counts(statevector_native, shots_native, seed_native, &counts_native));
    return Counts(counts_native);
}

/// Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
/// its own size, for a light page.
///
/// On success `*options` is a handle to free with `qrace_svg_options_free`; on failure it is
/// null.
inline SvgOptions svg_options_new() {
    ::QraceSvgOptions* options_native = nullptr;
    check(::qrace_svg_options_new(&options_native));
    return SvgOptions(options_native);
}

/// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
/// marked with `»` and `«`. A `fold` of -1 is for one row as long as the circuit.
inline void svg_options_set_fold(const SvgOptions& options, std::int32_t fold) {
    Arena arena;
    auto* options_native = options.get();
    const auto fold_native = to_native(fold, arena);
    check(::qrace_svg_options_set_fold(options_native, fold_native));
}

/// Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
/// that is not above 0, or is above 1000, is refused.
inline void svg_options_set_scale(const SvgOptions& options, double scale) {
    Arena arena;
    auto* options_native = options.get();
    const auto scale_native = to_native(scale, arena);
    check(::qrace_svg_options_set_scale(options_native, scale_native));
}

/// Sets whether the drawing is for a light page or a dark one.
inline void svg_options_set_theme(const SvgOptions& options, Theme theme) {
    Arena arena;
    auto* options_native = options.get();
    const auto theme_native = to_native(theme, arena);
    check(::qrace_svg_options_set_theme(options_native, theme_native));
}

/// Sets the most units a row is wide, before the drawing is scaled: a longer one goes on in a row
/// below, as it does after the columns of the fold. A row has one column at least. A width that is
/// not above 0, or is no finite number, is refused.
inline void svg_options_set_width(const SvgOptions& options, double width) {
    Arena arena;
    auto* options_native = options.get();
    const auto width_native = to_native(width, arena);
    check(::qrace_svg_options_set_width(options_native, width_native));
}

/// Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
/// on a thread while the other is used, or freed.
///
/// On success `*copy` is a handle to free with `qrace_target_free`; on failure it is null.
inline Target target_copy(const Target& target) {
    auto* target_native = target.get();
    ::QraceTarget* copy_native = nullptr;
    check(::qrace_target_copy(target_native, &copy_native));
    return Target(copy_native);
}

/// Makes the device a device configuration of qrace-control describes, from the text of its JSON or
/// YAML file. Qubits and couplings that are not calibrated are left out.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it
/// is null.
inline Target target_from_device_config(const std::optional<std::string>& text) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    ::QraceTarget* target_native = nullptr;
    check(::qrace_target_from_device_config(text_native, &target_native));
    return Target(target_native);
}

/// Writes to `*coupling` the coupling at an index.
inline Coupling target_get_coupling(const Target& target, std::size_t index) {
    Arena arena;
    auto* target_native = target.get();
    const auto index_native = to_native(index, arena);
    Native<Coupling> coupling_native{};
    check(::qrace_target_get_coupling(target_native, index_native, &coupling_native));
    return from_native<Coupling>(coupling_native);
}

/// Writes to `*count` how many couplings the device has.
inline std::size_t target_get_coupling_count(const Target& target) {
    auto* target_native = target.get();
    Native<std::size_t> count_native{};
    check(::qrace_target_get_coupling_count(target_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*qubits` the numbers of the device's qubits, and to `*qubit_count` how many there
/// are. The array is the target's, and valid until the target is freed. On a failure neither is
/// written.
inline std::vector<std::size_t> target_get_qubits(const Target& target) {
    auto* target_native = target.get();
    const Native<std::size_t>* qubits_native = nullptr;
    std::size_t qubit_count_native = 0;
    check(::qrace_target_get_qubits(target_native, &qubits_native, &qubit_count_native));
    return read_array<std::size_t>(qubits_native, qubit_count_native);
}

/// Makes a device of `num_qubits` qubits, counted from 0, with these couplings and gates. A gate
/// has its name in `stdgates.inc`, or is `U`. More than 2048 qubits are `QRACE_UNSUPPORTED`.
///
/// On success `*target` is a handle to free with `qrace_target_free`; on failure it is null.
inline Target target_new(
    std::size_t num_qubits,
    const std::vector<Coupling>& couplings,
    const std::vector<std::optional<std::string>>& basis_gates
) {
    Arena arena;
    const auto num_qubits_native = to_native(num_qubits, arena);
    const auto* couplings_native = copy_array(couplings, arena);
    const std::size_t coupling_count_native = get_length("coupling_count", {couplings.size()});
    const auto* basis_gates_native = copy_array(basis_gates, arena);
    const std::size_t basis_gate_count_native = get_length("basis_gate_count", {basis_gates.size()});
    ::QraceTarget* target_native = nullptr;
    check(::qrace_target_new(num_qubits_native, couplings_native, coupling_count_native, basis_gates_native, basis_gate_count_native, &target_native));
    return Target(target_native);
}

/// Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
/// with the gates of the device only, on qubits it couples.
///
/// `options` is null, or how it is fitted. On success `*fitted` is a handle to free with
/// `qrace_fitted_circuit_free`; on failure it is null. A circuit the device has no room for is
/// `QRACE_INVALID_INPUT`.
inline FittedCircuit transpile(const QuantumCircuit& circuit, const Target& target, const TranspileOptions& options) {
    auto* circuit_native = circuit.get();
    auto* target_native = target.get();
    auto* options_native = options.get();
    ::QraceFittedCircuit* fitted_native = nullptr;
    check(::qrace_transpile(circuit_native, target_native, options_native, &fitted_native));
    return FittedCircuit(fitted_native);
}

/// Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
/// layout that is chosen, and a reset of the qubits it uses at its start.
///
/// On success `*options` is a handle to free with `qrace_transpile_options_free`; on failure it
/// is null.
inline TranspileOptions transpile_options_new() {
    ::QraceTranspileOptions* options_native = nullptr;
    check(::qrace_transpile_options_new(&options_native));
    return TranspileOptions(options_native);
}

/// Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
inline void transpile_options_set_initial_layout(
    const TranspileOptions& options,
    const std::vector<std::size_t>& qubits
) {
    Arena arena;
    auto* options_native = options.get();
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    check(::qrace_transpile_options_set_initial_layout(options_native, qubits_native, qubit_count_native));
}

/// Sets how much is done to make the circuit short, from 0 to 3. `qrace_transpile` refuses another
/// level.
inline void transpile_options_set_optimization_level(const TranspileOptions& options, std::uint8_t level) {
    Arena arena;
    auto* options_native = options.get();
    const auto level_native = to_native(level, arena);
    check(::qrace_transpile_options_set_optimization_level(options_native, level_native));
}

/// Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
/// them as its last one left them.
inline void transpile_options_set_should_reset_qubits(const TranspileOptions& options, bool should_reset_qubits) {
    Arena arena;
    auto* options_native = options.get();
    const auto should_reset_qubits_native = to_native(should_reset_qubits, arena);
    check(::qrace_transpile_options_set_should_reset_qubits(options_native, should_reset_qubits_native));
}

}  // namespace qrace::generated
