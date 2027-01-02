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

#include <stdexcept>
#include <string>
#include <vector>

#include <qrace_tuner.hpp>

#include "utils/testing.hpp"

/// The files a session is opened with, and what is refused of them.
inline std::vector<Test> document_tests() {
    using namespace qrace::tuner;
    return {
        {"each configuration reads its file, and what it writes", [] {
            const std::string device = DeviceConfig::from_file("device_config.toml").to_json();
            const std::string node = NodeConfig::from_file("node_config.toml").to_json();
            const std::string hardware = HardwareConfig::from_file("hardware.json").to_json();
            const std::string spi = SpiConfig::from_file("spi_config.toml").to_json();
            const std::string limits = Limits::from_file("limits.toml").to_json();

            require_equal(device, DeviceConfig::from_json(device).to_json());
            require_equal(node, NodeConfig::from_json(node).to_json());
            require_equal(hardware, HardwareConfig::from_json(hardware).to_json());
            require_equal(spi, SpiConfig::from_json(spi).to_json());
            require_equal(limits, Limits::from_json(limits).to_json());
        }},
        {"a configuration with a mistake is refused, saying what it is", [] {
            const Error error = require_throws<Error>([] { DeviceConfig::from_toml("[device]\nnme = 'chip'"); });

            require(error.kind() == ErrorKind::invalid_input, "the kind differs");
            require(std::string(error.what()).find("nme") != std::string::npos, error.what());
        }},
        {"a file whose name says no format is refused", [] {
            require_throws<std::invalid_argument>([] { DeviceConfig::from_file("device_config.txt"); });
        }},
        {"a file that is not there is refused", [] {
            require_throws<std::runtime_error>([] { DeviceConfig::from_file("missing.toml"); });
        }},
        {"a dataset that is not there is refused", [] {
            const Error error = require_throws<Error>([] { read_dataset("missing"); });

            require(error.kind() == ErrorKind::io, "the kind differs");
        }},
    };
}
