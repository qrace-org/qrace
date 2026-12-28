# This code is part of alqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Ready-made circuits."""

from __future__ import annotations

import numbers
from collections.abc import Iterable

from alqontrol._arguments import check_type, list_values
from alqontrol._choices import Entanglement, find_choice
from alqontrol._layer import api
from alqontrol.circuit import QuantumCircuit
from alqontrol.observable import SparsePauliOp


def qft(num_qubits: int) -> QuantumCircuit:
    """Makes the quantum Fourier transform. Its `inverse` undoes it."""
    return QuantumCircuit._hold(api.qft(num_qubits))


def phase_estimation(num_evaluation_qubits: int, unitary: QuantumCircuit) -> QuantumCircuit:
    """Makes the circuit that finds how far `unitary` turns the phase of a state.

    The first `num_evaluation_qubits` qubits are measured afterwards: the number they make, of 2 to the power of how
    many they are, is the part of a whole turn. The qubits of the unitary follow them.
    """
    return QuantumCircuit._hold(api.phase_estimation(num_evaluation_qubits, unitary._handle))


def grover_oracle(marked_states: Iterable[str]) -> QuantumCircuit:
    """Makes what marks the values a search looks for: `grover_oracle(["011"])`.

    Each is written as a key of counts is, qubit 0 last.
    """
    if isinstance(marked_states, str):
        raise TypeError(f"`marked_states` must be a list of values, not the one str {marked_states!r}")
    return QuantumCircuit._hold(api.grover_oracle(list(marked_states)))


def grover_operator(oracle: QuantumCircuit, state_preparation: QuantumCircuit | None = None) -> QuantumCircuit:
    """Makes one step of Grover's search.

    The search starts from what `state_preparation` makes of qubits at 0, or from every value alike if there is none.
    """
    preparation = None if state_preparation is None else state_preparation._handle
    return QuantumCircuit._hold(api.grover_operator(oracle._handle, preparation))


def optimal_num_iterations(num_solutions: int, num_qubits: int) -> int:
    """Works out how many steps of a search make a marked value most likely.

    `num_solutions` of the values of `num_qubits` qubits are marked, and the search starts from every value alike.
    """
    return api.optimal_num_iterations(num_solutions, num_qubits)


def real_amplitudes(num_qubits: int, entanglement: Entanglement = "reverse_linear", reps: int = 3) -> QuantumCircuit:
    """Makes an ansatz for VQE, of real amplitudes, with the parameters `theta_0` and on.

    It is `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry` again.

    Args:
        num_qubits: how many qubits it is on.
        entanglement: which qubits a layer ties together. `linear` is each with the next, and `reverse_linear` the
            same with the last pair first, which does what `full` does with fewer gates. `circular` is the last with
            the first, and then as `linear`, and `full` is each with every one after it.
        reps: how many layers of `cx` it has.
    """
    choice = find_choice(api.Entanglement, entanglement, "entanglement")
    return QuantumCircuit._hold(api.real_amplitudes(num_qubits, choice, reps))


def efficient_su2(num_qubits: int, entanglement: Entanglement = "reverse_linear", reps: int = 3) -> QuantumCircuit:
    """Makes an ansatz as `real_amplitudes` does, with an `rz` on each qubit after each layer of `ry`."""
    choice = find_choice(api.Entanglement, entanglement, "entanglement")
    return QuantumCircuit._hold(api.efficient_su2(num_qubits, choice, reps))


def qaoa_ansatz(cost_operator: SparsePauliOp, reps: int = 1) -> QuantumCircuit:
    """Makes the ansatz of QAOA for a cost to make the least.

    Its parameters are `beta_0` and on, and then `gamma_0` and on, `reps` of each.
    """
    return QuantumCircuit._hold(api.qaoa_ansatz(cost_operator._handle, reps))


def adder(num_state_qubits: int) -> QuantumCircuit:
    """Makes the sum of two numbers: `b` becomes `a + b`.

    The registers are `a` and `b`, of `num_state_qubits` each, `carry` and `helper`, of one each.
    """
    return QuantumCircuit._hold(api.adder(num_state_qubits))


def multiplier(num_state_qubits: int) -> QuantumCircuit:
    """Makes the product of two numbers: `product` becomes `a * b`.

    The registers are `a` and `b`, of `num_state_qubits` each, `product`, twice as long, and `helper`, of one.
    """
    return QuantumCircuit._hold(api.multiplier(num_state_qubits))


def prepare_state(amplitudes: Iterable[complex]) -> QuantumCircuit:
    """Makes a given state of qubits at 0: `prepare_state([0.6, 0.8j])`.

    It has an amplitude for each value of the qubits, as `Statevector.amplitudes` gives them.
    """
    given = list_values(amplitudes, "amplitudes")
    for amplitude in given:
        check_type(amplitude, numbers.Complex, "amplitudes")
    state = [api.Complex(re=amplitude.real, im=amplitude.imag) for amplitude in given]
    return QuantumCircuit._hold(api.prepare_state(state))
