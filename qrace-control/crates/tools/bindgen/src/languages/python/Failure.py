# This code is part of rfqontrol.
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

"""The error of the layer."""

from __future__ import annotations

from .enums import __STATUS__


class Failure(Exception):
    """A call to the library that failed.

    `line` and `column` are where in a program's text it is at, from 1, or 0. `detail` is what a program is refused
    for, as JSON text, or None.
    """

    def __init__(self, status: __STATUS__, message: str, line: int, column: int, detail: str | None) -> None:
        super().__init__(status, message, line, column, detail)
        self.status = status
        self.message = message
        self.line = line
        self.column = column
        self.detail = detail

    def __str__(self) -> str:
        return self.message
