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

/// Ready-made circuits: the parts that quantum algorithms are put together from.
#pragma once

#include <complex>
#include <string>
#include <vector>

#include <alqontrol/circuit.hpp>
#include <alqontrol/error.hpp>
#include <alqontrol/generated/alqontrol/api.hpp>
#include <alqontrol/observable.hpp>
#include <alqontrol/whole_number.hpp>

namespace alqontrol {

/// Which qubits a layer of an ansatz ties together: `Entanglement::reverse_linear`, each with the next and the
/// last pair first, `linear`, the first pair first, `circular`, the last with the first and then as `linear`,
/// or `full`, each with every one after it. `reverse_linear` does what `full` does, with fewer gates.
// It is no other name for the generated one, whose namespace the compiler would then look for `real_amplitudes`
// in too, and prefer the function of the C ABI there.
enum class Entanglement {
    reverse_linear = static_cast<int>(generated::Entanglement::reverse_linear),
    linear = static_cast<int>(generated::Entanglement::linear),
    circular = static_cast<int>(generated::Entanglement::circular),
    full = static_cast<int>(generated::Entanglement::full),
};

/// Makes the quantum Fourier transform. Its `inverse()` undoes it.
inline QuantumCircuit qft(WholeNumber num_qubits) {
    return QuantumCircuit(generated::qft(num_qubits.get_unsigned("num_qubits")));
}

/// Makes the circuit that finds how far `unitary` turns the phase of a state. The first
/// `num_evaluation_qubits` qubits are measured afterwards: the number they make, of 2 to the power of how many
/// they are, is the part of a whole turn. The qubits of the unitary follow them.
inline QuantumCircuit phase_estimation(WholeNumber num_evaluation_qubits, const QuantumCircuit& unitary) {
    return QuantumCircuit(generated::phase_estimation(
        num_evaluation_qubits.get_unsigned("num_evaluation_qubits"), unitary.handle()));
}

/// Makes what marks the values a search looks for, each written as a key of counts is, qubit 0 last:
/// `grover_oracle({"011"})`.
inline QuantumCircuit grover_oracle(const std::vector<std::string>& marked_states) {
    return QuantumCircuit(generated::grover_oracle({marked_states.begin(), marked_states.end()}));
}

/// Makes one step of Grover's search, which starts from every value alike.
inline QuantumCircuit grover_operator(const QuantumCircuit& oracle) {
    return QuantumCircuit(generated::grover_operator(oracle.handle(), nullptr));
}

/// Makes one step of Grover's search, which starts from what `state_preparation` makes of qubits at 0.
inline QuantumCircuit grover_operator(const QuantumCircuit& oracle, const QuantumCircuit& state_preparation) {
    if (!state_preparation.handle()) {
        // The library would take none for a search that starts from every value alike.
        throw Error("invalid input: state_preparation was moved from", ErrorKind::invalid_input);
    }
    return QuantumCircuit(generated::grover_operator(oracle.handle(), state_preparation.handle()));
}

/// Works out how many steps of a search make a marked value most likely, where `num_solutions` of the values of
/// `num_qubits` qubits are marked and the search starts from every value alike.
inline int optimal_num_iterations(WholeNumber num_solutions, WholeNumber num_qubits) {
    return static_cast<int>(generated::optimal_num_iterations(
        num_solutions.get_unsigned("num_solutions"), num_qubits.get_unsigned("num_qubits")));
}

/// Makes an ansatz for VQE, of real amplitudes: `ry` on each qubit, `reps` times followed by a layer of `cx`
/// and `ry` again. Its parameters are `theta_0` and on.
inline QuantumCircuit real_amplitudes(
    WholeNumber num_qubits,
    Entanglement entanglement = Entanglement::reverse_linear,
    WholeNumber reps = 3
) {
    return QuantumCircuit(generated::real_amplitudes(
        num_qubits.get_unsigned("num_qubits"),
        static_cast<generated::Entanglement>(entanglement),
        reps.get_unsigned("reps")));
}

/// Makes an ansatz as `real_amplitudes` does, with an `rz` on each qubit after each layer of `ry`.
inline QuantumCircuit efficient_su2(
    WholeNumber num_qubits,
    Entanglement entanglement = Entanglement::reverse_linear,
    WholeNumber reps = 3
) {
    return QuantumCircuit(generated::efficient_su2(
        num_qubits.get_unsigned("num_qubits"),
        static_cast<generated::Entanglement>(entanglement),
        reps.get_unsigned("reps")));
}

/// Makes the ansatz of QAOA for a cost to make the least. Its parameters are `beta_0` and on, and then
/// `gamma_0` and on, `reps` of each.
inline QuantumCircuit qaoa_ansatz(const SparsePauliOp& cost_operator, WholeNumber reps = 1) {
    return QuantumCircuit(generated::qaoa_ansatz(cost_operator.handle(), reps.get_unsigned("reps")));
}

/// Makes the sum of two numbers: `b` becomes `a + b`. The registers are `a` and `b`, of `num_state_qubits`
/// each, `carry` and `helper`, of one each.
inline QuantumCircuit adder(WholeNumber num_state_qubits) {
    return QuantumCircuit(generated::adder(num_state_qubits.get_unsigned("num_state_qubits")));
}

/// Makes the product of two numbers: `product` becomes `a * b`. The registers are `a` and `b`, of
/// `num_state_qubits` each, `product`, twice as long, and `helper`, of one.
inline QuantumCircuit multiplier(WholeNumber num_state_qubits) {
    return QuantumCircuit(generated::multiplier(num_state_qubits.get_unsigned("num_state_qubits")));
}

/// Makes a given state of qubits at 0: `prepare_state({0.6, {0, 0.8}})`. It has an amplitude for each value of
/// the qubits, as `Statevector::amplitudes` gives them.
inline QuantumCircuit prepare_state(const std::vector<std::complex<double>>& amplitudes) {
    std::vector<generated::Complex> state;
    state.reserve(amplitudes.size());
    for (const std::complex<double>& amplitude : amplitudes) {
        state.push_back({amplitude.real(), amplitude.imag()});
    }
    return QuantumCircuit(generated::prepare_state(state));
}

}  // namespace alqontrol
