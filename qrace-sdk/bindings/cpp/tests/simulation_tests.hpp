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

#include <atomic>
#include <cmath>
#include <complex>
#include <cstdint>
#include <limits>
#include <map>
#include <string>
#include <thread>
#include <type_traits>
#include <utility>
#include <vector>

#include <alqontrol.hpp>

#include "utils/circuits.hpp"
#include "utils/testing.hpp"

inline std::vector<Test> simulation_tests() {
    using namespace alqontrol;
    // Its state is expected to measure cos(a) * cos(b) of ZZ.
    static const std::string two_angles = "input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];";
    return {
        {"a Bell pair is measured alike, and a seed gives the same counts again", [] {
            const QuantumCircuit circuit = make_bell_pair();
            SimulationOptions options;
            options.shots = 1000;

            const SimulationResult result = simulate(circuit, options);
            options.seed = result.seed();
            const SimulationResult again = simulate(circuit, options);

            const Counts counts = result.get_counts();
            require_equal(2U, counts.size());
            require_equal(1000, counts.at("00") + counts.at("11"));
            require_equal(1000, result.shots());
            require(counts == again.get_counts(), "the counts differ");
        }},
        {"a simulation without options has 1024 shots", [] {
            require_equal(1024, simulate(make_bell_pair()).shots());
        }},
        {"any seed there is can be given", [] {
            const std::uint64_t seed = std::numeric_limits<std::uint64_t>::max();
            SimulationOptions options;
            options.seed = seed;

            require_equal(seed, simulate(make_bell_pair(), options).seed());
        }},
        {"noise is in what is counted", [] {
            QuantumCircuit circuit(1, 1);
            circuit.measure(0, 0);
            NoiseModel noise;
            noise.readout_0_as_1 = 1;
            SimulationOptions options;
            options.shots = 100;
            options.noise = noise;

            require(simulate(circuit, options).get_counts() == Counts{{"1", 100}}, "the counts differ");
        }},
        {"what a simulation refuses is an error that says why", [] {
            QuantumCircuit circuit(2, 2);
            circuit.t(0);
            circuit.t(1);
            circuit.measure({0, 1}, {0, 1});
            const auto refuse = [&](const SimulationOptions& options) {
                return require_throws<Error>([&] { simulate(circuit, options); });
            };
            SimulationOptions no_shots;
            no_shots.shots = 0;
            SimulationOptions too_noisy;
            too_noisy.noise = NoiseModel{2};
            SimulationOptions without_times;
            without_times.noise = NoiseModel{};
            without_times.noise->relaxation = Relaxation{};
            SimulationOptions few_qubits;
            few_qubits.max_qubits = 1;

            require_contains(refuse(no_shots).what(), "needs 1 shot or more");
            require_contains(refuse(too_noisy).what(), "from 0 to 1, and not 2");
            require(refuse(without_times).kind() == ErrorKind::invalid_input, "times of 0 are taken");
            require(refuse(few_qubits).kind() == ErrorKind::unsupported, "the kind differs");
        }},
        {"a state gives its amplitudes and probabilities", [] {
            QuantumCircuit circuit(2);
            circuit.x(0);

            const Statevector state = get_statevector(circuit);

            require_equal(2, state.num_qubits());
            require(state.amplitudes() == std::vector<std::complex<double>>{0, 1, 0, 0}, "the amplitudes differ");
            require_equal(std::complex<double>(1), state.amplitude(1));
            require(state.probabilities() == std::vector<double>{0, 1, 0, 0}, "the probabilities differ");
            require(state.probabilities_dict() == std::map<std::string, double>{{"01", 1}}, "the values differ");
            const auto refusal = require_throws<Error>([&] { state.amplitude(4); });
            require_contains(refusal.what(), "there is no amplitude 4: the state has 4");
        }},
        {"a state goes on from a label and is measured", [] {
            QuantumCircuit circuit(2);
            circuit.cx(1, 0);
            const Statevector bell = Statevector::from_label("+0").evolve(circuit);

            const Counts counts = bell.sample_counts(1000, 7);
            const auto [value, after] = bell.measure({1}, 3);

            require_equal(2U, counts.size());
            require_equal(1000U, counts.at("00") + counts.at("11"));
            require(bell.sample_counts(1000, 7) == counts, "the same seed gives other counts");
            require_equal(1U, after.probabilities_dict().count(value + value));
            require_equal(value + value, after.measure().first);
            require_equal(2U, bell.probabilities_dict().size());
            const auto refusal = require_throws<Error>([] { Statevector::from_label("0x"); });
            require_contains(refusal.what(), "'0x' has 'x'");
        }},
        {"a state of many qubits gives numbers, and refuses a text for each value", [] {
            QuantumCircuit circuit(21);
            circuit.x(20);

            const Statevector state = get_statevector(circuit);

            const std::vector<double> probabilities = state.probabilities();
            require_equal(1U << 21, probabilities.size());
            require_equal(1.0, probabilities[1U << 20]);
            require_equal(std::complex<double>(1), state.amplitudes()[1U << 20]);
            const auto refusal = require_throws<Error>([&] { state.probabilities_dict(); });
            require(refusal.kind() == ErrorKind::unsupported, "the kind differs");
            require_contains(refusal.what(), "for 20 qubits at most, and the state has 21: use probabilities()");
        }},
        {"a state can be moved, and not copied", [] {
            require(!std::is_copy_constructible_v<Statevector>, "a state can be copied");
            Statevector state = get_statevector(QuantumCircuit(1));
            const Statevector moved = std::move(state);

            require_equal(1, moved.num_qubits());
            require_throws<Error>([&] { state.num_qubits(); });
        }},
        {"an observable is asked of a state and of counts", [] {
            QuantumCircuit circuit(2);
            circuit.h(0);
            circuit.cx(0, 1);
            const auto observable = SparsePauliOp::from_list({{"ZZ", 1}, {"XX", 0.5}});
            const auto parity = SparsePauliOp::from_list({{"ZZ", 1}});

            require_equal(2, observable.num_qubits());
            require(
                observable.to_list() == std::vector<std::pair<std::string, double>>{{"ZZ", 1}, {"XX", 0.5}},
                "the terms differ");
            require_near(1.5, get_statevector(circuit).expectation_value(observable));
            require_near(0.8, get_expectation_value_of_counts({{"00", 60}, {"01", 10}, {"11", 30}}, parity));
        }},
        {"an observable is copied and moved", [] {
            auto observable = SparsePauliOp::from_list({{"ZZ", 1}});
            const SparsePauliOp copy = observable;
            const SparsePauliOp moved = std::move(observable);

            require(copy.to_list() == moved.to_list(), "the copy differs");
            require_throws<Error>([&] { observable.num_qubits(); });
        }},
        {"a circuit of 500 qubits has an expectation value though no state", [] {
            QuantumCircuit circuit(500);
            circuit.h(0);
            for (int qubit = 0; qubit < 499; qubit++) {
                circuit.cx(qubit, qubit + 1);
            }

            const auto observable = SparsePauliOp::from_list({{std::string(500, 'X'), 1}});

            require_near(1, get_expectation_value(circuit, observable));
            require_throws<Error>([&] { get_statevector(circuit); });
        }},
        {"some gates and qubits have noise of their own", [] {
            QuantumCircuit circuit(2);
            circuit.x(0);
            circuit.x(1);
            circuit.cx(0, 1);
            circuit.measure_all();
            NoiseModel flip;
            flip.bit_flip = 1;
            NoiseModel pair;
            pair.depolarizing_pair = 1;
            SimulationOptions options;
            options.shots = 100;
            options.noise = NoiseModel{};

            options.noise->local = {LocalNoise{flip, "x", 0}};
            const SimulationResult flipped = simulate(circuit, options);
            options.noise->local.push_back(LocalNoise{pair, std::nullopt, {1, 0}});
            const SimulationResult mixed = simulate(circuit, options);

            require_equal(100, flipped.get_counts().at("10"));
            require_equal(std::size_t{4}, mixed.get_counts().size());
        }},
        {"an observable is estimated on noisy qubits", [] {
            QuantumCircuit circuit(1);
            circuit.h(0);
            NoiseModel noise;
            noise.phase_flip = 1;
            SimulationOptions options;
            options.shots = 10;
            options.noise = noise;

            require_near(-1, estimate_expectation_value(circuit, SparsePauliOp::from_list({{"X", 1}}), options));
        }},
        {"a gradient has a number a parameter, in the order of the circuit", [] {
            const auto circuit = QuantumCircuit::from_qasm(two_angles);
            const auto energy = SparsePauliOp::from_list({{"ZZ", 2}});

            const std::vector<double> gradient = get_gradient(circuit, {{"b", 0.3}, {"a", 0.7}}, energy);

            require_equal(2U, gradient.size());
            require_near(-2 * std::sin(0.7) * std::cos(0.3), gradient[0]);
            require_near(-2 * std::cos(0.7) * std::sin(0.3), gradient[1]);
            const auto refusal = require_throws<Error>([&] { get_gradient(circuit, {{"a", 0.7}}, energy); });
            require(refusal.kind() == ErrorKind::invalid_input, "the kind differs");
        }},
        {"several threads read one circuit and one state", [] {
            const QuantumCircuit circuit = make_bell_pair();
            const Statevector state = get_statevector(qft(10));
            SimulationOptions options;
            options.seed = 7;
            const Counts counts = simulate(circuit, options).get_counts();
            std::atomic<int> differing = 0;
            const auto read = [&] {
                for (int round = 0; round < 20; round++) {
                    differing += simulate(circuit, options).get_counts() == counts ? 0 : 1;
                    differing += circuit.num_qubits() == 2 ? 0 : 1;
                    differing += state.probabilities().size() == 1024 ? 0 : 1;
                }
            };

            std::vector<std::thread> threads;
            for (int thread = 0; thread < 3; thread++) {
                threads.emplace_back(read);
            }
            for (std::thread& thread : threads) {
                thread.join();
            }

            require_equal(0, differing.load());
        }},
        {"an error is read on the thread that failed", [] {
            std::atomic<int> misplaced = 0;
            const auto parse = [&](const std::string& program, std::uint32_t line) {
                for (int round = 0; round < 200; round++) {
                    const auto error = require_throws<Error>([&] { QuantumCircuit::from_qasm(program); });
                    misplaced += error.line() == line ? 0 : 1;
                }
            };

            std::thread first(parse, "¤", 1);
            std::thread second(parse, "qubit q;\n\n  ¤", 3);
            first.join();
            second.join();

            require_equal(0, misplaced.load());
        }},
    };
}
