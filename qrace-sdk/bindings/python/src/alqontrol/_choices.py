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

"""The names that stand for the values of an enum of the library."""

import enum
from typing import Literal, TypeVar

Theme = Literal["light", "dark"]
Entanglement = Literal["reverse_linear", "linear", "circular", "full"]

Choice = TypeVar("Choice", bound=enum.Enum)


def find_choice(choices: type[Choice], name: str, parameter: str) -> Choice:
    """Gives the value of an enum that has a name, which is written with small letters."""
    for choice in choices:
        if choice.name.lower() == name:
            return choice
    known = ", ".join(repr(choice.name.lower()) for choice in choices)
    raise ValueError(f"`{parameter}` must be one of {known}, not {name!r}")
