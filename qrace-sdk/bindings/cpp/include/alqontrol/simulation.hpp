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
#include <map>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include <alqontrol/circuit.hpp>
#include <alqontrol/counts.hpp>
#include <alqontrol/generated/alqontrol/api.hpp>
#include <alqontrol/observable.hpp>
#include <alqontrol/statevector.hpp>
#include <alqontrol/whole_number.hpp>

namespace alqontrol {

/// How a qubit loses its state as time passes, in seconds.
struct Relaxation {
    /// How long a qubit at 1 takes to fall to 0. It is above 0.
    double t1 = 0;
    /// How long the phase between 0 and 1 takes to fade: above 0, and at most twice `t1`.
    double t2 = 0;
    /// How long a gate lasts.
    double gate_seconds = 0;
};

struct LocalNoise;

/// What goes wrong with the qubits, and how often. A chance is from 0 to 1.
struct NoiseModel {
    /// The chance that a gate flips a qubit it is on: an X after it.
    double bit_flip = 0;
    /// The chance that a gate flips the phase of a qubit it is on: a Z after it.
    double phase_flip = 0;
    /// The chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
    double depolarizing = 0;
    /// The same chance for a gate on two qubits or more, for each of its qubits.
    double depolarizing_two_qubit = 0;
    /// The chance that a gate on two qubits is followed by an error on the pair, each of the 15 as likely.
    double depolarizing_pair = 0;
    /// The chance that a qubit at 0 is read as 1.
    double readout_0_as_1 = 0;
    /// The chance that a qubit at 1 is read as 0.
    double readout_1_as_0 = 0;
    /// How a qubit loses its state as time passes: it does not if left out.
    std::optional<Relaxation> relaxation{};
    /// The gates and qubits with noise of their own. Of several that fit, the last counts.
    std::vector<LocalNoise> local{};
};

/// The noise of some gates or qubits, in place of that of the model it is in.
struct LocalNoise {
    /// What goes wrong with them. It has no `local` of its own.
    NoiseModel noise{};
    /// The name of the gates it is for, such as `cx`: every gate if left out, and qubits that wait or are read.
    std::optional<std::string> gate{};
    /// None for every qubit, one for that qubit, and several for the gates on exactly those.
    WholeNumbers qubits = std::vector<int>{};
};

/// How a circuit is simulated.
struct SimulationOptions {
    /// How many times the circuit is run: 1024 if left out.
    std::optional<WholeNumber> shots{};
    /// What the random numbers start from: the same seed gives the same counts.
    std::optional<WholeNumber> seed{};
    /// The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out, whose
    /// state takes 4 GiB.
    std::optional<WholeNumber> max_qubits{};
    /// How noisy the qubits are. Without it, gates and measurements are exact.
    std::optional<NoiseModel> noise{};
};

/// What a simulation measured.
class SimulationResult {
public:
    /// Copies a result of the generated layer. A program has no use for it.
    explicit SimulationResult(const generated::SimulationResult& handle)
        : counts_(detail::read_counts(generated::simulation_result_get_counts(handle))),
          shots_(static_cast<std::int64_t>(generated::simulation_result_get_shots(handle))),
          seed_(generated::simulation_result_get_seed(handle)) {}

    /// Gives how many shots measured each value of the bits.
    // A copy, so that a loop over `simulate(circuit).get_counts()` does not outlive what it reads.
    Counts get_counts() const {
        return counts_;
    }

    /// Gives how many times the circuit was run.
    std::int64_t shots() const {
        return shots_;
    }

    /// Gives what the random numbers started from: given again, it gives the same counts again.
    std::uint64_t seed() const {
        return seed_;
    }

private:
    Counts counts_;
    std::int64_t shots_;
    std::uint64_t seed_;
};

namespace detail {

/// Copies a noise model into the library.
inline generated::NoiseModel write_noise(const NoiseModel& noise) {
    generated::NoiseModel handle = generated::noise_model_new();
    generated::noise_model_set_bit_flip(handle, noise.bit_flip);
    generated::noise_model_set_phase_flip(handle, noise.phase_flip);
    generated::noise_model_set_depolarizing(handle, noise.depolarizing);
    generated::noise_model_set_depolarizing_two_qubit(handle, noise.depolarizing_two_qubit);
    generated::noise_model_set_depolarizing_pair(handle, noise.depolarizing_pair);
    generated::noise_model_set_readout_0_as_1(handle, noise.readout_0_as_1);
    generated::noise_model_set_readout_1_as_0(handle, noise.readout_1_as_0);
    if (noise.relaxation) {
        const Relaxation& times = *noise.relaxation;
        generated::noise_model_set_relaxation(handle, times.t1, times.t2, times.gate_seconds);
    }
    for (const LocalNoise& local : noise.local) {
        const auto qubits = local.qubits.get_unsigned("a qubit with noise");
        generated::noise_model_add_local(handle, local.gate, qubits, write_noise(local.noise));
    }
    return handle;
}

/// Copies options into the library.
inline generated::SimulationOptions write_options(const SimulationOptions& options) {
    generated::SimulationOptions handle = generated::simulation_options_new();
    if (options.shots) {
        generated::simulation_options_set_shots(handle, options.shots->get_unsigned("shots"));
    }
    if (options.seed) {
        generated::simulation_options_set_seed(handle, options.seed->get_unsigned("seed"));
    }
    if (options.max_qubits) {
        generated::simulation_options_set_max_qubits(handle, options.max_qubits->get_unsigned("max_qubits"));
    }
    if (options.noise) {
        generated::simulation_options_set_noise(handle, write_noise(*options.noise));
    }
    return handle;
}

}  // namespace detail

/// Runs a circuit shot by shot, with the noise of the options if they have any, and counts what its bits
/// measured. It may take long, and cannot be stopped.
inline SimulationResult simulate(const QuantumCircuit& circuit, const SimulationOptions& options = {}) {
    return SimulationResult(generated::simulate(circuit.handle(), detail::write_options(options)));
}

/// Gives the state a circuit leaves that neither measures nor resets a qubit it has used. The circuit has 28
/// qubits at most.
inline Statevector get_statevector(const QuantumCircuit& circuit) {
    return Statevector(generated::get_statevector(circuit.handle()));
}

/// Gives what an observable is expected to measure of the state a circuit leaves: its mean over many shots. A
/// circuit of Clifford gates alone may have up to 10,000 qubits, and any other 28.
inline double get_expectation_value(const QuantumCircuit& circuit, const SparsePauliOp& observable) {
    return generated::get_expectation_value(circuit.handle(), observable.handle());
}

/// Gives what an observable is expected to measure on the noisy qubits of the options: the mean of what the state of
/// each shot is expected to, which is as close as the shots are many. The circuit may measure and reset as it goes,
/// and what it leaves is then the state after that.
inline double estimate_expectation_value(
    const QuantumCircuit& circuit,
    const SparsePauliOp& observable,
    const SimulationOptions& options = {}
) {
    return generated::estimate_expectation_value(
        circuit.handle(), observable.handle(), detail::write_options(options));
}

/// Gives how fast the expected value of an observable grows with each parameter of a circuit: a number a
/// parameter, in the order of `circuit.parameters()`. Every parameter is given a value.
inline std::vector<double> get_gradient(
    const QuantumCircuit& circuit,
    const std::map<std::string, double>& values,
    const SparsePauliOp& observable
) {
    const auto [names, numbers] = detail::split_values(values);
    return generated::gradient_get_values(
        generated::get_gradient(circuit.handle(), names, numbers, observable.handle()));
}

}  // namespace alqontrol
