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

"""Refuses what Python can go through but that would say something else than was meant."""

from __future__ import annotations

from collections.abc import Iterable, Mapping, MappingView
from collections.abc import Set as AbstractSet
from typing import Any, TypeVar

from alqontrol._layer.runtime import check_number

Value = TypeVar("Value")


def list_values(values: Iterable[Value], name: str) -> list[Value]:
    """Lists values whose order counts: a set has none, and of a dict there would be only the keys."""
    # The keys and the items of a dict count as sets, though they have its order.
    if isinstance(values, (str, Mapping, AbstractSet)) and not isinstance(values, MappingView):
        raise TypeError(f"`{name}` must be a list of values, or another with an order, not one {type(values).__name__}")
    return list(values)


def list_items(values: Mapping[str, Value], name: str) -> tuple[list[str], list[Value]]:
    """Lists the names of a mapping, and the value of each."""
    if not isinstance(values, Mapping):
        raise TypeError(f"`{name}` must be a dict, of values by their names, not {type(values).__name__}")
    return list(values.keys()), list(values.values())


def check_type(value: Any, expected: type, name: str) -> None:
    """Refuses a value of another class."""
    if not isinstance(value, expected):
        raise TypeError(f"`{name}` must be a {expected.__name__}, not {type(value).__name__}")


def write_angles(angles: list[float | str]) -> list[str]:
    """Writes the angles of a gate as OpenQASM does, a text as it is."""
    return [angle if isinstance(angle, str) else repr(check_number(angle, "params")) for angle in angles]
