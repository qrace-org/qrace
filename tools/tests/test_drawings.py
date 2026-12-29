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
"""Tests of the drawings, and of what is refused in one."""

import re
import subprocess
import sys
from pathlib import Path

import pytest

from drawing import Drawing, DrawingError

DRAWINGS = Path(__file__).resolve().parents[1] / "drawings"


def test_the_drawings_in_the_pages_are_those_written_here():
    result = subprocess.run([sys.executable, DRAWINGS, "--check"], check=False, capture_output=True, text=True)
    assert result.stdout == ""


@pytest.mark.parametrize(
    ("place", "words"),
    [
        ((10, 10, 40, 40), "These words are too wide"),
        ((60, 60, 100, 40), "On another"),
        ((250, 10, 100, 40), "Outside"),
    ],
)
def test_a_box_that_would_look_wrong_is_refused(place, words):
    drawing = Drawing("test", "A test", 300, 200)
    drawing.box(50, 50, 100, 40, "First")
    with pytest.raises(DrawingError):
        drawing.box(*place, words)


def test_a_drawing_is_one_block_of_html_with_its_title():
    drawing = Drawing("test", "Fish & chips", 300, 200)
    drawing.box(50, 50, 100, 40, "A < B")
    svg = drawing.to_svg()
    assert 'aria-label="Fish &amp; chips"' in svg
    assert "A &lt; B" in svg
    assert not re.search(r"\n\s*\n", svg)
