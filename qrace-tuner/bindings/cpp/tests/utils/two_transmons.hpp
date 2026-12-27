// This code is part of rfqontrol-tuner.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

#pragma once

#include <string>
#include <vector>

#include <rfqontrol/twin.hpp>
#include <rfqontrol_tuner.hpp>

/// Starts a twin of the test chip.
inline rfqontrol::Twin start_twin() {
    rfqontrol::TwinOptions options;
    options.cluster = "cluster0";
    return rfqontrol::Twin(
        rfqontrol::Chip::from_file("chip.toml"), rfqontrol::Wiring::from_file("wiring.toml"), options);
}

/// The options that every session of the test chip has.
inline rfqontrol_tuner::SessionOptions make_options() {
    rfqontrol_tuner::SessionOptions options;
    options.node_config = rfqontrol_tuner::NodeConfig::from_file("node_config.toml");
    return options;
}

/// Opens a session on a twin of the test chip.
inline rfqontrol_tuner::Session open_session(
    const rfqontrol::Twin& twin,
    const rfqontrol_tuner::SessionOptions& options = make_options(),
    const std::vector<std::string>& qubits = {"q06"}
) {
    return rfqontrol_tuner::Session(
        qubits,
        rfqontrol_tuner::DeviceConfig::from_file("device_config.toml"),
        rfqontrol_tuner::HardwareConfig::from_file("hardware.json"),
        {{"cluster0", twin.cluster_address()}},
        options);
}
