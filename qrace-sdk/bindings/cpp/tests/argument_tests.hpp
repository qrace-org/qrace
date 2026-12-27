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

#include <cstdint>
#include <functional>
#include <limits>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>

#include <alqontrol.hpp>

#include "utils/circuits.hpp"
#include "utils/testing.hpp"

/// Checks that an argument is refused before the library is called, by a message that starts with its name.
inline void require_refused(const std::string& name, const std::function<void()>& call) {
    const std::string message = require_throws<std::invalid_argument>(call).what();
    require(message.compare(0, name.size() + 1, name + " ") == 0, "expected " + name + ", and got " + message);
}

inline std::vector<Test> argument_tests() {
    using namespace alqontrol;
    return {
        {"a number below 0 is refused by name", [] {
            QuantumCircuit circuit(2, 2);
            const Statevector state = get_statevector(QuantumCircuit(1));

            require_refused("num_qubits", [] { QuantumCircuit(-1); });
            require_refused("num_clbits", [] { QuantumCircuit(1, -1); });
            require_refused("size", [&] { circuit.add_quantum_register(-1, "a"); });
            require_refused("size", [&] { circuit.add_classical_register(-1, "a"); });
            require_refused("a qubit of 'h'", [&] { circuit.h(-1); });
            require_refused("a qubit of 'cx'", [&] { circuit.append("cx", {}, {0, -1}); });
            require_refused("a qubit to measure", [&] { circuit.measure(-1, 0); });
            require_refused("a bit to measure into", [&] { circuit.measure(0, -1); });
            require_refused("qubit", [&] { circuit.reset(-1); });
            require_refused("a qubit of a barrier", [&] { circuit.barrier({0, -1}); });
            require_refused("a qubit of a delay", [&] { circuit.delay(1, -1, "ns"); });
            require_refused("a qubit to compose on", [&] { circuit.compose(circuit, -1); });
            require_refused("a bit to compose on", [&] { circuit.compose(circuit, {0, 1}, -1); });
            require_refused("num_ctrl_qubits", [&] { circuit.control(-1); });
            require_refused("index", [&] { state.amplitude(-1); });
            require_refused("num_qubits", [] { Target(-1, {}, {}); });
            require_refused("a qubit of coupling_map", [] { Target(2, {{0, -1}}, {}); });
            require_refused("num_qubits", [] { qft(-1); });
            require_refused("num_evaluation_qubits", [&] { phase_estimation(-1, circuit); });
            require_refused("num_solutions", [] { optimal_num_iterations(-1, 2); });
            require_refused("reps", [] { real_amplitudes(2, Entanglement::full, -1); });
            require_refused("num_state_qubits", [] { adder(-1); });
            require_refused("num_state_qubits", [] { multiplier(-1); });
            require_refused("the count of '0'", [] { draw_histogram_svg({{"0", -1}}); });
            require_equal(0, circuit.size());
        }},
        {"an option out of range is refused by name", [] {
            const QuantumCircuit circuit = make_bell_pair();
            const Target target(2, {{0, 1}}, {"cz"});
            const auto simulate_with = [&](std::optional<WholeNumber> SimulationOptions::*option) {
                SimulationOptions options;
                options.*option = -1;
                simulate(circuit, options);
            };

            require_refused("shots", [&] { simulate_with(&SimulationOptions::shots); });
            require_refused("seed", [&] { simulate_with(&SimulationOptions::seed); });
            require_refused("max_qubits", [&] { simulate_with(&SimulationOptions::max_qubits); });
            for (const int level : {-1, 4, 256}) {
                TranspileOptions options;
                options.optimization_level = level;
                require_refused("optimization_level", [&] { transpile(circuit, target, options); });
            }
            TranspileOptions options;
            options.initial_layout = {0, -1};
            require_refused("a qubit of initial_layout", [&] { transpile(circuit, target, options); });
            require_throws<Error>([&] { circuit.draw({-2}); });
            require_throws<Error>([&] { circuit.draw_latex({-2}); });
        }},
        {"a number too large for the library is refused, and not cut", [] {
            const QuantumCircuit circuit(1);

            require_refused("fold", [&] { circuit.draw({std::int64_t{1} << 32}); });
            require_refused("exponent", [&] { circuit.power(std::numeric_limits<std::int64_t>::min()); });
            require_refused("exponent", [&] { circuit.power(std::numeric_limits<std::uint64_t>::max()); });
            require_throws<Error>([] { QuantumCircuit{std::numeric_limits<std::uint64_t>::max()}; });
        }},
        {"a value no enum has is refused", [] {
            require_throws<std::invalid_argument>([] { efficient_su2(2, static_cast<Entanglement>(4)); });
            require_throws<std::invalid_argument>([] {
                QuantumCircuit(1).draw_svg({std::nullopt, 1, static_cast<Theme>(5)});
            });
        }},
        {"a text with a zero byte in it is refused", [] {
            require_throws<std::invalid_argument>([] { format_qasm(std::string("qubit q;\0 h q;", 14)); });
        }},
    };
}
