// This code is part of rfqontrol.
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

#include <rfqontrol.hpp>
#include <rfqontrol/twin.hpp>

/// A chip of two transmons, with what goes with it.
namespace two_qubits {

/// Puts a qubit in 1 and reads it.
inline const std::string one = R"(
    OPENQASM 3;
    include "stdgates.inc";
    qubit q;
    bit c;
    reset q;
    x q;
    c = measure q;
)";

inline std::string get_path(const std::string& file) {
    const std::string this_file = __FILE__;
    const std::string folder = this_file.substr(0, this_file.rfind('/'));
    return folder + "/../../../../crates/twin/twin/examples/data/" + file;
}

inline rfqontrol::CompiledInstructions compile(
    const std::string& program,
    const rfqontrol::CompileOptions& options = {}
) {
    const auto device = rfqontrol::DeviceConfig::from_file(get_path("device.json"));
    const auto hardware = rfqontrol::HardwareConfig::from_file(get_path("hardware.json"));
    return rfqontrol::compile(program, device, hardware, options);
}

inline rfqontrol::Twin start_twin(const rfqontrol::TwinOptions& options = {}) {
    const auto chip = rfqontrol::Chip::from_file(get_path("chip.toml"));
    const auto wiring = rfqontrol::Wiring::from_file(get_path("wiring.toml"));
    return rfqontrol::Twin(chip, wiring, options);
}

}  // namespace two_qubits
