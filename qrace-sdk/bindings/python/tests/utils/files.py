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

"""Finds the files of the repository that tests read."""

from pathlib import Path

ROOT = Path(__file__).parents[4]


def get_path(place: str) -> Path:
    """Gives the path of a file, by its place in the repository."""
    return ROOT / place


def read(place: str) -> str:
    """Reads the text of a file, by its place in the repository."""
    return get_path(place).read_text(encoding="utf-8")
