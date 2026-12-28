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

"""The state that a circuit leaves."""

from __future__ import annotations

import array
from collections.abc import Iterable

from alqontrol._arguments import list_values
from alqontrol._held import Held
from alqontrol._layer import api
from alqontrol.circuit import QuantumCircuit, read_counts
from alqontrol.errors import AlqontrolError, ErrorKind
from alqontrol.observable import SparsePauliOp

# The most qubits a state may have for a list of an object for each value: about a million.
MAX_LISTED_QUBITS = 20


class Statevector(Held[api.Statevector]):
    """The state of some qubits, which `get_statevector` gives."""

    @classmethod
    def from_label(cls, label: str) -> Statevector:
        """Makes a state with a letter a qubit, qubit 0 last.

        A letter is `0`, `1`, `+` for `h` of a 0, `-` for `h` of a 1, or `r` or `l` for those with an `s` after the `h`.
        """
        return cls._hold(api.statevector_from_label(label))

    @property
    def num_qubits(self) -> int:
        """How many qubits the state is of."""
        return api.statevector_num_qubits(self._handle)

    def amplitudes(self) -> list[complex]:
        """Lists the amplitude of each value of the qubits, for a state of 20 qubits at most.

        It is at the index the value is as a number: bit q of the index is qubit q.
        """
        self._check_is_listed("amplitudes")
        return [complex(amplitude.re, amplitude.im) for amplitude in api.statevector_get_amplitudes(self._handle)]

    def amplitude(self, index: int) -> complex:
        """Gives one amplitude: the one at an index of `amplitudes`, for a state of any size."""
        amplitude = api.statevector_get_amplitude(self._handle, index)
        return complex(amplitude.re, amplitude.im)

    def probabilities(self) -> array.array[float]:
        """Gives how likely each value of the qubits is to be measured, at the index its amplitude has.

        The numbers are in an array of 8 bytes each, as there may be many millions. `numpy.asarray` takes it as it is.
        """
        return api.statevector_get_probabilities(self._handle)

    def probabilities_dict(self) -> dict[str, float]:
        """Gives how likely each value of the qubits is to be measured, by the value as a key of counts writes it.

        A value that is never measured is left out. It is for a state of 20 qubits at most.
        """
        self._check_is_listed("probabilities_dict")
        likely = enumerate(self.probabilities())
        return {f"{index:0{self.num_qubits}b}": probability for index, probability in likely if probability > 0}

    def expectation_value(self, observable: SparsePauliOp) -> float:
        """Gives what the state is expected to measure of an observable: its mean over many shots."""
        return api.statevector_expectation_value(self._handle, observable._handle)

    def evolve(self, circuit: QuantumCircuit) -> Statevector:
        """Gives the state that a circuit leaves of this one, which stays as it is.

        The circuit is on as many qubits, and neither measures nor resets one.
        """
        with circuit.copy() as copy:
            return Statevector._hold(api.statevector_evolve(self._handle, copy._handle))

    def sample_counts(self, shots: int, *, seed: int | None = None) -> dict[str, int]:
        """Measures every qubit of `shots` copies of the state, and counts what they were.

        The same seed gives the same counts.
        """
        return read_counts(api.statevector_sample_counts(self._handle, shots, seed))

    def measure(self, qubits: Iterable[int] = (), *, seed: int | None = None) -> tuple[str, Statevector]:
        """Measures some qubits, or every one if none is named, and gives what they were and the state after that.

        This state stays as it is. The value is written as a key of counts is: the first of `qubits` last.
        """
        with api.statevector_measure(self._handle, list_values(qubits, "qubits"), seed) as measured:
            value = api.measured_state_get_value(measured)
            return value, Statevector._hold(api.measured_state_get_statevector(measured))

    def _check_is_listed(self, method: str) -> None:
        if self.num_qubits > MAX_LISTED_QUBITS:
            raise AlqontrolError(
                ErrorKind.UNSUPPORTED,
                f"unsupported: {method} is for {MAX_LISTED_QUBITS} qubits at most, and the state has "
                f"{self.num_qubits}: use probabilities, or amplitude(index) for one",
            )
