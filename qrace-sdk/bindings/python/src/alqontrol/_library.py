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

"""Finds the shared library that comes with the package."""

import ctypes
import sys
from pathlib import Path


def open_library(name: str) -> ctypes.CDLL:
    """Opens a shared library by its name, without `lib` and its extension."""
    extension = "dylib" if sys.platform == "darwin" else "so"
    path = Path(__file__).parent / "_native" / f"lib{name}.{extension}"
    if not path.exists():
        raise ImportError(f"alqontrol has no library for this system: there is no {path}")
    return ctypes.CDLL(str(path))
