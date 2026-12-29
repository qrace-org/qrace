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

// Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it
// reads are in crates/twin/twin/examples/data, and are looked for where it is run.

#include <algorithm>
#include <iostream>
#include <string>
#include <variant>

#include <qrace_control.hpp>
#include <qrace_control/twin.hpp>

const std::string program = R"(
    include "stdgates.inc";
    qubit[2] q;
    bit[2] c;
    reset q;
    h q[0];
    cx q[0], q[1];
    c = measure q;
)";

int main() {
    const auto device = qrace::control::DeviceConfig::from_file("device.json");
    const auto hardware = qrace::control::HardwareConfig::from_file("hardware.json");
    qrace::control::CompileOptions options;
    options.repetitions = 200;
    const auto compiled = qrace::control::compile(program, device, hardware, options);

    const auto chip = qrace::control::Chip::from_file("chip.toml");
    const auto wiring = qrace::control::Wiring::from_file("wiring.toml");
    qrace::control::TwinOptions twin_options;
    twin_options.seed = 7;
    const qrace::control::Twin twin(chip, wiring, twin_options);
    qrace::control::Cluster cluster(twin.cluster_address());
    for (const auto& [name, instructions] : compiled.clusters) {
        for (const auto& [bit, result] : cluster.run(instructions)) {
            if (const auto* bits = std::get_if<qrace::control::ThresholdedResult>(&result)) {
                const auto ones = std::count(bits->values.begin(), bits->values.end(), 1.0);
                std::cout << bit << " was 1 in " << ones << " of " << bits->repetitions << " runs\n";
            }
        }
    }
}
