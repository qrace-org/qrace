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
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>
#include <optional>
#include <string>
#include <vector>

#include <qrace_control.h>
#include <qrace_control/error.hpp>

#include "enums.hpp"
#include "handles.hpp"
#include "runtime.hpp"
#include "structs.hpp"

namespace qrace_control::generated {

/// The version of the library this was generated from.
inline constexpr const char* version = "2027.1.5";

/// The most modules an SPI rack holds: they are at the addresses 1 to 15.
inline constexpr std::size_t spi_max_modules = 15;

inline void check(::QraceControlStatus status) {
    if (status == 0) {
        return;
    }
    const std::string message = from_native<std::optional<std::string>>(::qrace_control_last_error_message()).value_or("");
    throw ::qrace::control::detail::LibraryError(
        static_cast<std::int32_t>(status),
        message,
        ::qrace_control_last_error_line(),
        ::qrace_control_last_error_column(),
        from_native<std::optional<std::string>>(::qrace_control_last_error_detail())
    );
}

inline std::optional<std::string> take_text(char* text) {
    const std::unique_ptr<char, void (*)(char*)> owner(text, ::qrace_control_free_string);
    return from_native<std::optional<std::string>>(text);
}

/// Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
/// strings. Its pointers are valid until the acquisitions are freed.
inline Acquisition acquisitions_get(const Acquisitions& acquisitions, std::size_t index) {
    Arena arena;
    auto* acquisitions_native = acquisitions.get();
    const auto index_native = to_native(index, arena);
    Native<Acquisition> acquisition_native{};
    check(::qrace_control_acquisitions_get(acquisitions_native, index_native, &acquisition_native));
    return from_native<Acquisition>(acquisition_native);
}

/// Writes to `*count` how many acquisitions there are.
inline std::size_t acquisitions_get_count(const Acquisitions& acquisitions) {
    auto* acquisitions_native = acquisitions.get();
    Native<std::size_t> count_native{};
    check(::qrace_control_acquisitions_get_count(acquisitions_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
/// freed.
inline ChannelMap channels_get(const Channels& channels) {
    auto* channels_native = channels.get();
    Native<ChannelMap> map_native{};
    check(::qrace_control_channels_get(channels_native, &map_native));
    return from_native<ChannelMap>(map_native);
}

/// Reads one cluster's instructions from JSON, as `qrace_control_cluster_instructions_to_json` writes them.
/// An attribute they do not have, or one of the wrong type, is `QRACE_CONTROL_INVALID_INPUT`. Free them with
/// `qrace_control_cluster_instructions_free`.
inline ClusterInstructions cluster_instructions_read(const std::optional<std::string>& text, Format format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceControlClusterInstructions* instructions_native = nullptr;
    check(::qrace_control_cluster_instructions_read(text_native, format_native, &instructions_native));
    return ClusterInstructions(instructions_native);
}

/// Writes one cluster's instructions to `*json`. Free it with `qrace_control_free_string`.
inline std::optional<std::string> cluster_instructions_to_json(const ClusterInstructions& instructions) {
    auto* instructions_native = instructions.get();
    char* json_native = nullptr;
    check(::qrace_control_cluster_instructions_to_json(instructions_native, &json_native));
    return take_text(json_native);
}

/// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
///
/// `options` is null, or as for `qrace_control_convert_to_schedule`. On success `*compiled` is a handle to
/// free with `qrace_control_compiled_instructions_free`; on failure it is null.
inline CompiledInstructions compile(
    const std::optional<std::string>& qasm,
    const DeviceConfig& device,
    const HardwareConfig& hardware,
    std::uint32_t repetitions,
    const ConversionOptions& options
) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    auto* device_native = device.get();
    auto* hardware_native = hardware.get();
    const auto repetitions_native = to_native(repetitions, arena);
    auto* options_native = options.get();
    ::QraceControlCompiledInstructions* compiled_native = nullptr;
    check(::qrace_control_compile(qasm_native, device_native, hardware_native, repetitions_native, options_native, &compiled_native));
    return CompiledInstructions(compiled_native);
}

/// Compiles a schedule of gates and pulse-level operations to a timed schedule, which
/// `qrace_control_qblox_compile` takes.
///
/// On success `*timed` is a handle to free with `qrace_control_timed_schedule_free`; on failure it is null.
inline TimedSchedule compile_to_device(const Schedule& schedule, const DeviceConfig& device) {
    auto* schedule_native = schedule.get();
    auto* device_native = device.get();
    ::QraceControlTimedSchedule* timed_native = nullptr;
    check(::qrace_control_compile_to_device(schedule_native, device_native, &timed_native));
    return TimedSchedule(timed_native);
}

/// Writes to `*instructions` a handle of the instructions of the cluster `name`, which
/// `qrace_control_qblox_prepare` takes. Free it with `qrace_control_cluster_instructions_free`. Fails with
/// `QRACE_CONTROL_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
inline ClusterInstructions compiled_instructions_get_cluster(
    const CompiledInstructions& compiled,
    const std::optional<std::string>& name
) {
    Arena arena;
    auto* compiled_native = compiled.get();
    const auto name_native = to_native(name, arena);
    ::QraceControlClusterInstructions* instructions_native = nullptr;
    check(::qrace_control_compiled_instructions_get_cluster(compiled_native, name_native, &instructions_native));
    return ClusterInstructions(instructions_native);
}

/// What `compiled_instructions_get_generic` returns.
struct CompiledInstructionsGetGenericResult {
    std::optional<std::string> name{};
    double value{};
};

/// Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
/// `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
/// to. The string is valid until the instructions are freed.
inline CompiledInstructionsGetGenericResult compiled_instructions_get_generic(
    const CompiledInstructions& compiled,
    std::size_t index
) {
    Arena arena;
    auto* compiled_native = compiled.get();
    const auto index_native = to_native(index, arena);
    Native<std::optional<std::string>> name_native{};
    Native<double> value_native{};
    check(::qrace_control_compiled_instructions_get_generic(compiled_native, index_native, &name_native, &value_native));
    return {from_native<std::optional<std::string>>(name_native), from_native<double>(value_native)};
}

/// Writes to `*count` how many settings there are of the local oscillators outside the clusters.
inline std::size_t compiled_instructions_get_generic_count(const CompiledInstructions& compiled) {
    auto* compiled_native = compiled.get();
    Native<std::size_t> count_native{};
    check(::qrace_control_compiled_instructions_get_generic_count(compiled_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*name` the name of the cluster at `index`, from 0, which
/// `qrace_control_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
/// freed.
inline std::optional<std::string> compiled_instructions_get_name(
    const CompiledInstructions& compiled,
    std::size_t index
) {
    Arena arena;
    auto* compiled_native = compiled.get();
    const auto index_native = to_native(index, arena);
    Native<std::optional<std::string>> name_native{};
    check(::qrace_control_compiled_instructions_get_name(compiled_native, index_native, &name_native));
    return from_native<std::optional<std::string>>(name_native);
}

/// Writes to `*count` how many clusters were compiled for.
inline std::size_t compiled_instructions_get_name_count(const CompiledInstructions& compiled) {
    auto* compiled_native = compiled.get();
    Native<std::size_t> count_native{};
    check(::qrace_control_compiled_instructions_get_name_count(compiled_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes compiled instructions to `*json`: an object from cluster name to that cluster's
/// instructions, and beside them, under `generic`, what to set the local oscillators outside the
/// clusters to, if any. Free it with `qrace_control_free_string`.
inline std::optional<std::string> compiled_instructions_to_json(const CompiledInstructions& compiled) {
    auto* compiled_native = compiled.get();
    char* json_native = nullptr;
    check(::qrace_control_compiled_instructions_to_json(compiled_native, &json_native));
    return take_text(json_native);
}

/// Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
///
/// `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
/// them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
/// and `options` is null or those it was compiled with. On success `*outputs` is a handle to
/// free with `qrace_control_outputs_free`; on failure it is null.
inline Outputs compute_outputs(
    const std::optional<std::string>& qasm,
    const ConversionOptions& options,
    const std::vector<AcquisitionResult>& results,
    std::uint32_t repetitions
) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    auto* options_native = options.get();
    const auto* results_native = copy_array(results, arena);
    const std::size_t count_native = get_length("count", {results.size()});
    const auto repetitions_native = to_native(repetitions, arena);
    ::QraceControlOutputs* outputs_native = nullptr;
    check(::qrace_control_compute_outputs(qasm_native, options_native, results_native, count_native, repetitions_native, &outputs_native));
    return Outputs(outputs_native);
}

/// Gives an `input` of the program that is a `bool`, or an array of them.
///
/// With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
/// array of those dimensions, each at least 1, whose values are given one after the other, the
/// last dimension varying fastest, and `count` of them is the product of the dimensions. A name
/// that was given before is `QRACE_CONTROL_INVALID_INPUT`.
inline void conversion_options_add_bools(
    const ConversionOptions& options,
    const std::optional<std::string>& name,
    const std::vector<bool>& values,
    const std::vector<std::size_t>& dimensions
) {
    Arena arena;
    auto* options_native = options.get();
    const auto name_native = to_native(name, arena);
    const auto* values_native = copy_array(values, arena);
    const std::size_t count_native = get_length("count", {values.size()});
    const auto* dimensions_native = copy_array(dimensions, arena);
    const std::size_t dimension_count_native = get_length("dimension_count", {dimensions.size()});
    check(::qrace_control_conversion_options_add_bools(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native));
}

/// Gives an `input` of the program that is a number, a duration in seconds among them, or an
/// array of them, as `qrace_control_conversion_options_add_bools` does a `bool`. A value that is not finite
/// is `QRACE_CONTROL_INVALID_INPUT`.
inline void conversion_options_add_floats(
    const ConversionOptions& options,
    const std::optional<std::string>& name,
    const std::vector<double>& values,
    const std::vector<std::size_t>& dimensions
) {
    Arena arena;
    auto* options_native = options.get();
    const auto name_native = to_native(name, arena);
    const auto* values_native = copy_array(values, arena);
    const std::size_t count_native = get_length("count", {values.size()});
    const auto* dimensions_native = copy_array(dimensions, arena);
    const std::size_t dimension_count_native = get_length("dimension_count", {dimensions.size()});
    check(::qrace_control_conversion_options_add_floats(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native));
}

/// Gives the text of a file the program includes, by the name it is included as. A name that was
/// given before is `QRACE_CONTROL_INVALID_INPUT`.
inline void conversion_options_add_include(
    const ConversionOptions& options,
    const std::optional<std::string>& name,
    const std::optional<std::string>& text
) {
    Arena arena;
    auto* options_native = options.get();
    const auto name_native = to_native(name, arena);
    const auto text_native = to_native(text, arena);
    check(::qrace_control_conversion_options_add_include(options_native, name_native, text_native));
}

/// Gives an `input` of the program that is a whole number, or an array of them, as
/// `qrace_control_conversion_options_add_bools` does a `bool`.
inline void conversion_options_add_integers(
    const ConversionOptions& options,
    const std::optional<std::string>& name,
    const std::vector<std::int64_t>& values,
    const std::vector<std::size_t>& dimensions
) {
    Arena arena;
    auto* options_native = options.get();
    const auto name_native = to_native(name, arena);
    const auto* values_native = copy_array(values, arena);
    const std::size_t count_native = get_length("count", {values.size()});
    const auto* dimensions_native = copy_array(dimensions, arena);
    const std::size_t dimension_count_native = get_length("dimension_count", {dimensions.size()});
    check(::qrace_control_conversion_options_add_integers(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native));
}

/// Makes conversion options with nothing in them, to be given what a program takes with the
/// functions below. On success `*options` is a handle to free with `qrace_control_conversion_options_free`;
/// on failure it is null.
inline ConversionOptions conversion_options_new() {
    ::QraceControlConversionOptions* options_native = nullptr;
    check(::qrace_control_conversion_options_new(&options_native));
    return ConversionOptions(options_native);
}

/// Gives the device the program is for, which says how long its gates take: a `durationof` or a
/// `stretch` of them needs it, to be converted or to have its outputs worked out. `qrace_control_compile`
/// uses the device it compiles for, whatever is given here. The options keep a copy.
inline void conversion_options_set_device(const ConversionOptions& options, const DeviceConfig& device) {
    auto* options_native = options.get();
    auto* device_native = device.get();
    check(::qrace_control_conversion_options_set_device(options_native, device_native));
}

/// Says how a `for` over a range is converted whose passes differ only in what a loop of the
/// instrument can step: `strategy` is a `QraceControlLoopStrategy`. It is such a loop unless the
/// strategy is `QRACE_CONTROL_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
inline void conversion_options_set_loop_strategy(const ConversionOptions& options, std::uint32_t strategy) {
    Arena arena;
    auto* options_native = options.get();
    const auto strategy_native = to_native(strategy, arena);
    check(::qrace_control_conversion_options_set_loop_strategy(options_native, strategy_native));
}

/// Sets the most operations the schedule may have; a program that needs more is
/// `QRACE_CONTROL_STATUS_UNSUPPORTED`.
inline void conversion_options_set_max_operations(const ConversionOptions& options, std::uint64_t max_operations) {
    Arena arena;
    auto* options_native = options.get();
    const auto max_operations_native = to_native(max_operations, arena);
    check(::qrace_control_conversion_options_set_max_operations(options_native, max_operations_native));
}

/// Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
/// options.
inline void conversion_options_set_time_step(const ConversionOptions& options, double time_step) {
    Arena arena;
    auto* options_native = options.get();
    const auto time_step_native = to_native(time_step, arena);
    check(::qrace_control_conversion_options_set_time_step(options_native, time_step_native));
}

/// Converts an OpenQASM 3 program to a schedule of gates that is run once, which
/// `qrace_control_compile_to_device` takes.
///
/// `options` is null, or the values of the program's inputs and the files it includes. On success
/// `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
inline Schedule convert_to_schedule(const std::optional<std::string>& qasm, const ConversionOptions& options) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    auto* options_native = options.get();
    ::QraceControlSchedule* schedule_native = nullptr;
    check(::qrace_control_convert_to_schedule(qasm_native, options_native, &schedule_native));
    return Schedule(schedule_native);
}

/// Reads a device configuration from JSON or YAML text, as `qrace_control_hardware_config_read` reads a
/// hardware configuration. Free it with `qrace_control_device_config_free`.
inline DeviceConfig device_config_read(const std::optional<std::string>& text, Format format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceControlDeviceConfig* config_native = nullptr;
    check(::qrace_control_device_config_read(text_native, format_native, &config_native));
    return DeviceConfig(config_native);
}

/// Writes a device configuration to `*json`. Free it with `qrace_control_free_string`.
inline std::optional<std::string> device_config_to_json(const DeviceConfig& config) {
    auto* config_native = config.get();
    char* json_native = nullptr;
    check(::qrace_control_device_config_to_json(config_native, &json_native));
    return take_text(json_native);
}

/// Writes the version of the library that is loaded to `*version`, as `2027.1.5`. It may be
/// another than the one a program was compiled with. Free it with `qrace_control_free_string`.
inline std::optional<std::string> get_version() {
    char* version_native = nullptr;
    check(::qrace_control_get_version(&version_native));
    return take_text(version_native);
}

/// Reads a hardware configuration from JSON or YAML text.
///
/// On success `*config` is a handle to free with `qrace_control_hardware_config_free`; on failure it is
/// null. A configuration with an attribute it should not have, one of the wrong type or one out of
/// its range is `QRACE_CONTROL_INVALID_INPUT`.
inline HardwareConfig hardware_config_read(const std::optional<std::string>& text, Format format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceControlHardwareConfig* config_native = nullptr;
    check(::qrace_control_hardware_config_read(text_native, format_native, &config_native));
    return HardwareConfig(config_native);
}

/// Writes a hardware configuration to `*json`. Free it with `qrace_control_free_string`.
inline std::optional<std::string> hardware_config_to_json(const HardwareConfig& config) {
    auto* config_native = config.get();
    char* json_native = nullptr;
    check(::qrace_control_hardware_config_to_json(config_native, &json_native));
    return take_text(json_native);
}

/// Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
/// the numbers are freed, and null if there are none.
inline std::vector<std::uint64_t> numbers_get(const Numbers& numbers) {
    auto* numbers_native = numbers.get();
    const Native<std::uint64_t>* values_native = nullptr;
    std::size_t length_native = 0;
    check(::qrace_control_numbers_get(numbers_native, &values_native, &length_native));
    return read_array<std::uint64_t>(values_native, length_native);
}

/// Makes an operation that does `body` only if the measurements with the `labels`, one at least,
/// came to 1 as `operator`, a `QraceControlTriggerOperator`, says: with one label, if its last
/// measurement came to 1. The body is copied.
inline Operation operation_conditional(
    const Operation& body,
    const std::vector<std::optional<std::string>>& labels,
    std::uint32_t operator_
) {
    Arena arena;
    auto* body_native = body.get();
    const auto* labels_native = copy_array(labels, arena);
    const std::size_t label_count_native = get_length("label_count", {labels.size()});
    const auto operator_native = to_native(operator_, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_conditional(body_native, labels_native, label_count_native, operator_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
/// `acq_label` and `average_segment_repetitions` are as for `qrace_control_operation_measure`.
inline Operation operation_conditional_reset(
    const std::optional<std::string>& qubit,
    const std::optional<std::string>& acq_label,
    const std::optional<bool>& average_segment_repetitions
) {
    Arena arena;
    const auto qubit_native = to_native(qubit, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto* average_segment_repetitions_native = copy_optional(average_segment_repetitions, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_conditional_reset(qubit_native, acq_label_native, average_segment_repetitions_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
/// duration if it is null. The clock is not optional.
inline Operation operation_drag_pulse(
    double amplitude,
    double beta,
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    const std::optional<double>& sigma,
    double phase
) {
    Arena arena;
    const auto amplitude_native = to_native(amplitude, arena);
    const auto beta_native = to_native(beta, arena);
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto* sigma_native = copy_optional(sigma, arena);
    const auto phase_native = to_native(phase, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_drag_pulse(amplitude_native, beta_native, duration_native, port_native, clock_native, sigma_native, phase_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a gate that is no more than its qubits: `qubits` are one for
/// a gate on one qubit, the control and the target for `QRACE_CONTROL_GATE_CZ` and `QRACE_CONTROL_GATE_CNOT`, and
/// one or more for `QRACE_CONTROL_GATE_H` and `QRACE_CONTROL_GATE_RESET`. `overrides` replace values of the device
/// configuration for this gate.
///
/// On success `*operation` is a handle to free with `qrace_control_operation_free`; on failure it is null.
/// Each function that makes an operation does so, and fails with `QRACE_CONTROL_INVALID_INPUT` for a value
/// the operation cannot have.
inline Operation operation_gate(
    Gate gate,
    const std::vector<std::optional<std::string>>& qubits,
    const std::vector<DeviceOverride>& overrides
) {
    Arena arena;
    const auto gate_native = to_native(gate, arena);
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    const auto* overrides_native = copy_array(overrides, arena);
    const std::size_t override_count_native = get_length("override_count", {overrides.size()});
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_gate(gate_native, qubits_native, qubit_count_native, overrides_native, override_count_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
inline Operation operation_gauss_pulse(
    double amplitude,
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    const std::optional<double>& sigma,
    double phase
) {
    Arena arena;
    const auto amplitude_native = to_native(amplitude, arena);
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto* sigma_native = copy_optional(sigma, arena);
    const auto phase_native = to_native(phase, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_gauss_pulse(amplitude_native, duration_native, port_native, clock_native, sigma_native, phase_native, &operation_native));
    return Operation(operation_native);
}

/// Makes nothing, for `duration` seconds.
inline Operation operation_idle_pulse(double duration) {
    Arena arena;
    const auto duration_native = to_native(duration, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_idle_pulse(duration_native, &operation_native));
    return Operation(operation_native);
}

/// Makes an integration of the input against weights: real ones for each path, spread evenly
/// over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
/// weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
inline Operation operation_iq_integration(
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    const std::optional<double>& duration,
    const std::optional<std::string>& acq_label,
    const std::vector<double>& weights_a,
    const std::vector<double>& weights_b,
    const std::optional<bool>& average_segment_repetitions
) {
    Arena arena;
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto* duration_native = copy_optional(duration, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto* weights_a_native = copy_array(weights_a, arena);
    const auto* weights_b_native = copy_array(weights_b, arena);
    const std::size_t weights_count_native = get_length("weights_count", {weights_a.size(), weights_b.size()});
    const auto* average_segment_repetitions_native = copy_optional(average_segment_repetitions, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_iq_integration(port_native, clock_native, duration_native, acq_label_native, weights_a_native, weights_b_native, weights_count_native, average_segment_repetitions_native, &operation_native));
    return Operation(operation_native);
}

/// Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
/// a `QraceControlLoopStrategy`, says. The body is copied.
inline Operation operation_loop(const Operation& body, std::uint32_t repetitions, std::uint32_t strategy) {
    Arena arena;
    auto* body_native = body.get();
    const auto repetitions_native = to_native(repetitions, arena);
    const auto strategy_native = to_native(strategy, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_loop(body_native, repetitions_native, strategy_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a digital output high for a while.
inline Operation operation_marker_pulse(
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double fine_start_delay,
    double fine_end_delay
) {
    Arena arena;
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto fine_start_delay_native = to_native(fine_start_delay, arena);
    const auto fine_end_delay_native = to_native(fine_end_delay, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_marker_pulse(duration_native, port_native, clock_native, fine_start_delay_native, fine_end_delay_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
/// null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
/// if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
/// false. `feedback_trigger_label` is the name its result is sent under to a conditional
/// operation, or null.
inline Operation operation_measure(
    const std::vector<std::optional<std::string>>& qubits,
    const std::optional<std::string>& acq_label,
    const std::optional<std::string>& acq_protocol,
    const std::optional<bool>& average_segment_repetitions,
    const std::optional<std::string>& feedback_trigger_label,
    const std::vector<DeviceOverride>& overrides
) {
    Arena arena;
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    const auto acq_label_native = to_native(acq_label, arena);
    const auto acq_protocol_native = to_native(acq_protocol, arena);
    const auto* average_segment_repetitions_native = copy_optional(average_segment_repetitions, arena);
    const auto feedback_trigger_label_native = to_native(feedback_trigger_label, arena);
    const auto* overrides_native = copy_array(overrides, arena);
    const std::size_t override_count_native = get_length("override_count", {overrides.size()});
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_measure(qubits_native, qubit_count_native, acq_label_native, acq_protocol_native, average_segment_repetitions_native, feedback_trigger_label_native, overrides_native, override_count_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
/// pulse, interpolated onto the instrument's time grid as `interpolation`, a
/// `QraceControlInterpolation`, says. `amplitude` scales them; null is 1.
inline Operation operation_numerical_pulse(
    const std::vector<Complex>& samples,
    const std::vector<double>& t_samples,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    const std::optional<Complex>& amplitude,
    std::uint32_t interpolation,
    double phase
) {
    Arena arena;
    const auto* samples_native = copy_array(samples, arena);
    const auto* t_samples_native = copy_array(t_samples, arena);
    const std::size_t count_native = get_length("count", {samples.size(), t_samples.size()});
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto* amplitude_native = copy_optional(amplitude, arena);
    const auto interpolation_native = to_native(interpolation, arena);
    const auto phase_native = to_native(phase, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_numerical_pulse(samples_native, t_samples_native, count_native, port_native, clock_native, amplitude_native, interpolation_native, phase_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a line from zero to the amplitude.
inline Operation operation_ramp_pulse(
    double amplitude,
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double phase
) {
    Arena arena;
    const auto amplitude_native = to_native(amplitude, arena);
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto phase_native = to_native(phase, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_ramp_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a reading of the phase a clock has by then, under a name.
inline Operation operation_read_clock_phase(
    const std::optional<std::string>& clock,
    const std::optional<std::string>& reading
) {
    Arena arena;
    const auto clock_native = to_native(clock, arena);
    const auto reading_native = to_native(reading, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_read_clock_phase(clock_native, reading_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a reset of the phase of a clock to 0.
inline Operation operation_reset_clock_phase(const std::optional<std::string>& clock) {
    Arena arena;
    const auto clock_native = to_native(clock, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_reset_clock_phase(clock_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
inline Operation operation_rxy(
    double theta,
    double phi,
    const std::optional<std::string>& qubit,
    const std::vector<DeviceOverride>& overrides
) {
    Arena arena;
    const auto theta_native = to_native(theta, arena);
    const auto phi_native = to_native(phi, arena);
    const auto qubit_native = to_native(qubit, arena);
    const auto* overrides_native = copy_array(overrides, arena);
    const std::size_t override_count_native = get_length("override_count", {overrides.size()});
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_rxy(theta_native, phi_native, qubit_native, overrides_native, override_count_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a rotation by `theta` about z.
inline Operation operation_rz(
    double theta,
    const std::optional<std::string>& qubit,
    const std::vector<DeviceOverride>& overrides
) {
    Arena arena;
    const auto theta_native = to_native(theta, arena);
    const auto qubit_native = to_native(qubit, arena);
    const auto* overrides_native = copy_array(overrides, arena);
    const std::size_t override_count_native = get_length("override_count", {overrides.size()});
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_rz(theta_native, qubit_native, overrides_native, override_count_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a schedule an operation of another, done as one. It is copied.
inline Operation operation_schedule(const Schedule& schedule) {
    auto* schedule_native = schedule.get();
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_schedule(schedule_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
inline Operation operation_set_clock_frequency(
    const std::optional<std::string>& clock,
    const std::optional<double>& frequency
) {
    Arena arena;
    const auto clock_native = to_native(clock, arena);
    const auto* frequency_native = copy_optional(frequency, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_set_clock_frequency(clock_native, frequency_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a setting of the phase of a clock, whatever it was shifted by before.
inline Operation operation_set_clock_phase(double phase, const std::optional<std::string>& clock) {
    Arena arena;
    const auto phase_native = to_native(phase, arena);
    const auto clock_native = to_native(clock, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_set_clock_phase(phase_native, clock_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
/// readings times its factor.
inline Operation operation_set_clock_phase_by_readings(
    double phase,
    const std::optional<std::string>& clock,
    const std::vector<std::optional<std::string>>& names,
    const std::vector<double>& factors
) {
    Arena arena;
    const auto phase_native = to_native(phase, arena);
    const auto clock_native = to_native(clock, arena);
    const auto* names_native = copy_array(names, arena);
    const auto* factors_native = copy_array(factors, arena);
    const std::size_t count_native = get_length("count", {names.size(), factors.size()});
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_set_clock_phase_by_readings(phase_native, clock_native, names_native, factors_native, count_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a shift of the phase of a clock.
inline Operation operation_shift_clock_phase(double phase_shift, const std::optional<std::string>& clock) {
    Arena arena;
    const auto phase_shift_native = to_native(phase_shift, arena);
    const auto clock_native = to_native(clock, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_shift_clock_phase(phase_shift_native, clock_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
/// readings times its factor.
inline Operation operation_shift_clock_phase_by_readings(
    double phase_shift,
    const std::optional<std::string>& clock,
    const std::vector<std::optional<std::string>>& names,
    const std::vector<double>& factors
) {
    Arena arena;
    const auto phase_shift_native = to_native(phase_shift, arena);
    const auto clock_native = to_native(clock, arena);
    const auto* names_native = copy_array(names, arena);
    const auto* factors_native = copy_array(factors, arena);
    const std::size_t count_native = get_length("count", {names.size(), factors.size()});
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_shift_clock_phase_by_readings(phase_shift_native, clock_native, names_native, factors_native, count_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a square with Hann-shaped edges.
inline Operation operation_soft_square_pulse(
    double amplitude,
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double phase
) {
    Arena arena;
    const auto amplitude_native = to_native(amplitude, arena);
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto phase_native = to_native(phase, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_soft_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
/// that has a default clock.
inline Operation operation_square_pulse(
    const Complex& amplitude,
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double phase
) {
    Arena arena;
    const auto amplitude_native = to_native(amplitude, arena);
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto phase_native = to_native(phase, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
/// is given in the first pass, and `step` more in each pass after it. The parameter is the
/// amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
/// `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
/// copied.
inline Operation operation_stepped(const Operation& operation, double step) {
    Arena arena;
    auto* operation_native = operation.get();
    const auto step_native = to_native(step, arena);
    ::QraceControlOperation* stepped_native = nullptr;
    check(::qrace_control_operation_stepped(operation_native, step_native, &stepped_native));
    return Operation(stepped_native);
}

/// Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
/// which compiling for a device solves.
inline Operation operation_stretch_delay(
    double duration,
    const std::vector<std::optional<std::string>>& names,
    const std::vector<double>& factors
) {
    Arena arena;
    const auto duration_native = to_native(duration, arena);
    const auto* names_native = copy_array(names, arena);
    const auto* factors_native = copy_array(factors, arena);
    const std::size_t count_native = get_length("count", {names.size(), factors.size()});
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_stretch_delay(duration_native, names_native, factors_native, count_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a point where lines meet, which the lines with a stretch end at.
inline Operation operation_synchronize() {
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_synchronize(&operation_native));
    return Operation(operation_native);
}

/// Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
/// compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
/// to a conditional operation, or null.
inline Operation operation_thresholded_iq_integration(
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double duration,
    const std::optional<std::string>& acq_label,
    double acq_rotation,
    double acq_threshold,
    const std::optional<bool>& average_segment_repetitions,
    const std::optional<std::string>& feedback_trigger_label
) {
    Arena arena;
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto duration_native = to_native(duration, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto acq_rotation_native = to_native(acq_rotation, arena);
    const auto acq_threshold_native = to_native(acq_threshold, arena);
    const auto* average_segment_repetitions_native = copy_optional(average_segment_repetitions, arena);
    const auto feedback_trigger_label_native = to_native(feedback_trigger_label, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_thresholded_iq_integration(port_native, clock_native, duration_native, acq_label_native, acq_rotation_native, acq_threshold_native, average_segment_repetitions_native, feedback_trigger_label_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
/// `feedback_trigger_condition`, a `QraceControlTriggerCondition`, names.
inline Operation operation_thresholded_trigger_count(
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double duration,
    std::uint32_t threshold,
    std::uint32_t feedback_trigger_condition,
    const std::optional<std::string>& acq_label,
    const std::optional<bool>& average_segment_repetitions,
    const std::optional<std::string>& feedback_trigger_label
) {
    Arena arena;
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto duration_native = to_native(duration, arena);
    const auto threshold_native = to_native(threshold, arena);
    const auto feedback_trigger_condition_native = to_native(feedback_trigger_condition, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto* average_segment_repetitions_native = copy_optional(average_segment_repetitions, arena);
    const auto feedback_trigger_label_native = to_native(feedback_trigger_label, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_thresholded_trigger_count(port_native, clock_native, duration_native, threshold_native, feedback_trigger_condition_native, acq_label_native, average_segment_repetitions_native, feedback_trigger_label_native, &operation_native));
    return Operation(operation_native);
}

/// Makes the mark of the instant that time tags with `QRACE_CONTROL_TIME_REF_TIMESTAMP` are counted from.
inline Operation operation_timestamp(const std::optional<std::string>& port, const std::optional<std::string>& clock) {
    Arena arena;
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_timestamp(port_native, clock_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a record of the time of one trigger on an input: the one `time_source`, a
/// `QraceControlTimeSource`, names, counted from what `time_ref`, a `QraceControlTimeRef`, names. A null clock is
/// `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
/// trigger the time is counted from with `QRACE_CONTROL_TIME_REF_PORT`, and null otherwise.
inline Operation operation_timetag(
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    const std::optional<std::string>& acq_label,
    const std::optional<bool>& average_segment_repetitions,
    std::uint32_t time_source,
    std::uint32_t time_ref,
    const std::optional<std::string>& time_ref_port,
    double fine_start_delay,
    double fine_end_delay
) {
    Arena arena;
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto* average_segment_repetitions_native = copy_optional(average_segment_repetitions, arena);
    const auto time_source_native = to_native(time_source, arena);
    const auto time_ref_native = to_native(time_ref, arena);
    const auto time_ref_port_native = to_native(time_ref_port, arena);
    const auto fine_start_delay_native = to_native(fine_start_delay, arena);
    const auto fine_end_delay_native = to_native(fine_end_delay, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_timetag(duration_native, port_native, clock_native, acq_label_native, average_segment_repetitions_native, time_source_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a record of the times of all the triggers on an input, as `qrace_control_operation_timetag`
/// counts them.
inline Operation operation_timetag_trace(
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    const std::optional<std::string>& acq_label,
    std::uint32_t time_ref,
    const std::optional<std::string>& time_ref_port,
    double fine_start_delay,
    double fine_end_delay
) {
    Arena arena;
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto time_ref_native = to_native(time_ref, arena);
    const auto time_ref_port_native = to_native(time_ref_port, arena);
    const auto fine_start_delay_native = to_native(fine_start_delay, arena);
    const auto fine_end_delay_native = to_native(fine_end_delay, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_timetag_trace(duration_native, port_native, clock_native, acq_label_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a recording of the raw input.
inline Operation operation_trace(
    double duration,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    const std::optional<std::string>& acq_label
) {
    Arena arena;
    const auto duration_native = to_native(duration, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_trace(duration_native, port_native, clock_native, acq_label_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
/// the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
/// nanosecond.
inline Operation operation_trigger_count(
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double duration,
    const std::optional<std::string>& acq_label,
    const std::optional<bool>& average_segment_repetitions,
    double fine_start_delay,
    double fine_end_delay
) {
    Arena arena;
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto duration_native = to_native(duration, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto* average_segment_repetitions_native = copy_optional(average_segment_repetitions, arena);
    const auto fine_start_delay_native = to_native(fine_start_delay, arena);
    const auto fine_end_delay_native = to_native(fine_end_delay, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_trigger_count(port_native, clock_native, duration_native, acq_label_native, average_segment_repetitions_native, fine_start_delay_native, fine_end_delay_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a count of the triggers on an input that keeps how many repetitions had each count.
inline Operation operation_trigger_count_distribution(
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock,
    double duration,
    const std::optional<std::string>& acq_label,
    double fine_start_delay,
    double fine_end_delay
) {
    Arena arena;
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    const auto duration_native = to_native(duration, arena);
    const auto acq_label_native = to_native(acq_label, arena);
    const auto fine_start_delay_native = to_native(fine_start_delay, arena);
    const auto fine_end_delay_native = to_native(fine_end_delay, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_trigger_count_distribution(port_native, clock_native, duration_native, acq_label_native, fine_start_delay_native, fine_end_delay_native, &operation_native));
    return Operation(operation_native);
}

/// Makes a constant output level, which holds until it is set again.
inline Operation operation_voltage_offset(
    double offset_path_i,
    double offset_path_q,
    const std::optional<std::string>& port,
    const std::optional<std::string>& clock
) {
    Arena arena;
    const auto offset_path_i_native = to_native(offset_path_i, arena);
    const auto offset_path_q_native = to_native(offset_path_q, arena);
    const auto port_native = to_native(port, arena);
    const auto clock_native = to_native(clock, arena);
    ::QraceControlOperation* operation_native = nullptr;
    check(::qrace_control_operation_voltage_offset(offset_path_i_native, offset_path_q_native, port_native, clock_native, &operation_native));
    return Operation(operation_native);
}

/// Writes to `*output` the output at `index`, from 0; they are in the order of their names as
/// strings. Its pointers are valid until the outputs are freed.
inline Output outputs_get(const Outputs& outputs, std::size_t index) {
    Arena arena;
    auto* outputs_native = outputs.get();
    const auto index_native = to_native(index, arena);
    Native<Output> output_native{};
    check(::qrace_control_outputs_get(outputs_native, index_native, &output_native));
    return from_native<Output>(output_native);
}

/// Writes to `*count` how many outputs there are.
inline std::size_t outputs_get_count(const Outputs& outputs) {
    auto* outputs_native = outputs.get();
    Native<std::size_t> count_native{};
    check(::qrace_control_outputs_get_count(outputs_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Reads what a program, and the files it includes, declare, without converting it.
///
/// `options` is null, or gives the files the program includes. `*json` becomes an object of
/// `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
/// `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
/// `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
/// Free it with
/// `qrace_control_free_string`.
inline std::optional<std::string> qasm_inspect(
    const std::optional<std::string>& qasm,
    const ConversionOptions& options
) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    auto* options_native = options.get();
    char* json_native = nullptr;
    check(::qrace_control_qasm_inspect(qasm_native, options_native, &json_native));
    return take_text(json_native);
}

/// Parses an OpenQASM 3 program.
///
/// `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
/// an object with its type under `node`. Free it with `qrace_control_free_string`.
inline std::optional<std::string> qasm_parse(const std::optional<std::string>& qasm) {
    Arena arena;
    const auto qasm_native = to_native(qasm, arena);
    char* json_native = nullptr;
    check(::qrace_control_qasm_parse(qasm_native, &json_native));
    return take_text(json_native);
}

/// Arms the sequencers of prepared instructions, to be started by
/// `qrace_control_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
/// and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
/// when each is armed before any is started.
inline void qblox_arm(const QbloxCluster& cluster, const ClusterInstructions& instructions) {
    auto* cluster_native = cluster.get();
    auto* instructions_native = instructions.get();
    check(::qrace_control_qblox_arm(cluster_native, instructions_native));
}

/// Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
inline void qblox_arm_sequencer(const QbloxCluster& cluster, std::uint32_t slot, std::uint32_t sequencer) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    check(::qrace_control_qblox_arm_sequencer(cluster_native, slot_native, sequencer_native));
}

/// Empties the cluster's error queue. Fails with `QRACE_CONTROL_INSTRUMENT_ERROR` if it held anything.
inline void qblox_check_error_queue(const QbloxCluster& cluster) {
    auto* cluster_native = cluster.get();
    check(::qrace_control_qblox_check_error_queue(cluster_native));
}

/// Compiles a timed schedule for the Qblox clusters of a hardware configuration.
///
/// On success `*compiled` is a handle to free with `qrace_control_compiled_instructions_free`; on failure it
/// is null. `qrace_control_compiled_instructions_get_cluster` gives the instructions of each cluster.
inline CompiledInstructions qblox_compile(const TimedSchedule& schedule, const HardwareConfig& hardware) {
    auto* schedule_native = schedule.get();
    auto* hardware_native = hardware.get();
    ::QraceControlCompiledInstructions* compiled_native = nullptr;
    check(::qrace_control_qblox_compile(schedule_native, hardware_native, &compiled_native));
    return CompiledInstructions(compiled_native);
}

/// Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
///
/// `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
/// On success `*cluster` is a handle to close with `qrace_control_qblox_close`; on failure it is null.
inline QbloxCluster qblox_connect(const std::optional<std::string>& address, std::uint32_t timeout_ms) {
    Arena arena;
    const auto address_native = to_native(address, arena);
    const auto timeout_ms_native = to_native(timeout_ms, arena);
    ::QraceControlQbloxCluster* cluster_native = nullptr;
    check(::qrace_control_qblox_connect(address_native, timeout_ms_native, &cluster_native));
    return QbloxCluster(cluster_native);
}

/// Clears what a sequencer acquired, keeping its acquisitions.
inline void qblox_delete_acquisition_data(const QbloxCluster& cluster, std::uint32_t slot, std::uint32_t sequencer) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    check(::qrace_control_qblox_delete_acquisition_data(cluster_native, slot_native, sequencer_native));
}

/// Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
/// `qrace_control_qblox_get_channel_map` does for outputs. Readout modules only.
inline Channels qblox_get_acquisition_channel_map(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    ::QraceControlChannels* channels_native = nullptr;
    check(::qrace_control_qblox_get_acquisition_channel_map(cluster_native, slot_native, sequencer_native, &channels_native));
    return Channels(channels_native);
}

/// Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
/// which `qrace_control_acquisitions_get_count` and `qrace_control_acquisitions_get` read as arrays. Free it with
/// `qrace_control_acquisitions_free`; on failure it is null.
inline Acquisitions qblox_get_acquisitions(const QbloxCluster& cluster, std::uint32_t slot, std::uint32_t sequencer) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    ::QraceControlAcquisitions* acquisitions_native = nullptr;
    check(::qrace_control_qblox_get_acquisitions(cluster_native, slot_native, sequencer_native, &acquisitions_native));
    return Acquisitions(acquisitions_native);
}

/// Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
/// `qrace_control_channels_get` reads. Free it with `qrace_control_channels_free`; on failure it is null.
inline Channels qblox_get_channel_map(const QbloxCluster& cluster, std::uint32_t slot, std::uint32_t sequencer) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    ::QraceControlChannels* channels_native = nullptr;
    check(::qrace_control_qblox_get_channel_map(cluster_native, slot_native, sequencer_native, &channels_native));
    return Channels(channels_native);
}

/// Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
/// valid until the cluster is closed.
inline Identity qblox_get_identity(const QbloxCluster& cluster) {
    auto* cluster_native = cluster.get();
    Native<Identity> identity_native{};
    check(::qrace_control_qblox_get_identity(cluster_native, &identity_native));
    return from_native<Identity>(identity_native);
}

/// Writes to `*json` the configuration of a channel of a QTM. Free it with `qrace_control_free_string`.
/// Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that is not a QTM.
inline std::optional<std::string> qblox_get_io_channel_config(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t channel
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto channel_native = to_native(channel, arena);
    char* json_native = nullptr;
    check(::qrace_control_qblox_get_io_channel_config(cluster_native, slot_native, channel_native, &json_native));
    return take_text(json_native);
}

/// Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
/// JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
/// channel's `scope_mode` says. Free it with `qrace_control_free_string`.
inline std::optional<std::string> qblox_get_io_channel_scope_data(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t channel
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto channel_native = to_native(channel, arena);
    char* json_native = nullptr;
    check(::qrace_control_qblox_get_io_channel_scope_data(cluster_native, slot_native, channel_native, &json_native));
    return take_text(json_native);
}

/// Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
/// valid until the cluster is closed.
inline Module qblox_get_module(const QbloxCluster& cluster, std::size_t index) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto index_native = to_native(index, arena);
    Native<Module> module_native{};
    check(::qrace_control_qblox_get_module(cluster_native, index_native, &module_native));
    return from_native<Module>(module_native);
}

/// Writes to `*count` how many modules were in the cluster when it was connected to.
inline std::size_t qblox_get_module_count(const QbloxCluster& cluster) {
    auto* cluster_native = cluster.get();
    Native<std::size_t> count_native{};
    check(::qrace_control_qblox_get_module_count(cluster_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes a setting of a module to `*value`. The parameters are those of
/// `qrace_control_qblox_set_module_parameter`.
inline double qblox_get_module_parameter(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    ModuleParameter parameter,
    std::uint32_t index
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto parameter_native = to_native(parameter, arena);
    const auto index_native = to_native(index, arena);
    Native<double> value_native{};
    check(::qrace_control_qblox_get_module_parameter(cluster_native, slot_native, parameter_native, index_native, &value_native));
    return from_native<double>(value_native);
}

/// Writes to `*results` a handle of what a run of the instructions measured, by acquisition
/// label, which `qrace_control_results_get_count` and `qrace_control_results_get` read as arrays. Call it after
/// `qrace_control_qblox_wait_done`. Free it with `qrace_control_results_free`; on failure it is null.
inline Results qblox_get_results(const QbloxCluster& cluster, const ClusterInstructions& instructions) {
    auto* cluster_native = cluster.get();
    auto* instructions_native = instructions.get();
    ::QraceControlResults* results_native = nullptr;
    check(::qrace_control_qblox_get_results(cluster_native, instructions_native, &results_native));
    return Results(results_native);
}

/// Writes to `*control` a handle to what stops the run of the cluster. Free it with
/// `qrace_control_run_control_free`; on failure it is null.
///
/// Ask for it before the run is waited for: the cluster is used by one thread at a time. The
/// control is then used from another thread.
inline RunControl qblox_get_run_control(const QbloxCluster& cluster) {
    auto* cluster_native = cluster.get();
    ::QraceControlRunControl* control_native = nullptr;
    check(::qrace_control_qblox_get_run_control(cluster_native, &control_native));
    return RunControl(control_native);
}

/// Writes to `*json` the configuration of a readout module's scope, which records raw input.
/// Free it with `qrace_control_free_string`. Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that does not
/// acquire.
inline std::optional<std::string> qblox_get_scope_config(const QbloxCluster& cluster, std::uint32_t slot) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    char* json_native = nullptr;
    check(::qrace_control_qblox_get_scope_config(cluster_native, slot_native, &json_native));
    return take_text(json_native);
}

/// Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
/// with `qrace_control_free_string`.
inline std::optional<std::string> qblox_get_sequencer_config(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    char* json_native = nullptr;
    check(::qrace_control_qblox_get_sequencer_config(cluster_native, slot_native, sequencer_native, &json_native));
    return take_text(json_native);
}

/// Writes to `*report` a handle of a sequencer's status, state and flags, which
/// `qrace_control_sequencer_report_get` reads. Free it with `qrace_control_sequencer_report_free`; on failure it is
/// null.
inline SequencerReport qblox_get_sequencer_status(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    ::QraceControlSequencerReport* report_native = nullptr;
    check(::qrace_control_qblox_get_sequencer_status(cluster_native, slot_native, sequencer_native, &report_native));
    return SequencerReport(report_native);
}

/// Joins the bits of a register into one number for each repetition: bit `k` of the number is
/// what `register[k]` was measured as.
///
/// `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
/// them; arrays a kind of values does not use may be null. `register` is the name of a register of
/// bits, or of one bit. On success `*numbers` is a handle, which `qrace_control_numbers_get` reads, to free
/// with `qrace_control_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
/// kind of values its protocol and bin mode do not have, or whose label is given twice is
/// `QRACE_CONTROL_INVALID_INPUT`, as is what is not a bit of the register.
inline Numbers qblox_join_bits(
    const std::vector<AcquisitionResult>& results,
    const std::optional<std::string>& register_
) {
    Arena arena;
    const auto* results_native = copy_array(results, arena);
    const std::size_t count_native = get_length("count", {results.size()});
    const auto register_native = to_native(register_, arena);
    ::QraceControlNumbers* numbers_native = nullptr;
    check(::qrace_control_qblox_join_bits(results_native, count_native, register_native, &numbers_native));
    return Numbers(numbers_native);
}

/// Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
/// program, waveforms, weights and acquisitions.
inline void qblox_prepare(const QbloxCluster& cluster, const ClusterInstructions& instructions) {
    auto* cluster_native = cluster.get();
    auto* instructions_native = instructions.get();
    check(::qrace_control_qblox_prepare(cluster_native, instructions_native));
}

/// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
inline void qblox_set_acquisition_channel_map(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer,
    const ChannelMap& map
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    const auto* map_native = copy_value(map, arena);
    check(::qrace_control_qblox_set_acquisition_channel_map(cluster_native, slot_native, sequencer_native, map_native));
}

/// Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
inline void qblox_set_channel_map(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer,
    const ChannelMap& map
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    const auto* map_native = copy_value(map, arena);
    check(::qrace_control_qblox_set_channel_map(cluster_native, slot_native, sequencer_native, map_native));
}

/// Sets a setting of a module that is one number. `index` says which output, input or oscillator
/// of the module.
inline void qblox_set_module_parameter(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    ModuleParameter parameter,
    std::uint32_t index,
    double value
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto parameter_native = to_native(parameter, arena);
    const auto index_native = to_native(index, arena);
    const auto value_native = to_native(value, arena);
    check(::qrace_control_qblox_set_module_parameter(cluster_native, slot_native, parameter_native, index_native, value_native));
}

/// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
inline void qblox_set_reference_source(const QbloxCluster& cluster, bool is_internal) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto is_internal_native = to_native(is_internal, arena);
    check(::qrace_control_qblox_set_reference_source(cluster_native, is_internal_native));
}

/// Starts the sequencers of prepared instructions together: `qrace_control_qblox_arm`, then
/// `qrace_control_qblox_start_all_sequencers`.
inline void qblox_start(const QbloxCluster& cluster, const ClusterInstructions& instructions) {
    auto* cluster_native = cluster.get();
    auto* instructions_native = instructions.get();
    check(::qrace_control_qblox_start(cluster_native, instructions_native));
}

/// Starts every armed sequencer of every module together.
inline void qblox_start_all_sequencers(const QbloxCluster& cluster) {
    auto* cluster_native = cluster.get();
    check(::qrace_control_qblox_start_all_sequencers(cluster_native));
}

/// Starts an armed sequencer.
inline void qblox_start_sequencer(const QbloxCluster& cluster, std::uint32_t slot, std::uint32_t sequencer) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    check(::qrace_control_qblox_start_sequencer(cluster_native, slot_native, sequencer_native));
}

/// Stops every sequencer of every module, armed ones included.
inline void qblox_stop_all_sequencers(const QbloxCluster& cluster) {
    auto* cluster_native = cluster.get();
    check(::qrace_control_qblox_stop_all_sequencers(cluster_native));
}

/// Stops a sequencer.
inline void qblox_stop_sequencer(const QbloxCluster& cluster, std::uint32_t slot, std::uint32_t sequencer) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    check(::qrace_control_qblox_stop_sequencer(cluster_native, slot_native, sequencer_native));
}

/// Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
/// `qrace_control_qblox_get_acquisitions` finds it.
inline void qblox_store_scope_acquisition(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer,
    const std::optional<std::string>& name
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    const auto name_native = to_native(name, arena);
    check(::qrace_control_qblox_store_scope_acquisition(cluster_native, slot_native, sequencer_native, name_native));
}

/// Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
/// `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
/// set it to. Fails with `QRACE_CONTROL_INVALID_INPUT` if the configuration has no such value.
inline void qblox_update_io_channel_config(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t channel,
    const std::optional<std::string>& changes_json
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto channel_native = to_native(channel, arena);
    const auto changes_json_native = to_native(changes_json, arena);
    check(::qrace_control_qblox_update_io_channel_config(cluster_native, slot_native, channel_native, changes_json_native));
}

/// Sets some values of a scope's configuration, as `qrace_control_qblox_update_sequencer_config` does
/// for a sequencer.
inline void qblox_update_scope_config(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    const std::optional<std::string>& changes_json
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto changes_json_native = to_native(changes_json, arena);
    check(::qrace_control_qblox_update_scope_config(cluster_native, slot_native, changes_json_native));
}

/// Sets some values of a sequencer's configuration and leaves the rest as it is.
///
/// `changes_json` is an object: each key is a JSON pointer into the configuration, such as
/// `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `QRACE_CONTROL_INVALID_INPUT` if
/// the configuration has no such value.
inline void qblox_update_sequencer_config(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer,
    const std::optional<std::string>& changes_json
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    const auto changes_json_native = to_native(changes_json, arena);
    check(::qrace_control_qblox_update_sequencer_config(cluster_native, slot_native, sequencer_native, changes_json_native));
}

/// Replaces the sequence of a sequencer.
inline void qblox_upload_sequence(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer,
    const Sequence& sequence
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    auto* sequence_native = sequence.get();
    check(::qrace_control_qblox_upload_sequence(cluster_native, slot_native, sequencer_native, sequence_native));
}

/// Waits until every sequencer of the instructions has stopped. Fails with `QRACE_CONTROL_TIMEOUT`
/// if one is still running after `timeout_ms`, with `QRACE_CONTROL_INSTRUMENT_ERROR` if one stopped on an
/// error, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
inline void qblox_wait_done(
    const QbloxCluster& cluster,
    const ClusterInstructions& instructions,
    std::uint32_t timeout_ms
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    auto* instructions_native = instructions.get();
    const auto timeout_ms_native = to_native(timeout_ms, arena);
    check(::qrace_control_qblox_wait_done(cluster_native, instructions_native, timeout_ms_native));
}

/// Waits until a sequencer is no longer running, then writes its status to `*report` as
/// `qrace_control_qblox_get_sequencer_status` does. Fails with `QRACE_CONTROL_TIMEOUT` if it is still running after
/// `timeout_ms`, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
inline SequencerReport qblox_wait_for_sequencer(
    const QbloxCluster& cluster,
    std::uint32_t slot,
    std::uint32_t sequencer,
    std::uint32_t timeout_ms
) {
    Arena arena;
    auto* cluster_native = cluster.get();
    const auto slot_native = to_native(slot, arena);
    const auto sequencer_native = to_native(sequencer, arena);
    const auto timeout_ms_native = to_native(timeout_ms, arena);
    ::QraceControlSequencerReport* report_native = nullptr;
    check(::qrace_control_qblox_wait_for_sequencer(cluster_native, slot_native, sequencer_native, timeout_ms_native, &report_native));
    return SequencerReport(report_native);
}

/// Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
/// that has a ramp, or `qrace_control_spi_rack_set_dacs_zero`.
inline bool ramp_control_is_ramping(const RampControl& control) {
    auto* control_native = control.get();
    Native<bool> is_ramping_native{};
    check(::qrace_control_ramp_control_is_ramping(control_native, &is_ramping_native));
    return from_native<bool>(is_ramping_native);
}

/// Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
/// on, and the call that ramps returns `QRACE_CONTROL_STOPPED`. `qrace_control_spi_rack_set_dacs_zero` is stopped
/// as a whole. Does nothing if no ramp is under way.
inline void ramp_control_stop(const RampControl& control) {
    auto* control_native = control.get();
    check(::qrace_control_ramp_control_stop(control_native));
}

/// Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
/// in their order as strings. Its pointers are valid until the results are freed.
inline AcquisitionResult results_get(const Results& results, std::size_t index) {
    Arena arena;
    auto* results_native = results.get();
    const auto index_native = to_native(index, arena);
    Native<AcquisitionResult> result_native{};
    check(::qrace_control_results_get(results_native, index_native, &result_native));
    return from_native<AcquisitionResult>(result_native);
}

/// Writes to `*count` how many acquisition labels the results hold.
inline std::size_t results_get_count(const Results& results) {
    auto* results_native = results.get();
    Native<std::size_t> count_native{};
    check(::qrace_control_results_get_count(results_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Stops the run that was armed last: the call that waits for it stops every sequencer of the
/// cluster and returns `QRACE_CONTROL_STOPPED`, and so does one that waits for it later. The next run is
/// not stopped.
inline void run_control_stop(const RunControl& control) {
    auto* control_native = control.get();
    check(::qrace_control_run_control_stop(control_native));
}

/// Adds an operation where `placement` says, or, if it is null, where the one before it ends.
/// `constraints` are more places it may go. The operation is copied. The placement is checked
/// here: a label another operation has is `QRACE_CONTROL_INVALID_INPUT`. That each label it is placed
/// against is one an operation has is checked when the schedule is built.
inline void schedule_builder_add(
    const ScheduleBuilder& builder,
    const Operation& operation,
    const std::optional<Placement>& placement,
    const std::vector<TimingConstraint>& constraints
) {
    Arena arena;
    auto* builder_native = builder.get();
    auto* operation_native = operation.get();
    const auto* placement_native = copy_optional(placement, arena);
    const auto* constraints_native = copy_array(constraints, arena);
    const std::size_t constraint_count_native = get_length("constraint_count", {constraints.size()});
    check(::qrace_control_schedule_builder_add(builder_native, operation_native, placement_native, constraints_native, constraint_count_native));
}

/// Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
/// left as it is, to add to and build again.
///
/// On success `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
inline Schedule schedule_builder_build(const ScheduleBuilder& builder) {
    auto* builder_native = builder.get();
    ::QraceControlSchedule* schedule_native = nullptr;
    check(::qrace_control_schedule_builder_build(builder_native, &schedule_native));
    return Schedule(schedule_native);
}

/// Starts a schedule called `name`, which may be null for none, run `repetitions` times.
///
/// On success `*builder` is a handle to free with `qrace_control_schedule_builder_free`; on failure it is
/// null.
inline ScheduleBuilder schedule_builder_new(const std::optional<std::string>& name, std::uint32_t repetitions) {
    Arena arena;
    const auto name_native = to_native(name, arena);
    const auto repetitions_native = to_native(repetitions, arena);
    ::QraceControlScheduleBuilder* builder_native = nullptr;
    check(::qrace_control_schedule_builder_new(name_native, repetitions_native, &builder_native));
    return ScheduleBuilder(builder_native);
}

/// Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
/// configuration's.
inline void schedule_builder_set_clock(
    const ScheduleBuilder& builder,
    const std::optional<std::string>& clock,
    double frequency
) {
    Arena arena;
    auto* builder_native = builder.get();
    const auto clock_native = to_native(clock, arena);
    const auto frequency_native = to_native(frequency, arena);
    check(::qrace_control_schedule_builder_set_clock(builder_native, clock_native, frequency_native));
}

/// Gives the schedule a length, in seconds: its operations end within it, and what follows it
/// waits for all of it.
inline void schedule_builder_set_duration(const ScheduleBuilder& builder, double duration) {
    Arena arena;
    auto* builder_native = builder.get();
    const auto duration_native = to_native(duration, arena);
    check(::qrace_control_schedule_builder_set_duration(builder_native, duration_native));
}

/// Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
/// `clocks` and `operations`. Free it with `qrace_control_schedule_free`.
inline Schedule schedule_read(const std::optional<std::string>& text, Format format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceControlSchedule* schedule_native = nullptr;
    check(::qrace_control_schedule_read(text_native, format_native, &schedule_native));
    return Schedule(schedule_native);
}

/// Writes a schedule to `*json`. Free it with `qrace_control_free_string`.
inline std::optional<std::string> schedule_to_json(const Schedule& schedule) {
    auto* schedule_native = schedule.get();
    char* json_native = nullptr;
    check(::qrace_control_schedule_to_json(schedule_native, &json_native));
    return take_text(json_native);
}

/// Makes a copy of a schedule that is run `repetitions` times, at least once. On success
/// `*repeated` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
inline Schedule schedule_with_repetitions(const Schedule& schedule, std::uint32_t repetitions) {
    Arena arena;
    auto* schedule_native = schedule.get();
    const auto repetitions_native = to_native(repetitions, arena);
    ::QraceControlSchedule* repeated_native = nullptr;
    check(::qrace_control_schedule_with_repetitions(schedule_native, repetitions_native, &repeated_native));
    return Schedule(repeated_native);
}

/// Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
/// `qrace_control_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
/// null.
///
/// On success `*sequence` is a handle to free with `qrace_control_sequence_free`; on failure it is null. A
/// program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
/// a sample outside -1 to 1 are `QRACE_CONTROL_INVALID_INPUT`.
inline Sequence sequence_new(
    const std::optional<std::string>& program,
    const std::vector<Waveform>& waveforms,
    const std::vector<Waveform>& weights,
    const std::vector<AcquisitionSpec>& acquisitions
) {
    Arena arena;
    const auto program_native = to_native(program, arena);
    const auto* waveforms_native = copy_array(waveforms, arena);
    const std::size_t waveform_count_native = get_length("waveform_count", {waveforms.size()});
    const auto* weights_native = copy_array(weights, arena);
    const std::size_t weight_count_native = get_length("weight_count", {weights.size()});
    const auto* acquisitions_native = copy_array(acquisitions, arena);
    const std::size_t acquisition_count_native = get_length("acquisition_count", {acquisitions.size()});
    ::QraceControlSequence* sequence_native = nullptr;
    check(::qrace_control_sequence_new(program_native, waveforms_native, waveform_count_native, weights_native, weight_count_native, acquisitions_native, acquisition_count_native, &sequence_native));
    return Sequence(sequence_native);
}

/// Reads what a sequencer runs from JSON, in the layout of qblox-instruments' sequence files:
/// `program`, and `waveforms`, `weights` and `acquisitions` by name, each of which may be left
/// out; one that is `null` counts as left out. It is checked as `qrace_control_sequence_new` checks it. An attribute a sequence lacks, a name that
/// is given twice and a list where an object belongs are refused. Free it with
/// `qrace_control_sequence_free`.
inline Sequence sequence_read(const std::optional<std::string>& text, Format format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceControlSequence* sequence_native = nullptr;
    check(::qrace_control_sequence_read(text_native, format_native, &sequence_native));
    return Sequence(sequence_native);
}

/// Writes to `*status` the status a report holds. Its pointers are valid until the report is
/// freed.
inline SequencerStatus sequencer_report_get(const SequencerReport& report) {
    auto* report_native = report.get();
    Native<SequencerStatus> status_native{};
    check(::qrace_control_sequencer_report_get(report_native, &status_native));
    return from_native<SequencerStatus>(status_native);
}

/// Adds the couplers of an SPI configuration, to set the current of each by its name: the S4g that
/// each is on, unless it was added before, and the ramp of its DAC. Nothing that the rack outputs
/// changes. `spi_config` is the text of an `spi_config.toml`, which qrace-tuner reads too.
inline void spi_rack_add_couplers(const SpiRack& rack, const std::optional<std::string>& spi_config) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto spi_config_native = to_native(spi_config, arena);
    check(::qrace_control_spi_rack_add_couplers(rack_native, spi_config_native));
}

/// Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
/// Nothing they output changes. A module is added before its DACs are used.
inline void spi_rack_add_spi_module(const SpiRack& rack, std::uint8_t address, SpiModuleType module_type) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto address_native = to_native(address, arena);
    const auto module_type_native = to_native(module_type, arena);
    check(::qrace_control_spi_rack_add_spi_module(rack_native, address_native, module_type_native));
}

/// Makes a DAC go to each new value at once, which is how a DAC starts.
inline void spi_rack_clear_ramp(const SpiRack& rack, std::uint8_t module, std::uint8_t dac) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    check(::qrace_control_spi_rack_clear_ramp(rack_native, module_native, dac_native));
}

/// Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
/// unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
/// the TCP socket of an emulated rack.
///
/// `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
/// handle to close with `qrace_control_spi_rack_close`; on failure it is null.
inline SpiRack spi_rack_connect(const std::optional<std::string>& port, std::uint32_t timeout_ms) {
    Arena arena;
    const auto port_native = to_native(port, arena);
    const auto timeout_ms_native = to_native(timeout_ms, arena);
    ::QraceControlSpiRack* rack_native = nullptr;
    check(::qrace_control_spi_rack_connect(port_native, timeout_ms_native, &rack_native));
    return SpiRack(rack_native);
}

/// What `spi_rack_get_battery_voltages` returns.
struct SpiRackGetBatteryVoltagesResult {
    double positive{};
    double negative{};
};

/// Writes the positive and the negative battery voltage, in volts, to `*positive` and
/// `*negative`.
inline SpiRackGetBatteryVoltagesResult spi_rack_get_battery_voltages(const SpiRack& rack) {
    auto* rack_native = rack.get();
    Native<double> positive_native{};
    Native<double> negative_native{};
    check(::qrace_control_spi_rack_get_battery_voltages(rack_native, &positive_native, &negative_native));
    return {from_native<double>(positive_native), from_native<double>(negative_native)};
}

/// Writes the current, in amperes, that biases a coupler to `*current`.
inline double spi_rack_get_coupler_current(const SpiRack& rack, const std::optional<std::string>& coupler) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto coupler_native = to_native(coupler, arena);
    Native<double> current_native{};
    check(::qrace_control_spi_rack_get_coupler_current(rack_native, coupler_native, &current_native));
    return from_native<double>(current_native);
}

/// Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
inline double spi_rack_get_current(const SpiRack& rack, std::uint8_t module, std::uint8_t dac) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    Native<double> current_native{};
    check(::qrace_control_spi_rack_get_current(rack_native, module_native, dac_native, &current_native));
    return from_native<double>(current_native);
}

/// Writes the firmware version of the controller to `*text`, as plain text. Free it with
/// `qrace_control_free_string`.
inline std::optional<std::string> spi_rack_get_firmware_version(const SpiRack& rack) {
    auto* rack_native = rack.get();
    char* text_native = nullptr;
    check(::qrace_control_spi_rack_get_firmware_version(rack_native, &text_native));
    return take_text(text_native);
}

/// Writes the modules that were added to `*modules`.
inline SpiModules spi_rack_get_modules(const SpiRack& rack) {
    auto* rack_native = rack.get();
    Native<SpiModules> modules_native{};
    check(::qrace_control_spi_rack_get_modules(rack_native, &modules_native));
    return from_native<SpiModules>(modules_native);
}

/// What `spi_rack_get_ramp` returns.
struct SpiRackGetRampResult {
    double rate{};
    double max_step{};
};

/// Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
inline SpiRackGetRampResult spi_rack_get_ramp(const SpiRack& rack, std::uint8_t module, std::uint8_t dac) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    Native<double> rate_native{};
    Native<double> max_step_native{};
    check(::qrace_control_spi_rack_get_ramp(rack_native, module_native, dac_native, &rate_native, &max_step_native));
    return {from_native<double>(rate_native), from_native<double>(max_step_native)};
}

/// Writes a handle to what stops the ramps of a rack to `*control`. Free it with
/// `qrace_control_ramp_control_free`; on failure it is null.
///
/// Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
/// holds it until it is done. The control is then used from another thread.
inline RampControl spi_rack_get_ramp_control(const SpiRack& rack) {
    auto* rack_native = rack.get();
    ::QraceControlRampControl* control_native = nullptr;
    check(::qrace_control_spi_rack_get_ramp_control(rack_native, &control_native));
    return RampControl(control_native);
}

/// Writes the span of a DAC to `*span`.
inline Span spi_rack_get_span(const SpiRack& rack, std::uint8_t module, std::uint8_t dac) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    Native<Span> span_native{};
    check(::qrace_control_spi_rack_get_span(rack_native, module_native, dac_native, &span_native));
    return from_native<Span>(span_native);
}

/// Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
inline double spi_rack_get_stepsize(const SpiRack& rack, std::uint8_t module, std::uint8_t dac) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    Native<double> stepsize_native{};
    check(::qrace_control_spi_rack_get_stepsize(rack_native, module_native, dac_native, &stepsize_native));
    return from_native<double>(stepsize_native);
}

/// Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
inline double spi_rack_get_temperature(const SpiRack& rack) {
    auto* rack_native = rack.get();
    Native<double> temperature_native{};
    check(::qrace_control_spi_rack_get_temperature(rack_native, &temperature_native));
    return from_native<double>(temperature_native);
}

/// Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
inline double spi_rack_get_voltage(const SpiRack& rack, std::uint8_t module, std::uint8_t dac) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    Native<double> voltage_native{};
    check(::qrace_control_spi_rack_get_voltage(rack_native, module_native, dac_native, &voltage_native));
    return from_native<double>(voltage_native);
}

/// Sets the current, in amperes, that biases a coupler. It must be within the coupler's
/// `max_current`, either way. This returns when the coupler's ramp is done.
inline void spi_rack_set_coupler_current(
    const SpiRack& rack,
    const std::optional<std::string>& coupler,
    double current
) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto coupler_native = to_native(coupler, arena);
    const auto current_native = to_native(current, arena);
    check(::qrace_control_spi_rack_set_coupler_current(rack_native, coupler_native, current_native));
}

/// Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
/// must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
/// done.
inline void spi_rack_set_current(const SpiRack& rack, std::uint8_t module, std::uint8_t dac, double current) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    const auto current_native = to_native(current, arena);
    check(::qrace_control_spi_rack_set_current(rack_native, module_native, dac_native, current_native));
}

/// Sets every DAC of every module that was added to 0, each by its ramp if it has one.
inline void spi_rack_set_dacs_zero(const SpiRack& rack) {
    auto* rack_native = rack.get();
    check(::qrace_control_spi_rack_set_dacs_zero(rack_native));
}

/// Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
/// `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
/// to cross the widest span of the module is taken for a mistake, and refused.
inline void spi_rack_set_ramp(
    const SpiRack& rack,
    std::uint8_t module,
    std::uint8_t dac,
    double rate,
    double max_step
) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    const auto rate_native = to_native(rate, arena);
    const auto max_step_native = to_native(max_step, arena);
    check(::qrace_control_spi_rack_set_ramp(rack_native, module_native, dac_native, rate_native, max_step_native));
}

/// Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
/// hold that.
inline void spi_rack_set_span(const SpiRack& rack, std::uint8_t module, std::uint8_t dac, Span span) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    const auto span_native = to_native(span, arena);
    check(::qrace_control_spi_rack_set_span(rack_native, module_native, dac_native, span_native));
}

/// Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
/// be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
inline void spi_rack_set_voltage(const SpiRack& rack, std::uint8_t module, std::uint8_t dac, double voltage) {
    Arena arena;
    auto* rack_native = rack.get();
    const auto module_native = to_native(module, arena);
    const auto dac_native = to_native(dac, arena);
    const auto voltage_native = to_native(voltage, arena);
    check(::qrace_control_spi_rack_set_voltage(rack_native, module_native, dac_native, voltage_native));
}

/// Reads a timed schedule from JSON. Free it with `qrace_control_timed_schedule_free`.
inline TimedSchedule timed_schedule_read(const std::optional<std::string>& text, Format format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceControlTimedSchedule* schedule_native = nullptr;
    check(::qrace_control_timed_schedule_read(text_native, format_native, &schedule_native));
    return TimedSchedule(schedule_native);
}

/// Writes a timed schedule to `*json`. Free it with `qrace_control_free_string`.
inline std::optional<std::string> timed_schedule_to_json(const TimedSchedule& schedule) {
    auto* schedule_native = schedule.get();
    char* json_native = nullptr;
    check(::qrace_control_timed_schedule_to_json(schedule_native, &json_native));
    return take_text(json_native);
}

}  // namespace qrace_control::generated
