# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

import re

import pytest
from utils.circuits import make_bell_pair

import qrace
from qrace import QuantumCircuit

COUNTS = {"00": 60, "11": 40}


def test_a_circuit_is_drawn_as_text():
    circuit = make_bell_pair()

    assert "q_0: ┤ H ├──■──┤M├───\n" in circuit.draw()
    assert str(circuit) == circuit.draw()


def test_a_long_circuit_is_folded_or_not():
    circuit = QuantumCircuit(1)
    for _ in range(40):
        circuit.h(0)

    assert max(len(line) for line in circuit.draw(fold=40).splitlines()) <= 40
    assert len(circuit.draw("text", fold=-1).rstrip().splitlines()) == 3


def test_a_circuit_is_drawn_as_svg_in_a_size_and_for_a_page():
    circuit = make_bell_pair()

    svg = circuit.draw("svg")

    assert svg.startswith("<svg ")
    assert circuit.draw("svg", theme="dark") != svg
    assert get_width(circuit.draw("svg", scale=2)) == 2 * get_width(svg)


def test_a_notebook_shows_a_circuit_as_svg():
    circuit = make_bell_pair()

    assert circuit._repr_svg_() == circuit.draw("svg")


def test_a_circuit_is_drawn_as_latex_in_rows_of_as_many_columns_as_asked_for():
    circuit = make_bell_pair()

    latex = circuit.draw("latex")

    assert "\\documentclass" in latex
    assert circuit.draw("latex", fold=-1) == latex
    assert circuit.draw("latex", fold=2).count("\\begin{quantikz}") == 2


def test_counts_are_drawn_as_svg():
    svg = qrace.draw_histogram_svg(COUNTS)
    dark = qrace.draw_histogram_svg(COUNTS, scale=2, theme="dark")

    assert svg.startswith("<svg ")
    assert get_width(dark) == 2 * get_width(svg)


def test_runs_are_drawn_side_by_side():
    noisy = {"00": 50, "01": 20, "11": 30}

    svg = qrace.draw_histogram_of_runs_svg({"ideal": COUNTS, "noisy": noisy}, should_show_probabilities=True)

    assert "<title>noisy, 01: 0.200</title>" in svg
    with pytest.raises(qrace.QraceError, match="1 to 4 runs"):
        qrace.draw_histogram_of_runs_svg({})


def get_width(svg):
    return float(re.search(r'width="([0-9.]+)"', svg)[1])
