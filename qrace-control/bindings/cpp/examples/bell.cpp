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

// Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it
// reads are in crates/twin/twin/examples/data, and are looked for where it is run.

#include <algorithm>
#include <iostream>
#include <string>
#include <variant>

#include <rfqontrol.hpp>
#include <rfqontrol/twin.hpp>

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
    const auto device = rfqontrol::DeviceConfig::from_file("device.json");
    const auto hardware = rfqontrol::HardwareConfig::from_file("hardware.json");
    rfqontrol::CompileOptions options;
    options.repetitions = 200;
    const auto compiled = rfqontrol::compile(program, device, hardware, options);

    const auto chip = rfqontrol::Chip::from_file("chip.toml");
    const auto wiring = rfqontrol::Wiring::from_file("wiring.toml");
    rfqontrol::TwinOptions twin_options;
    twin_options.seed = 7;
    const rfqontrol::Twin twin(chip, wiring, twin_options);
    rfqontrol::Cluster cluster(twin.cluster_address());
    for (const auto& [name, instructions] : compiled.clusters) {
        for (const auto& [bit, result] : cluster.run(instructions)) {
            if (const auto* bits = std::get_if<rfqontrol::ThresholdedResult>(&result)) {
                const auto ones = std::count(bits->values.begin(), bits->values.end(), 1.0);
                std::cout << bit << " was 1 in " << ones << " of " << bits->repetitions << " runs\n";
            }
        }
    }
}
