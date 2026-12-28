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

"""How often each value of the bits was measured, as a dict: `{"00": 506, "11": 494}`."""

from __future__ import annotations

from collections.abc import Iterable, Mapping

from alqontrol._arguments import check_type, list_items, list_values
from alqontrol._choices import Theme, find_choice
from alqontrol._layer import api
from alqontrol.circuit import QuantumCircuit, read_counts
from alqontrol.observable import SparsePauliOp


def get_counts_of_shots(circuit: QuantumCircuit, measured: Mapping[str, Iterable[float]]) -> dict[str, int]:
    """Counts what the bits of a circuit were at the end of each shot, where a device ran it.

    Args:
        circuit: the one that ran, as `transpile` gave it.
        measured: what each bit was measured as, by its name, `c[0]`: a 0 or a 1 for every measurement into it, shot
            by shot, as rfqontrol gives it.
    """
    check_type(measured, Mapping, "measured")
    bits = api.measured_bits_new()
    for name, values in measured.items():
        api.measured_bits_set(bits, name, list_values(values, name))
    return read_counts(api.get_counts_of_shots(circuit._handle, bits))


def get_expectation_value_of_counts(counts: Mapping[str, int], observable: SparsePauliOp) -> float:
    """Gives the mean of an observable over the shots that were counted.

    The observable is of `I` and `Z` only: a count says nothing of an X or a Y.
    """
    return api.get_expectation_value_of_counts(_write_counts(counts), observable._handle)


def draw_histogram_svg(counts: Mapping[str, int], *, scale: float | None = None, theme: Theme | None = None) -> str:
    """Draws counts as the text of an SVG chart: a bar for each key, as high as its count.

    Args:
        counts: those of a simulation, or any others.
        scale: how many times its own size the chart is shown at.
        theme: the page it is for, `light` or `dark`.
    """
    options = api.histogram_options_new()
    if scale is not None:
        api.histogram_options_set_scale(options, scale)
    if theme is not None:
        api.histogram_options_set_theme(options, find_choice(api.Theme, theme, "theme"))
    return api.draw_histogram_svg(_write_counts(counts), options)


def _write_counts(counts: Mapping[str, int]) -> api.Counts:
    return api.counts_from_list(*list_items(counts, "counts"))
