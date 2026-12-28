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

"""Runs circuits, exactly or with noise.

What may take long works on a copy of the circuit, which is used by one call at a time: another thread may go on with
the circuit meanwhile. Other threads of Python run during a call too.
"""

from __future__ import annotations

import dataclasses
from collections.abc import Mapping, Sequence

from alqontrol._arguments import check_type, list_items, list_values
from alqontrol._layer import api
from alqontrol.circuit import QuantumCircuit, read_counts
from alqontrol.observable import SparsePauliOp
from alqontrol.statevector import Statevector


@dataclasses.dataclass(frozen=True)
class Relaxation:
    """How a qubit loses its state as time passes, in seconds."""

    # How long a qubit at 1 takes to fall to 0.
    t1: float
    # How long its phase takes to fade: at most twice `t1`.
    t2: float
    # How long a gate takes.
    gate_seconds: float


@dataclasses.dataclass(frozen=True)
class NoiseModel:
    """What goes wrong with the qubits, and how often: each number is a chance from 0 to 1."""

    # That a gate flips a qubit it is on.
    bit_flip: float = 0
    # That a gate flips the phase of a qubit it is on.
    phase_flip: float = 0
    # That a gate on one qubit is followed by an X, a Y or a Z, each as likely.
    depolarizing: float = 0
    # The same for each qubit of a gate on more.
    depolarizing_two_qubit: float = 0
    # That a gate on two qubits is followed by an error on the pair, each of the 15 as likely.
    depolarizing_pair: float = 0
    # That a qubit at 0 is read as 1.
    readout_0_as_1: float = 0
    # That a qubit at 1 is read as 0.
    readout_1_as_0: float = 0
    # How a qubit loses its state as time passes, if it does.
    relaxation: Relaxation | None = None
    # The gates and qubits with noise of their own. Of several that fit, the last counts.
    local: Sequence[LocalNoise] = ()


@dataclasses.dataclass(frozen=True)
class LocalNoise:
    """The noise of some gates or qubits, in place of that of the model it is in."""

    # What goes wrong with them. It has no `local` of its own.
    noise: NoiseModel
    # The name of the gates it is for, such as `cx`: every gate if left out, and qubits that wait or are read.
    gate: str | None = None
    # None for every qubit, one for that qubit, and several for the gates on exactly those.
    qubits: Sequence[int] = ()


@dataclasses.dataclass(frozen=True)
class SimulationResult:
    """What a simulation measured."""

    # How many times the circuit was run.
    shots: int
    # What the random numbers started from: given again, it gives the same counts again.
    seed: int
    _counts: dict[str, int] = dataclasses.field(repr=False, hash=False)

    def get_counts(self) -> dict[str, int]:
        """Gives how many shots measured each value of the bits, in the order of the values.

        A key has a character a bit, the first bit last: a circuit that flips qubit 0 of two and measures both counts
        `01`.
        """
        return dict(self._counts)


def simulate(
    circuit: QuantumCircuit,
    *,
    shots: int | None = None,
    seed: int | None = None,
    max_qubits: int | None = None,
    noise: NoiseModel | None = None,
) -> SimulationResult:
    """Runs a circuit some times and counts what its bits were at the end of each.

    Args:
        circuit: what is run.
        shots: how many times it is run: 1024 if left out.
        seed: what the random numbers start from. The same one gives the same counts.
        max_qubits: the most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out,
            whose state takes 4 GiB.
        noise: what goes wrong with the qubits. Without it, gates and measurements are exact.
    """
    options = _write_options(shots, seed, max_qubits, noise)
    with circuit.copy() as copy:
        result = api.simulate(copy._handle, options)
    return SimulationResult(
        api.simulation_result_get_shots(result),
        api.simulation_result_get_seed(result),
        read_counts(api.simulation_result_get_counts(result)),
    )


def get_statevector(circuit: QuantumCircuit) -> Statevector:
    """Gives the state a circuit that neither measures nor resets leaves, with exact gates: 28 qubits at most."""
    with circuit.copy() as copy:
        return Statevector._hold(api.get_statevector(copy._handle))


def get_expectation_value(circuit: QuantumCircuit, observable: SparsePauliOp) -> float:
    """Works out what an observable is expected to measure of the state a circuit leaves: its mean over many shots.

    The circuit neither measures nor resets, and uses 28 qubits at most, or 10,000 if its gates are Clifford gates
    alone, as `h`, `s` and `cx` are.
    """
    with circuit.copy() as copy:
        return api.get_expectation_value(copy._handle, observable._handle)


def estimate_expectation_value(
    circuit: QuantumCircuit,
    observable: SparsePauliOp,
    *,
    shots: int | None = None,
    seed: int | None = None,
    max_qubits: int | None = None,
    noise: NoiseModel | None = None,
) -> float:
    """Works out what an observable measures on noisy qubits: the mean of what the state of each shot is expected to.

    It is as close as the shots are many. The circuit may measure and reset as it goes, and what it leaves is then the
    state after that.

    Args:
        circuit: what is run.
        observable: what is measured, on every qubit of the circuit.
        shots: how many times the circuit is run: 1024 if left out.
        seed: what the random numbers start from. The same one gives the same value.
        max_qubits: the most qubits a circuit may have, unless its gates are Clifford gates alone: 28 if left out.
        noise: what goes wrong with the qubits. Without it, gates and measurements are exact.
    """
    options = _write_options(shots, seed, max_qubits, noise)
    with circuit.copy() as copy:
        return api.estimate_expectation_value(copy._handle, observable._handle, options)


def get_gradient(circuit: QuantumCircuit, values: Mapping[str, float], observable: SparsePauliOp) -> list[float]:
    """Works out how fast the value of an observable grows with each parameter of a circuit, where they have `values`.

    It is a number a parameter, in the order of `circuit.parameters`. The circuit neither measures nor resets, and is
    run once forward and once back however many parameters it has.
    """
    names, numbers = list_items(values, "values")
    with circuit.copy() as copy:
        gradient = api.get_gradient(copy._handle, names, numbers, observable._handle)
    return api.gradient_get_values(gradient).tolist()


def _write_options(
    shots: int | None, seed: int | None, max_qubits: int | None, noise: NoiseModel | None
) -> api.SimulationOptions:
    options = api.simulation_options_new()
    if shots is not None:
        api.simulation_options_set_shots(options, shots)
    if seed is not None:
        api.simulation_options_set_seed(options, seed)
    if max_qubits is not None:
        api.simulation_options_set_max_qubits(options, max_qubits)
    if noise is not None:
        api.simulation_options_set_noise(options, _write_noise(noise))
    return options


def _write_noise(noise: NoiseModel) -> api.NoiseModel:
    check_type(noise, NoiseModel, "noise")
    model = api.noise_model_new()
    api.noise_model_set_bit_flip(model, noise.bit_flip)
    api.noise_model_set_phase_flip(model, noise.phase_flip)
    api.noise_model_set_depolarizing(model, noise.depolarizing)
    api.noise_model_set_depolarizing_two_qubit(model, noise.depolarizing_two_qubit)
    api.noise_model_set_depolarizing_pair(model, noise.depolarizing_pair)
    api.noise_model_set_readout_0_as_1(model, noise.readout_0_as_1)
    api.noise_model_set_readout_1_as_0(model, noise.readout_1_as_0)
    if noise.relaxation is not None:
        relaxation = noise.relaxation
        check_type(relaxation, Relaxation, "relaxation")
        api.noise_model_set_relaxation(model, relaxation.t1, relaxation.t2, relaxation.gate_seconds)
    for local in list_values(noise.local, "local"):
        check_type(local, LocalNoise, "local")
        qubits = list_values(local.qubits, "qubits")
        api.noise_model_add_local(model, local.gate, qubits, _write_noise(local.noise))
    return model
