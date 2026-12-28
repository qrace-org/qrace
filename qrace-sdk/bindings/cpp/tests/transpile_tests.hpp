// This code is part of alqontrol.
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

#include <limits>
#include <map>
#include <string>
#include <utility>
#include <vector>

#include <alqontrol.hpp>

#include "utils/circuits.hpp"
#include "utils/testing.hpp"

/// Makes a device of three qubits in a row.
inline alqontrol::Target make_row() {
    return alqontrol::Target(3, {{0, 1}, {1, 2}}, {"rx", "ry", "rz", "cz"});
}

inline std::vector<Test> transpile_tests() {
    using namespace alqontrol;
    return {
        {"a fitted circuit has the gates of the target only, on qubits it couples", [] {
            QuantumCircuit circuit(3);
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.cx(0, 2);
            TranspileOptions options;
            options.should_reset_qubits = false;

            const FittedCircuit fitted = transpile(circuit, make_row(), options);

            for (const auto& [gate, count] : fitted.circuit.count_ops()) {
                require(gate == "rx" || gate == "ry" || gate == "rz" || gate == "cz", "the target has no " + gate);
            }
            const std::string program = fitted.circuit.to_qasm();
            require(program.find("cz $0, $2") == std::string::npos, "0 and 2 are not coupled");
            require(program.find("cz $2, $0") == std::string::npos, "2 and 0 are not coupled");
            const std::vector<double> probabilities = get_statevector(fitted.circuit).probabilities();
            require_near(0.5, probabilities[0]);
            require_near(0.5, probabilities[7]);
        }},
        {"a circuit is fitted from the qubits it is told, and reset unless told otherwise", [] {
            TranspileOptions options;
            options.initial_layout = {2, 1};
            options.optimization_level = 0;

            const FittedCircuit fitted = transpile(make_bell_pair(), make_row(), options);

            require(fitted.initial_layout == std::vector<int>{2, 1}, "the layout differs");
            require_equal(2, fitted.circuit.count_ops().at("reset"));
        }},
        {"a target gives its qubits and couplings, and so do its copies", [] {
            Target target = make_row();
            const Target copy = target;
            const Target moved = std::move(target);

            require(copy.qubits() == std::vector<int>{0, 1, 2}, "the qubits differ");
            require(copy.coupling_map() == std::vector<std::pair<int, int>>{{0, 1}, {1, 2}}, "the pairs differ");
            require(moved.coupling_map() == copy.coupling_map(), "the pairs of the copy differ");
            require_throws<Error>([&] { target.qubits(); });
        }},
        {"what the library refuses of a device is an error", [] {
            TranspileOptions options;
            options.initial_layout = {0, 0};

            require_throws<Error>([] { Target::from_device_config("{"); });
            require_throws<Error>([&] { transpile(make_bell_pair(), make_row(), options); });
        }},
        {"shots are counted under the keys of a simulation", [] {
            const Counts counts = get_counts_of_shots(make_bell_pair(), {{"c[0]", {0, 1, 1}}, {"c[1]", {0, 1, 0}}});

            require(counts == Counts{{"00", 1}, {"01", 1}, {"11", 1}}, "the counts differ");
        }},
        {"a value that is no bit is refused by the name of the bit", [] {
            const double none = std::numeric_limits<double>::quiet_NaN();

            const auto refusal = require_throws<Error>(
                [&] { get_counts_of_shots(make_bell_pair(), {{"c[0]", {none}}, {"c[1]", {0}}}); });

            require_contains(refusal.what(), "the bit 'c[0]' has the value NaN");
        }},
    };
}
