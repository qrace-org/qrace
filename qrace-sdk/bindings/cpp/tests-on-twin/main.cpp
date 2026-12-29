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

// A circuit gives the same counts simulated and on qrace-control's twin of a chip. It is run in the folder of that chip,
// examples/twin.

#include <algorithm>
#include <chrono>
#include <map>
#include <string>
#include <variant>
#include <vector>

#include <qrace.hpp>
#include <qrace_control.hpp>
#include <qrace_control/twin.hpp>

#include "../tests/utils/files.hpp"
#include "../tests/utils/testing.hpp"

constexpr int shots = 500;

/// The most shots that may differ: the gates and the readout are as good as a chip's.
constexpr int max_difference = shots / 10;

/// Fits a circuit to the chip, runs it there, and counts what it measured.
qrace::Counts run_on_twin(const qrace::QuantumCircuit& circuit) {
    const auto target = qrace::Target::from_device_config(read_file("device.json"));
    const qrace::QuantumCircuit fitted = qrace::transpile(circuit, target).circuit;

    const auto device = qrace::control::DeviceConfig::from_file("device.json");
    const auto hardware = qrace::control::HardwareConfig::from_file("hardware.json");
    qrace::control::CompileOptions options;
    options.repetitions = shots;
    const auto compiled = qrace::control::compile(fitted.to_qasm(), device, hardware, options);

    const auto chip = qrace::control::Chip::from_file("chip.toml");
    const auto wiring = qrace::control::Wiring::from_file("wiring.toml");
    qrace::control::TwinOptions twin_options;
    twin_options.seed = 7;
    const qrace::control::Twin twin(chip, wiring, twin_options);
    qrace::control::Cluster cluster(twin.cluster_address());
    std::map<std::string, std::vector<double>> measured;
    for (const auto& [bit, result] : cluster.run(compiled.clusters.at("cluster"), std::chrono::minutes(1))) {
        measured[bit] = std::get<qrace::control::ThresholdedResult>(result).values;
    }
    return qrace::get_counts_of_shots(fitted, measured);
}

/// Counts how many shots of one run would need another value for its counts to be the other's.
std::int64_t count_differing_shots(const qrace::Counts& counts, const qrace::Counts& others) {
    std::int64_t differing = 0;
    for (const auto& [bits, count] : counts) {
        const auto other = others.find(bits);
        differing += std::max<std::int64_t>(0, count - (other == others.end() ? 0 : other->second));
    }
    return differing;
}

int main() {
    std::vector<Test> tests;
    for (const std::string statements : {
             "h q[0]; cx q[0], q[1]; c = measure q;",
             "h q[0]; cx q[0], q[1]; h q; c = measure q;",
             "h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;",
             "h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];",
         }) {
        tests.push_back({"counted on the twin as simulated: " + statements, [statements] {
            const auto circuit = qrace::QuantumCircuit::from_qasm(
                "include \"stdgates.inc\"; qubit[2] q; bit[2] c; " + statements);
            qrace::SimulationOptions options;
            options.shots = shots;
            options.seed = 1;

            const qrace::Counts simulated = qrace::simulate(circuit, options).get_counts();
            const std::int64_t differing = count_differing_shots(simulated, run_on_twin(circuit));

            require(differing <= max_difference, std::to_string(differing) + " shots differ");
        }});
    }
    return run_tests(tests) == 0 ? 0 : 1;
}
