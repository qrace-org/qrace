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

#pragma once

#include <chrono>
#include <cstdint>
#include <filesystem>
#include <functional>
#include <map>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>

#include <qrace_tuner/config.hpp>
#include <qrace_tuner/detail/texts.hpp>
#include <qrace_tuner/detail/generated.hpp>
#include <qrace_tuner/run.hpp>

namespace qrace::tuner {

/// What a session may be opened with, beside what it needs.
struct SessionOptions {
    /// How each node is run, where its defaults do not do.
    std::optional<NodeConfig> node_config;
    /// The couplers to tune, each of two of the qubits. They need `spi_config` and `spi_port`.
    std::vector<std::string> couplers;
    std::optional<SpiConfig> spi_config;
    /// The port of the SPI rack: a serial port, or `socket://HOST:PORT`.
    std::optional<std::string> spi_port;
    /// What an earlier session found, to start from.
    std::optional<DeviceState> start;
    /// The folder to write what is measured and found to. Nothing is written without one.
    std::optional<std::filesystem::path> output;
    /// How long a cluster may take to answer, and to run a program beyond how long it plays.
    std::chrono::milliseconds timeout = std::chrono::seconds(60);
    /// The nodes that each node named here runs after, in place of its own.
    std::map<std::string, std::vector<std::string>> depends_on;
    /// How far the session may go. Nothing is held back without them.
    std::optional<Limits> limits;
};

/// A node of a tune that starts, or that has run.
struct Progress {
    std::string node;
    /// The qubits or couplers it runs for.
    std::vector<std::string> elements;
    /// What it found, once it has run: null as it starts. It is valid until the function that is told returns.
    const NodeRun* run;
};

using OnProgress = std::function<void(const Progress&)>;

namespace detail {

inline generated::SessionConfig make_session_config(
    const std::vector<std::string>& qubits,
    const DeviceConfig& device_config,
    const HardwareConfig& hardware_config,
    const std::map<std::string, std::string>& clusters,
    const SessionOptions& options
) {
    if (options.timeout.count() <= 0) {
        throw std::invalid_argument("a timeout is above 0");
    }
    generated::SessionConfig config =
        generated::session_config_new(give_texts(qubits), device_config.handle(), hardware_config.handle());
    for (const auto& [name, address] : clusters) {
        generated::session_config_add_cluster(config, name, address);
    }
    if (options.node_config) {
        generated::session_config_set_node_config(config, options.node_config->handle());
    }
    generated::session_config_set_couplers(config, give_texts(options.couplers));
    if (options.spi_config.has_value() != options.spi_port.has_value()) {
        throw std::invalid_argument("an SPI configuration needs the port of its rack, and a port its configuration");
    }
    if (options.spi_config) {
        generated::session_config_set_spi(config, options.spi_config->handle(), options.spi_port);
    }
    if (options.start) {
        generated::session_config_set_start(config, options.start->handle());
    }
    if (options.output) {
        generated::session_config_set_output(config, options.output->string());
    }
    generated::session_config_set_timeout(config, static_cast<std::uint64_t>(options.timeout.count()));
    for (const auto& [node, nodes] : options.depends_on) {
        generated::session_config_add_dependency(config, node, give_texts(nodes));
    }
    if (options.limits) {
        generated::session_config_set_limits(config, options.limits->handle());
    }
    return config;
}

/// Goes through a tune to its last event, telling `on_progress` of each node, and gives the run of each that ran.
inline std::vector<NodeRun> go_through(const generated::Tune& tune, const OnProgress& on_progress) {
    std::vector<NodeRun> runs;
    while (generated::tune_advance(tune)) {
        const generated::Event event = generated::tune_get_event(tune);
        Progress progress{event.node.value(), read_texts(event.elements), nullptr};
        if (event.kind == generated::EventKind::finished) {
            runs.push_back(read_run(generated::tune_get_run(tune)));
            progress.run = &runs.back();
        }
        if (on_progress) {
            on_progress(progress);
        }
    }
    return runs;
}

/// Goes through a tune, and ends it if `on_progress` throws: what it throws goes on once the node in hand has run.
inline std::vector<NodeRun> run_tune(const generated::Tune& tune, const OnProgress& on_progress) {
    try {
        return go_through(tune, on_progress);
    } catch (...) {
        generated::tune_end(tune);
        throw;
    }
}

}  // namespace detail

/// A calibration session: what is known of the chip, and the connections to its instruments, which close when it is
/// destroyed. A call waits until it is done. Another thread's call waits for it, but for `stop`; while a tune runs,
/// one is an `Error`.
class Session {
public:
    /// Connects to each cluster, whose addresses are by their names in the hardware configuration, to tune these
    /// qubits. The device file numbers them from 0 in this order.
    Session(
        const std::vector<std::string>& qubits,
        const DeviceConfig& device_config,
        const HardwareConfig& hardware_config,
        const std::map<std::string, std::string>& clusters,
        const SessionOptions& options = SessionOptions()
    )
        : handle_(generated::open(
              detail::make_session_config(qubits, device_config, hardware_config, clusters, options))) {}

    /// Runs `target` and the nodes it depends on, for each qubit or coupler that is not calibrated for them yet, and
    /// gives the run of each node that ran, in order. `on_progress` is told as each node starts and ends; the tune is
    /// stopped if it throws.
    std::vector<NodeRun> tune(const std::string& target, const OnProgress& on_progress = nullptr) {
        return detail::run_tune(generated::start_tune(handle_, target), on_progress);
    }

    /// Runs nodes in the order given, for every qubit or coupler, whatever they depend on. One that fails a node is
    /// not run for the nodes after it. The rest is as `tune`.
    std::vector<NodeRun> run_nodes(const std::vector<std::string>& nodes, const OnProgress& on_progress = nullptr) {
        return detail::run_tune(generated::start_nodes(handle_, detail::give_texts(nodes)), on_progress);
    }

    /// Runs one node for every qubit, or every coupler, calibrated or not.
    NodeRun run_node(const std::string& node) {
        return detail::read_run(generated::run_node(handle_, node));
    }

    /// Asks a tune to stop before its next node, and a node of couplers before its next current. The call that runs it
    /// then throws an `Error` of the kind `stopped`. It may be called from any thread, and from `on_progress`. While
    /// nothing runs, it does nothing.
    void stop() const {
        generated::stop(handle_);
    }

    /// Gives what is known of the chip, which a later session may start from.
    DeviceState device_state() const {
        return DeviceState(generated::get_device_state(handle_));
    }

    /// Gives the chip as calibrated, as OpenPulse: a program that includes it as `device.inc` runs the calibrated gates
    /// through qrace-control.
    std::string device_file() const {
        return generated::get_device_file(handle_).value();
    }

private:
    generated::Session handle_;
};

}  // namespace qrace::tuner
