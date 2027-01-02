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

#include <fstream>
#include <iterator>
#include <string>
#include <vector>

#include <qrace_control/twin.hpp>
#include <qrace_tuner.hpp>

/// Starts a twin of the test chip.
inline qrace::control::Twin start_twin() {
    qrace::control::TwinOptions options;
    options.cluster = "cluster0";
    return qrace::control::Twin(
        qrace::control::Chip::from_file("chip.toml"), qrace::control::Wiring::from_file("wiring.toml"), options);
}

/// The options that every session of the test chip has.
inline qrace::tuner::SessionOptions make_options() {
    qrace::tuner::SessionOptions options;
    options.node_config = qrace::tuner::NodeConfig::from_file("node_config.toml");
    return options;
}

/// The text of the chip's limits, with one of them replaced by a lower one.
inline std::string read_limits(const std::string& limit, const std::string& lower) {
    std::ifstream file("limits.toml");
    std::string text{std::istreambuf_iterator<char>(file), std::istreambuf_iterator<char>()};
    return text.replace(text.find(limit), limit.size(), lower);
}

/// Opens a session on a twin of the test chip.
inline qrace::tuner::Session open_session(
    const qrace::control::Twin& twin,
    const qrace::tuner::SessionOptions& options = make_options(),
    const std::vector<std::string>& qubits = {"q06"}
) {
    return qrace::tuner::Session(
        qubits,
        qrace::tuner::DeviceConfig::from_file("device_config.toml"),
        qrace::tuner::HardwareConfig::from_file("hardware.json"),
        {{"cluster0", twin.cluster_address()}},
        options);
}
