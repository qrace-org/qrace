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

import math

import pytest
from utils.circuits import get_probabilities

import alqontrol
from alqontrol import QuantumCircuit, SparsePauliOp


def test_a_phase_is_estimated():
    turn = QuantumCircuit(1).p(3 / 8 * 2 * math.pi, 0)
    start = QuantumCircuit(4).x(3)

    estimation = start.compose(alqontrol.phase_estimation(3, turn))

    assert get_probabilities(estimation) == {"1011": 1}


def test_a_search_finds_the_value_that_is_marked_from_either_start():
    start = QuantumCircuit(2).h(0).h(1)
    oracle = alqontrol.grover_oracle(["10"])

    assert alqontrol.optimal_num_iterations(1, 2) == 1
    for step in [alqontrol.grover_operator(oracle), alqontrol.grover_operator(oracle, start)]:
        assert get_probabilities(start.compose(step)) == {"10": 1}


@pytest.mark.parametrize("make_ansatz", [alqontrol.real_amplitudes, alqontrol.efficient_su2])
def test_an_ansatz_is_as_in_qiskit_unless_told_otherwise(make_ansatz):
    assert make_ansatz(3).to_qasm() == make_ansatz(3, "reverse_linear", 3).to_qasm()


def test_an_ansatz_is_made_for_a_cost():
    cost = SparsePauliOp.from_list([("IZZ", 1), ("ZZI", 1)])

    assert alqontrol.qaoa_ansatz(cost).parameters == ["beta_0", "gamma_0"]


def test_numbers_are_added_and_multiplied():
    # a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
    numbers = QuantumCircuit(4).x(0).x(1).x(3)

    total = QuantumCircuit(6).compose(numbers).compose(alqontrol.adder(2))
    product = QuantumCircuit(9).compose(numbers).compose(alqontrol.multiplier(2))

    assert get_probabilities(total) == {"010111": 1}
    assert get_probabilities(product) == {"001101011": 1}


def test_a_state_that_a_circuit_left_is_prepared_again():
    state = alqontrol.get_statevector(alqontrol.prepare_state([0.6, 0.8j]))

    amplitudes = alqontrol.get_statevector(alqontrol.prepare_state(state.amplitudes())).amplitudes()

    assert amplitudes == pytest.approx([0.6, 0.8j])
