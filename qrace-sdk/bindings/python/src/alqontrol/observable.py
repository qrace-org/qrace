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

"""What is asked of a state or of counts."""

from __future__ import annotations

from collections.abc import Iterable

from alqontrol._arguments import list_values
from alqontrol._held import Held
from alqontrol._layer import api


class SparsePauliOp(Held[api.SparsePauliOp]):
    """A sum of Pauli strings, each times a number.

    A string has a letter a qubit, `I`, `X`, `Y` or `Z`, and qubit 0 is the last.
    """

    def __init__(self, paulis: str | Iterable[str], coeffs: Iterable[float] | None = None) -> None:
        """Makes the sum of Pauli strings, or of one, each times its number, or 1 if none is given."""
        labels = [paulis] if isinstance(paulis, str) else list_values(paulis, "paulis")
        coefficients = [1.0] * len(labels) if coeffs is None else list_values(coeffs, "coeffs")
        self._handle = api.sparse_pauli_op_from_list(labels, coefficients)

    @classmethod
    def from_list(cls, terms: Iterable[tuple[str, float]]) -> SparsePauliOp:
        """Makes the sum of pairs of a Pauli string and its number: `[("ZZ", 1), ("XX", 0.5)]`."""
        pairs = list_values(terms, "terms")
        for pair in pairs:
            if isinstance(pair, str) or len(pair) != 2:
                raise ValueError(f"a term is a Pauli string and its number, not {pair!r}")
        return cls([label for label, _ in pairs], [coefficient for _, coefficient in pairs])

    def __reduce__(self) -> tuple[object, ...]:
        """Pickles the observable as its terms, for another process to have."""
        return type(self).from_list, (self.to_list(),)

    @property
    def num_qubits(self) -> int:
        """How many qubits the observable is on."""
        return api.sparse_pauli_op_num_qubits(self._handle)

    def to_list(self) -> list[tuple[str, float]]:
        """Lists the Pauli strings with their numbers, as `from_list` takes them."""
        count = api.sparse_pauli_op_get_term_count(self._handle)
        terms = [api.sparse_pauli_op_get_term(self._handle, index) for index in range(count)]
        return [(term.label or "", term.coefficient) for term in terms]
