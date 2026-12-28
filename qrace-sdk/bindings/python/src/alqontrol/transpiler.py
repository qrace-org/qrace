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

"""Fits a circuit to a device."""

from __future__ import annotations

import dataclasses
from collections.abc import Iterable

from alqontrol._arguments import list_values
from alqontrol._held import Held
from alqontrol._layer import api
from alqontrol.circuit import QuantumCircuit


class Target(Held[api.Target]):
    """A device, as a circuit is fitted to it: its qubits, its gates and which qubits are coupled."""

    def __init__(self, num_qubits: int, coupling_map: Iterable[tuple[int, int]], basis_gates: Iterable[str]) -> None:
        """Makes a device of qubits counted from 0: `Target(3, [(0, 1), (1, 2)], ["rx", "ry", "rz", "cz"])`.

        Args:
            num_qubits: how many qubits it has.
            coupling_map: the pairs of qubits a gate can be on, either way round.
            basis_gates: the gates of the device, by the names `stdgates.inc` has for them.
        """
        if isinstance(basis_gates, str):
            raise TypeError(f"`basis_gates` must be a list of names, not the one str {basis_gates!r}")
        couplings = [_make_coupling(pair) for pair in coupling_map]
        self._handle = api.target_new(num_qubits, couplings, list(basis_gates))

    @classmethod
    def from_device_config(cls, text: str) -> Target:
        """Makes the device a device configuration of rfqontrol describes, from the text of its JSON or YAML file.

        Qubits and couplings that are not calibrated are left out.
        """
        return cls._hold(api.target_from_device_config(text))

    @property
    def qubits(self) -> list[int]:
        """The numbers of its qubits. One may be missing, as that of a qubit out of use."""
        return api.target_get_qubits(self._handle)

    @property
    def coupling_map(self) -> list[tuple[int, int]]:
        """The pairs of qubits a gate can be on, either way round."""
        count = api.target_get_coupling_count(self._handle)
        couplings = [api.target_get_coupling(self._handle, index) for index in range(count)]
        return [(coupling.qubit1, coupling.qubit2) for coupling in couplings]


@dataclasses.dataclass(frozen=True)
class FittedCircuit:
    """A circuit fitted to a target."""

    # The circuit on the qubits of the target, which it names as hardware qubits: `$3`.
    circuit: QuantumCircuit
    # The qubit of the target that each qubit of the circuit starts on.
    initial_layout: list[int]
    # The one it is on at the end, which differs where qubits were swapped to meet.
    final_layout: list[int]


def transpile(
    circuit: QuantumCircuit,
    target: Target,
    *,
    optimization_level: int | None = None,
    initial_layout: Iterable[int] | None = None,
    should_reset_qubits: bool | None = None,
) -> FittedCircuit:
    """Fits a circuit to a device: gives one that does the same with the gates of the target, on qubits it couples.

    Args:
        circuit: what is fitted. It is not changed.
        target: the device.
        optimization_level: how much is done to make the circuit short, from 0 to 3: 2 if left out.
        initial_layout: the qubit of the target each qubit of the circuit starts on: chosen if left out.
        should_reset_qubits: whether the circuit starts by resetting the qubits it uses, as it does if left out. A
            device starts a shot with them as the last one left them.
    """
    options = api.transpile_options_new()
    if optimization_level is not None:
        api.transpile_options_set_optimization_level(options, optimization_level)
    if initial_layout is not None:
        api.transpile_options_set_initial_layout(options, list_values(initial_layout, "initial_layout"))
    if should_reset_qubits is not None:
        api.transpile_options_set_should_reset_qubits(options, should_reset_qubits)
    with circuit.copy() as copy:
        fitted = api.transpile(copy._handle, target._handle, options)
    return FittedCircuit(
        circuit=QuantumCircuit._hold(api.fitted_circuit_get_circuit(fitted)),
        initial_layout=api.fitted_circuit_get_initial_layout(fitted),
        final_layout=api.fitted_circuit_get_final_layout(fitted),
    )


def _make_coupling(pair: tuple[int, int]) -> api.Coupling:
    if isinstance(pair, (str, int)) or len(pair) != 2:
        raise ValueError(f"a coupling is a pair of qubits, not {pair!r}")
    return api.Coupling(qubit1=pair[0], qubit2=pair[1])
