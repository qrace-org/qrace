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

"""What is raised when the library refuses what it is asked."""

from __future__ import annotations

import enum
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from alqontrol._layer.enums import Status


class ErrorKind(enum.Enum):
    """What went wrong."""

    # A server could not be reached, or the connection broke.
    CONNECTION_ERROR = "connection error"
    # A server did not answer in time.
    TIMEOUT = "timeout"
    # A server or a quantum computer reported a failure of its own, such as a job that failed.
    BACKEND_ERROR = "backend error"
    INVALID_INPUT = "invalid input"
    UNSUPPORTED = "unsupported"
    # A fault of alqontrol's own.
    INTERNAL_ERROR = "internal error"


class AlqontrolError(Exception):
    """The library refused what it was asked.

    `line` and `column` are where in a program the mistake is, from 1, or None if it is in none.
    """

    def __init__(self, kind: ErrorKind, message: str, line: int | None = None, column: int | None = None) -> None:
        super().__init__(kind, message, line, column)
        self.kind = kind
        self.message = message
        self.line = line
        self.column = column

    def __str__(self) -> str:
        return self.message


def make_library_error(status: Status, message: str, line: int, column: int, _detail: str | None) -> AlqontrolError:
    """Makes the error of what the library says of a call that failed."""
    return AlqontrolError(ErrorKind[status.name], message, line or None, column or None)
