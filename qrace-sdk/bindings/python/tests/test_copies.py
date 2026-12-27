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

"""Copies of what the library keeps, in this process and for another."""

import copy
import pickle

import pytest
from utils.circuits import make_bell_pair

from alqontrol import QuantumCircuit, SparsePauliOp, Target, get_statevector, simulate


@pytest.mark.parametrize("make_copy", [copy.copy, copy.deepcopy])
def test_what_cannot_be_changed_is_its_own_copy(make_copy):
    target = Target(2, [(0, 1)], ["rz", "cz"])
    for held in (SparsePauliOp("ZZ"), target, get_statevector(QuantumCircuit(2).h(0))):
        assert make_copy(held) is held


def test_a_circuit_and_an_observable_are_pickled():
    circuit = QuantumCircuit.from_qasm('include "stdgates.inc"; input angle theta; qubit[2] q; bit c; rx(theta) q[1];')
    observable = SparsePauliOp.from_list([("ZZ", 1), ("XX", 0.5)])

    read_circuit, read_observable = pickle.loads(pickle.dumps((circuit, observable)))

    assert read_circuit.to_qasm() == circuit.to_qasm()
    assert read_circuit.parameters == ["theta"]
    assert read_observable.to_list() == observable.to_list()


def test_a_circuit_of_a_file_is_pickled_with_what_the_file_includes(tmp_path):
    (tmp_path / "gates.inc").write_text("gate flip a { U(pi, 0, pi) a; }")
    (tmp_path / "flip.qasm").write_text('include "gates.inc"; qubit q; bit c; flip q; c = measure q;')
    circuit = QuantumCircuit.from_qasm_file(tmp_path / "flip.qasm")

    read = pickle.loads(pickle.dumps(circuit))

    assert simulate(read, shots=10).get_counts() == {"1": 10}


def test_a_state_and_a_target_say_that_they_cannot_be_pickled():
    for held in (Target(2, [(0, 1)], ["rz", "cz"]), get_statevector(QuantumCircuit(1))):
        with pytest.raises(TypeError, match=f"a {type(held).__name__} cannot be pickled"):
            pickle.dumps(held)


def test_a_result_is_hashed_and_shown_without_its_counts():
    result = simulate(make_bell_pair(), shots=10, seed=1)

    assert hash(result) == hash(simulate(make_bell_pair(), shots=10, seed=1))
    assert repr(result) == "SimulationResult(shots=10, seed=1)"
