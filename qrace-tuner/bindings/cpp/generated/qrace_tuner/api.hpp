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
// Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

#pragma once

#include <cstddef>
#include <cstdint>
#include <memory>
#include <optional>
#include <string>
#include <vector>

#include <qrace_tuner.h>
#include <qrace_tuner/error.hpp>

#include "enums.hpp"
#include "handles.hpp"
#include "runtime.hpp"
#include "structs.hpp"

namespace qrace_tuner::generated {

/// The version of the library this was generated from.
inline constexpr const char* version = "2027.1.9";

inline void check(::QraceTunerStatus status) {
    if (status == 0) {
        return;
    }
    const std::string message = from_native<std::optional<std::string>>(::qrace_tuner_last_error_message()).value_or("");
    throw ::qrace::tuner::detail::LibraryError(
        static_cast<std::int32_t>(status),
        message,
        0,
        0,
        std::nullopt
    );
}

inline std::optional<std::string> take_text(char* text) {
    const std::unique_ptr<char, void (*)(char*)> owner(text, ::qrace_tuner_free_string);
    return from_native<std::optional<std::string>>(text);
}

/// Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
/// with `qrace_tuner_fits_free`.
inline Fits analyse(
    const std::optional<std::string>& node,
    const Dataset& dataset,
    const std::optional<std::string>& element
) {
    Arena arena;
    const auto node_native = to_native(node, arena);
    auto* dataset_native = dataset.get();
    const auto element_native = to_native(element, arena);
    ::QraceTunerFits* fits_native = nullptr;
    check(::qrace_tuner_analyse(node_native, dataset_native, element_native, &fits_native));
    return Fits(fits_native);
}

/// Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
inline std::optional<std::string> dataset_get_attributes(const Dataset& dataset) {
    auto* dataset_native = dataset.get();
    Native<std::optional<std::string>> attributes_native{};
    check(::qrace_tuner_dataset_get_attributes(dataset_native, &attributes_native));
    return from_native<std::optional<std::string>>(attributes_native);
}

/// Writes to `*axis` the axis at `index`, from 0, in the order of their names.
inline Axis dataset_get_axis(const Dataset& dataset, std::size_t index) {
    Arena arena;
    auto* dataset_native = dataset.get();
    const auto index_native = to_native(index, arena);
    Native<Axis> axis_native{};
    check(::qrace_tuner_dataset_get_axis(dataset_native, index_native, &axis_native));
    return from_native<Axis>(axis_native);
}

/// Writes to `*count` how many axes the dataset has.
inline std::size_t dataset_get_axis_count(const Dataset& dataset) {
    auto* dataset_native = dataset.get();
    Native<std::size_t> count_native{};
    check(::qrace_tuner_dataset_get_axis_count(dataset_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Writes to `*variable` the variable at `index`, from 0, in the order of their names.
inline Variable dataset_get_variable(const Dataset& dataset, std::size_t index) {
    Arena arena;
    auto* dataset_native = dataset.get();
    const auto index_native = to_native(index, arena);
    Native<Variable> variable_native{};
    check(::qrace_tuner_dataset_get_variable(dataset_native, index_native, &variable_native));
    return from_native<Variable>(variable_native);
}

/// Writes to `*count` how many variables the dataset has.
inline std::size_t dataset_get_variable_count(const Dataset& dataset) {
    auto* dataset_native = dataset.get();
    Native<std::size_t> count_native{};
    check(::qrace_tuner_dataset_get_variable_count(dataset_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
/// caller's, to free with `qrace_tuner_dataset_free`.
inline Dataset dataset_read(const std::optional<std::string>& path) {
    Arena arena;
    const auto path_native = to_native(path, arena);
    ::QraceTunerDataset* dataset_native = nullptr;
    check(::qrace_tuner_dataset_read(path_native, &dataset_native));
    return Dataset(dataset_native);
}

/// Reads a device configuration from TOML or JSON text, and checks it.
///
/// On success `*config` is a handle to free with `qrace_tuner_device_config_free`; on failure it is null.
/// Text that is not a device configuration, or a format it is not read from, is `QRACE_TUNER_INVALID_INPUT`.
inline DeviceConfig device_config_read(const std::optional<std::string>& text, QraceControlFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceTunerDeviceConfig* config_native = nullptr;
    check(::qrace_tuner_device_config_read(text_native, format_native, &config_native));
    return DeviceConfig(config_native);
}

/// Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
/// `qrace_tuner_free_string`.
inline std::optional<std::string> device_config_to_json(const DeviceConfig& config) {
    auto* config_native = config.get();
    char* json_native = nullptr;
    check(::qrace_tuner_device_config_to_json(config_native, &json_native));
    return take_text(json_native);
}

/// Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
/// values, and each status `calibrated` or `not_calibrated`. Free it with `qrace_tuner_device_state_free`.
inline DeviceState device_state_read(const std::optional<std::string>& text, QraceControlFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceTunerDeviceState* state_native = nullptr;
    check(::qrace_tuner_device_state_read(text_native, format_native, &state_native));
    return DeviceState(state_native);
}

/// Writes a device state to `*toml` as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
/// The couplers are numbered from 0, in the order of their names. Free it with `qrace_tuner_free_string`.
inline std::optional<std::string> device_state_to_calibration_seed(const DeviceState& state) {
    auto* state_native = state.get();
    char* toml_native = nullptr;
    check(::qrace_tuner_device_state_to_calibration_seed(state_native, &toml_native));
    return take_text(toml_native);
}

/// Writes a device state to `*json`, as a run's `results.json`. Free it with `qrace_tuner_free_string`.
inline std::optional<std::string> device_state_to_json(const DeviceState& state) {
    auto* state_native = state.get();
    char* json_native = nullptr;
    check(::qrace_tuner_device_state_to_json(state_native, &json_native));
    return take_text(json_native);
}

/// Writes to `*fit` the value at `index`, from 0, in the order of their names.
inline Fit fits_get(const Fits& fits, std::size_t index) {
    Arena arena;
    auto* fits_native = fits.get();
    const auto index_native = to_native(index, arena);
    Native<Fit> fit_native{};
    check(::qrace_tuner_fits_get(fits_native, index_native, &fit_native));
    return from_native<Fit>(fit_native);
}

/// Writes to `*count` how many values the fits hold.
inline std::size_t fits_get_count(const Fits& fits) {
    auto* fits_native = fits.get();
    Native<std::size_t> count_native{};
    check(::qrace_tuner_fits_get_count(fits_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
/// run the calibrated gates through qrace-control. The text is the caller's, to free with
/// `qrace_tuner_free_string`.
inline std::optional<std::string> get_device_file(const Session& session) {
    auto* session_native = session.get();
    char* openpulse_native = nullptr;
    check(::qrace_tuner_get_device_file(session_native, &openpulse_native));
    return take_text(openpulse_native);
}

/// The device state: each element's values, and its status per node, which a later session may start from.
/// It is the caller's, to free with `qrace_tuner_device_state_free`.
inline DeviceState get_device_state(const Session& session) {
    auto* session_native = session.get();
    ::QraceTunerDeviceState* state_native = nullptr;
    check(::qrace_tuner_get_device_state(session_native, &state_native));
    return DeviceState(state_native);
}

/// Reads a hardware configuration from JSON or YAML text, and checks it as qrace-control's
/// `qrace_control_hardware_config_read` does. Free it with `qrace_tuner_hardware_config_free`.
inline HardwareConfig hardware_config_read(const std::optional<std::string>& text, QraceControlFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceTunerHardwareConfig* config_native = nullptr;
    check(::qrace_tuner_hardware_config_read(text_native, format_native, &config_native));
    return HardwareConfig(config_native);
}

/// Writes a hardware configuration to `*json`. Free it with `qrace_tuner_free_string`.
inline std::optional<std::string> hardware_config_to_json(const HardwareConfig& config) {
    auto* config_native = config.get();
    char* json_native = nullptr;
    check(::qrace_tuner_hardware_config_to_json(config_native, &json_native));
    return take_text(json_native);
}

/// Reads limits from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration. Free them with `qrace_tuner_limits_free`.
inline Limits limits_read(const std::optional<std::string>& text, QraceControlFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceTunerLimits* limits_native = nullptr;
    check(::qrace_tuner_limits_read(text_native, format_native, &limits_native));
    return Limits(limits_native);
}

/// Writes limits to `*json`. Free it with `qrace_tuner_free_string`.
inline std::optional<std::string> limits_to_json(const Limits& limits) {
    auto* limits_native = limits.get();
    char* json_native = nullptr;
    check(::qrace_tuner_limits_to_json(limits_native, &json_native));
    return take_text(json_native);
}

/// Reads a node configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration. Free it with `qrace_tuner_node_config_free`.
inline NodeConfig node_config_read(const std::optional<std::string>& text, QraceControlFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceTunerNodeConfig* config_native = nullptr;
    check(::qrace_tuner_node_config_read(text_native, format_native, &config_native));
    return NodeConfig(config_native);
}

/// Writes a node configuration to `*json`. Free it with `qrace_tuner_free_string`.
inline std::optional<std::string> node_config_to_json(const NodeConfig& config) {
    auto* config_native = config.get();
    char* json_native = nullptr;
    check(::qrace_tuner_node_config_to_json(config_native, &json_native));
    return take_text(json_native);
}

/// Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
/// The session is the caller's, to close with `qrace_tuner_close`.
inline Session open(const SessionConfig& config) {
    auto* config_native = config.get();
    ::QraceTunerSession* session_native = nullptr;
    check(::qrace_tuner_open(config_native, &session_native));
    return Session(session_native);
}

/// Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
/// of it.
inline Outcome run_get(const Run& run, std::size_t index) {
    Arena arena;
    auto* run_native = run.get();
    const auto index_native = to_native(index, arena);
    Native<Outcome> outcome_native{};
    check(::qrace_tuner_run_get(run_native, index_native, &outcome_native));
    return from_native<Outcome>(outcome_native);
}

/// Writes to `*count` how many elements the node ran for.
inline std::size_t run_get_count(const Run& run) {
    auto* run_native = run.get();
    Native<std::size_t> count_native{};
    check(::qrace_tuner_run_get_count(run_native, &count_native));
    return from_native<std::size_t>(count_native);
}

/// What the node measured. The dataset is the caller's, to free with `qrace_tuner_dataset_free`, and may outlive the
/// run.
inline Dataset run_get_dataset(const Run& run) {
    auto* run_native = run.get();
    ::QraceTunerDataset* dataset_native = nullptr;
    check(::qrace_tuner_run_get_dataset(run_native, &dataset_native));
    return Dataset(dataset_native);
}

/// What the node found of the element at `index`, from 0. That of an element that is not calibrated is
/// `QRACE_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `qrace_tuner_fits_free`, and may outlive the run.
inline Fits run_get_fits(const Run& run, std::size_t index) {
    Arena arena;
    auto* run_native = run.get();
    const auto index_native = to_native(index, arena);
    ::QraceTunerFits* fits_native = nullptr;
    check(::qrace_tuner_run_get_fits(run_native, index_native, &fits_native));
    return Fits(fits_native);
}

/// Writes to `*node` the name of the node that ran. It is valid until the run is freed.
inline std::optional<std::string> run_get_node(const Run& run) {
    auto* run_native = run.get();
    Native<std::optional<std::string>> node_native{};
    check(::qrace_tuner_run_get_node(run_native, &node_native));
    return from_native<std::optional<std::string>>(node_native);
}

/// Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
/// fits or failure, and its dataset. The run is the caller's, to free with `qrace_tuner_run_free`.
inline Run run_node(const Session& session, const std::optional<std::string>& node) {
    Arena arena;
    auto* session_native = session.get();
    const auto node_native = to_native(node, arena);
    ::QraceTunerRun* run_native = nullptr;
    check(::qrace_tuner_run_node(session_native, node_native, &run_native));
    return Run(run_native);
}

/// Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
inline void session_config_add_cluster(
    const SessionConfig& config,
    const std::optional<std::string>& name,
    const std::optional<std::string>& address
) {
    Arena arena;
    auto* config_native = config.get();
    const auto name_native = to_native(name, arena);
    const auto address_native = to_native(address, arena);
    check(::qrace_tuner_session_config_add_cluster(config_native, name_native, address_native));
}

/// Sets the nodes that `node` runs after, in place of those it runs after in the graph.
inline void session_config_add_dependency(
    const SessionConfig& config,
    const std::optional<std::string>& node,
    const std::vector<std::optional<std::string>>& nodes
) {
    Arena arena;
    auto* config_native = config.get();
    const auto node_native = to_native(node, arena);
    const auto* nodes_native = copy_array(nodes, arena);
    const std::size_t node_count_native = get_length("node_count", {nodes.size()});
    check(::qrace_tuner_session_config_add_dependency(config_native, node_native, nodes_native, node_count_native));
}

/// Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
/// The address of each cluster of the hardware configuration is still to be added. The documents are copied:
/// they may be freed once it returns. Free it with `qrace_tuner_session_config_free`.
inline SessionConfig session_config_new(
    const std::vector<std::optional<std::string>>& qubits,
    const DeviceConfig& device_config,
    const HardwareConfig& hardware_config
) {
    Arena arena;
    const auto* qubits_native = copy_array(qubits, arena);
    const std::size_t qubit_count_native = get_length("qubit_count", {qubits.size()});
    auto* device_config_native = device_config.get();
    auto* hardware_config_native = hardware_config.get();
    ::QraceTunerSessionConfig* config_native = nullptr;
    check(::qrace_tuner_session_config_new(qubits_native, qubit_count_native, device_config_native, hardware_config_native, &config_native));
    return SessionConfig(config_native);
}

/// Sets the couplers to tune, each of two of the qubits. They need `qrace_tuner_session_config_set_spi`.
inline void session_config_set_couplers(
    const SessionConfig& config,
    const std::vector<std::optional<std::string>>& couplers
) {
    Arena arena;
    auto* config_native = config.get();
    const auto* couplers_native = copy_array(couplers, arena);
    const std::size_t coupler_count_native = get_length("coupler_count", {couplers.size()});
    check(::qrace_tuner_session_config_set_couplers(config_native, couplers_native, coupler_count_native));
}

/// Sets how far the session may go: what is beyond a limit fails its node before it is played or set.
inline void session_config_set_limits(const SessionConfig& config, const Limits& limits) {
    auto* config_native = config.get();
    auto* limits_native = limits.get();
    check(::qrace_tuner_session_config_set_limits(config_native, limits_native));
}

/// Sets how each node is run, in place of the defaults.
inline void session_config_set_node_config(const SessionConfig& config, const NodeConfig& node_config) {
    auto* config_native = config.get();
    auto* node_config_native = node_config.get();
    check(::qrace_tuner_session_config_set_node_config(config_native, node_config_native));
}

/// Sets the folder that what the session measures and finds is written to. Nothing is written without one.
inline void session_config_set_output(const SessionConfig& config, const std::optional<std::string>& output) {
    Arena arena;
    auto* config_native = config.get();
    const auto output_native = to_native(output, arena);
    check(::qrace_tuner_session_config_set_output(config_native, output_native));
}

/// Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
/// port or `socket://HOST:PORT`.
inline void session_config_set_spi(
    const SessionConfig& config,
    const SpiConfig& spi_config,
    const std::optional<std::string>& spi_port
) {
    Arena arena;
    auto* config_native = config.get();
    auto* spi_config_native = spi_config.get();
    const auto spi_port_native = to_native(spi_port, arena);
    check(::qrace_tuner_session_config_set_spi(config_native, spi_config_native, spi_port_native));
}

/// Sets what an earlier session found, laid over the device configuration.
inline void session_config_set_start(const SessionConfig& config, const DeviceState& start) {
    auto* config_native = config.get();
    auto* start_native = start.get();
    check(::qrace_tuner_session_config_set_start(config_native, start_native));
}

/// Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
/// this is not called.
inline void session_config_set_timeout(const SessionConfig& config, std::uint64_t timeout_ms) {
    Arena arena;
    auto* config_native = config.get();
    const auto timeout_ms_native = to_native(timeout_ms, arena);
    check(::qrace_tuner_session_config_set_timeout(config_native, timeout_ms_native));
}

/// Reads an SPI configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
/// configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
/// `qrace_tuner_spi_config_free`.
inline SpiConfig spi_config_read(const std::optional<std::string>& text, QraceControlFormat format) {
    Arena arena;
    const auto text_native = to_native(text, arena);
    const auto format_native = to_native(format, arena);
    ::QraceTunerSpiConfig* config_native = nullptr;
    check(::qrace_tuner_spi_config_read(text_native, format_native, &config_native));
    return SpiConfig(config_native);
}

/// Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
/// `qrace_tuner_free_string`.
inline std::optional<std::string> spi_config_to_json(const SpiConfig& config) {
    auto* config_native = config.get();
    char* json_native = nullptr;
    check(::qrace_tuner_spi_config_to_json(config_native, &json_native));
    return take_text(json_native);
}

/// Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
/// depend on; one that fails a node is not run for the nodes after it. The tune is as `qrace_tuner_start_tune`'s.
inline Tune start_nodes(const Session& session, const std::vector<std::optional<std::string>>& nodes) {
    Arena arena;
    auto* session_native = session.get();
    const auto* nodes_native = copy_array(nodes, arena);
    const std::size_t node_count_native = get_length("node_count", {nodes.size()});
    ::QraceTunerTune* tune_native = nullptr;
    check(::qrace_tuner_start_nodes(session_native, nodes_native, node_count_native, &tune_native));
    return Tune(tune_native);
}

/// Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
/// with `qrace_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
/// its end or is freed, the session refuses other calls but `qrace_tuner_stop`. The tune is the
/// caller's, to free with `qrace_tuner_tune_free`.
inline Tune start_tune(const Session& session, const std::optional<std::string>& target) {
    Arena arena;
    auto* session_native = session.get();
    const auto target_native = to_native(target, arena);
    ::QraceTunerTune* tune_native = nullptr;
    check(::qrace_tuner_start_tune(session_native, target_native, &tune_native));
    return Tune(tune_native);
}

/// Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
/// `qrace_tuner_run_node`, before its next current: the call that runs it then returns `QRACE_TUNER_STOPPED`, and the
/// couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
/// ignored.
inline void stop(const Session& session) {
    auto* session_native = session.get();
    ::qrace_tuner_stop(session_native);
}

/// Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
/// false once every node has run. What ends a tune early, such as `qrace_tuner_stop` or a lost connection, is the
/// status of the call that would have given the event after it.
inline bool tune_advance(const Tune& tune) {
    auto* tune_native = tune.get();
    Native<bool> has_event_native{};
    check(::qrace_tuner_tune_advance(tune_native, &has_event_native));
    return from_native<bool>(has_event_native);
}

/// Ends a tune before its last event: stops it, as `qrace_tuner_stop` does, and waits until the node in hand has run.
/// The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
inline void tune_end(const Tune& tune) {
    auto* tune_native = tune.get();
    check(::qrace_tuner_tune_end(tune_native));
}

/// Writes to `*event` the event a tune is at. A tune is at none before `qrace_tuner_tune_advance` gives the first and
/// after the last, which is `QRACE_TUNER_INVALID_INPUT`.
inline Event tune_get_event(const Tune& tune) {
    auto* tune_native = tune.get();
    Native<Event> event_native{};
    check(::qrace_tuner_tune_get_event(tune_native, &event_native));
    return from_native<Event>(event_native);
}

/// What the node found and measured whose end a tune is at. At the start of one it is `QRACE_TUNER_INVALID_INPUT`. The
/// run is the caller's, to free with `qrace_tuner_run_free`, and may outlive the tune.
inline Run tune_get_run(const Tune& tune) {
    auto* tune_native = tune.get();
    ::QraceTunerRun* run_native = nullptr;
    check(::qrace_tuner_tune_get_run(tune_native, &run_native));
    return Run(run_native);
}

}  // namespace qrace_tuner::generated
