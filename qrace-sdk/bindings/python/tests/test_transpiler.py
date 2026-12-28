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

import pytest
from utils.circuits import make_bell_pair

import alqontrol
from alqontrol import AlqontrolError, QuantumCircuit, Target

LINE = Target(3, [(0, 1), (1, 2)], ["rx", "ry", "rz", "cz"])


def test_a_target_says_what_it_is():
    assert LINE.qubits == [0, 1, 2]
    assert LINE.coupling_map == [(0, 1), (1, 2)]


def test_a_circuit_is_fitted_and_measures_what_it_did():
    circuit = QuantumCircuit(3).h(0).cx(0, 1).cx(0, 2).measure_all()

    fitted = alqontrol.transpile(circuit, LINE)

    assert list(alqontrol.simulate(fitted.circuit).get_counts()) == ["000", "111"]
    assert set(fitted.circuit.count_ops()) <= {"rx", "ry", "rz", "cz", "measure", "reset", "barrier"}
    assert sorted(fitted.final_layout) == [0, 1, 2]


def test_a_circuit_starts_on_the_qubits_it_is_told_to_and_without_a_reset():
    circuit = QuantumCircuit(2).cz(0, 1)

    fitted = alqontrol.transpile(circuit, LINE, initial_layout=range(1, 3), should_reset_qubits=False)

    assert fitted.initial_layout == [1, 2]
    assert fitted.circuit.count_ops() == {"cz": 1}


def test_a_level_there_is_not_is_refused():
    with pytest.raises(AlqontrolError):
        alqontrol.transpile(make_bell_pair(), LINE, optimization_level=4)
    with pytest.raises(OverflowError):
        alqontrol.transpile(make_bell_pair(), LINE, optimization_level=256)
