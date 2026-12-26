# This code is part of rfqontrol-tuner.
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

"""Where the test chips and the recorded datasets are."""

from __future__ import annotations

from pathlib import Path

REPOSITORY = Path(__file__).resolve().parents[4]
CHIP = REPOSITORY / "crates/tuner/tests/chips/two_transmons"
DATA = REPOSITORY / "crates/tuner/tests/data"


def read(name: str) -> str:
    """The text of a file of the two-transmon test chip."""
    return (CHIP / name).read_text()
