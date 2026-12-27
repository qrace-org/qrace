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

"""Circuits that several tests start from, and what tests ask of one."""

from alqontrol import QuantumCircuit, get_statevector


def make_bell_pair() -> QuantumCircuit:
    """Makes a circuit that measures two entangled qubits."""
    return QuantumCircuit(2, 2).h(0).cx(0, 1).measure([0, 1], [0, 1])


def get_probabilities(circuit: QuantumCircuit) -> dict[str, float]:
    """Gives the values that the qubits of a circuit may have, each with how likely it is."""
    likely = get_statevector(circuit).probabilities_dict()
    return {value: round(probability, 9) for value, probability in likely.items() if probability > 1e-9}
