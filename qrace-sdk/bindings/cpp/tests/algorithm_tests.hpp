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

#include <cmath>
#include <complex>
#include <functional>
#include <map>
#include <string>
#include <vector>

#include <alqontrol.hpp>

#include "utils/testing.hpp"

/// Checks how likely each value of the qubits of a circuit is, where every value that is not named never is.
inline void require_probabilities(
    const std::map<std::string, double>& expected,
    const alqontrol::QuantumCircuit& circuit
) {
    double named = 0;
    const std::map<std::string, double> probabilities = alqontrol::get_statevector(circuit).probabilities_dict();
    for (const auto& [bits, probability] : expected) {
        require(probabilities.count(bits) == 1, bits + " is never measured");
        require_near(probability, probabilities.at(bits));
        named += probability;
    }
    require_near(1, named);
}

inline std::vector<Test> algorithm_tests() {
    using namespace alqontrol;
    static const double pi = std::acos(-1.0);
    return {
        {"the Fourier transform of 0 has every value alike", [] {
            require_probabilities({{"00", 0.25}, {"01", 0.25}, {"10", 0.25}, {"11", 0.25}}, qft(2));
        }},
        {"a phase is estimated", [] {
            QuantumCircuit turn(1);
            turn.p(3.0 / 8 * 2 * pi, 0);
            QuantumCircuit start(4);
            start.x(3);

            require_probabilities({{"1011", 1}}, start.compose(phase_estimation(3, turn)));
        }},
        {"a search finds the value that is marked, from either start", [] {
            QuantumCircuit start(2);
            start.h(0);
            start.h(1);
            const QuantumCircuit oracle = grover_oracle({"10"});

            require_equal(1, optimal_num_iterations(1, 2));
            require_probabilities({{"10", 1}}, start.compose(grover_operator(oracle)));
            require_probabilities({{"10", 1}}, start.compose(grover_operator(oracle, start)));
        }},
        {"an ansatz has 3 layers and reverse linear ties unless told otherwise", [] {
            const QuantumCircuit real = real_amplitudes(3);
            const QuantumCircuit complex = efficient_su2(3);

            require_equal(real_amplitudes(3, Entanglement::reverse_linear, 3).to_qasm(), real.to_qasm());
            require_equal(12U, real.parameters().size());
            require_equal(efficient_su2(3, Entanglement::reverse_linear, 3).to_qasm(), complex.to_qasm());
            require_equal(24U, complex.parameters().size());
        }},
        {"an entanglement says which qubits a layer ties", [] {
            const auto require_ties = [](Entanglement entanglement, const std::string& first, int count) {
                const std::string program = real_amplitudes(4, entanglement, 1).to_qasm();
                require_equal(first, program.substr(program.find("cx "), first.size()));
                require_equal(count, count_parts(program, "cx "));
            };

            require_ties(Entanglement::reverse_linear, "cx q[2], q[3];", 3);
            require_ties(Entanglement::linear, "cx q[0], q[1];", 3);
            require_ties(Entanglement::circular, "cx q[3], q[0];", 4);
            require_ties(Entanglement::full, "cx q[0], q[1];", 6);
        }},
        {"a cost becomes an ansatz of one layer unless told otherwise", [] {
            const auto cost = SparsePauliOp::from_list({{"IZZ", 1}, {"ZZI", 1}});

            require(qaoa_ansatz(cost).parameters() == std::vector<std::string>{"beta_0", "gamma_0"}, "one differs");
            require(
                qaoa_ansatz(cost, 2).parameters()
                    == std::vector<std::string>{"beta_0", "beta_1", "gamma_0", "gamma_1"},
                "two differ");
        }},
        {"numbers are added and multiplied", [] {
            // a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
            QuantumCircuit numbers(4);
            numbers.x(0);
            numbers.x(1);
            numbers.x(3);

            require_probabilities({{"010111", 1}}, QuantumCircuit(6).compose(numbers).compose(adder(2)));
            require_probabilities({{"001101011", 1}}, QuantumCircuit(9).compose(numbers).compose(multiplier(2)));
        }},
        {"a state is prepared, and one that a circuit left is prepared again", [] {
            const Statevector state = get_statevector(prepare_state({0.6, {0, 0.8}}));

            const auto amplitudes = get_statevector(prepare_state(state.amplitudes())).amplitudes();

            require_equal(2U, amplitudes.size());
            require_near(0, std::abs(amplitudes[0] - 0.6));
            require_near(0, std::abs(amplitudes[1] - std::complex<double>(0, 0.8)));
        }},
        {"what cannot be part of a ready-made circuit is refused", [] {
            QuantumCircuit measured(1);
            measured.measure_all();
            const auto get_kind = [](const std::function<void()>& call) {
                return require_throws<Error>(call).kind();
            };

            require(get_kind([&] { phase_estimation(1, measured); }) == ErrorKind::invalid_input, "a measurement");
            require(get_kind([] { grover_oracle({"0", "00"}); }) == ErrorKind::invalid_input, "two lengths");
            require(get_kind([] { prepare_state({1, 1}); }) == ErrorKind::invalid_input, "too large a state");
            require(get_kind([] { adder(10'001); }) == ErrorKind::unsupported, "too many qubits");
        }},
    };
}
