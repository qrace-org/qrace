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

"""The base of the typed classes: frozen dataclasses that check what they are made of.

A class made of the wrong types, or of an attribute it does not have, raises a `TypeError` where it
is made; one made of values out of their range raises an `RfqontrolError` of the kind
'invalid_input', from the check that Rust owns. A class that exists has passed both, and cannot
change.
"""

import collections.abc
import types
import typing
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, fields
from enum import Enum
from typing import Any, TypeVar

ModelT = TypeVar("ModelT", bound="Model")


@dataclass(frozen=True)
class Range:
    """What `Annotated` gives a whole number: the least and the most it is."""

    least: int
    most: int


_hints: dict[type, dict[str, Any]] = {}


def _get_hints(cls: type) -> dict[str, Any]:
    hints = _hints.get(cls)
    if hints is None:
        hints = typing.get_type_hints(cls, include_extras=True)
        _hints[cls] = hints
    return hints


def _describe(hint: Any) -> str:
    origin = typing.get_origin(hint)
    if origin is typing.Annotated:
        return _describe(typing.get_args(hint)[0])
    if origin in (typing.Union, types.UnionType):
        return " or ".join(_describe(arg) for arg in typing.get_args(hint))
    if origin is not None:
        arguments = ", ".join("..." if arg is Ellipsis else _describe(arg) for arg in typing.get_args(hint))
        return f"{getattr(origin, '__name__', origin)}[{arguments}]"
    return getattr(hint, "__name__", str(hint))


def _check(hint: Any, value: Any, path: str) -> Any:
    """The value as the hint takes it, or a `TypeError` that says where it is not one."""
    origin = typing.get_origin(hint)
    arguments = typing.get_args(hint)
    if origin is typing.Annotated:
        checked = _check(arguments[0], value, path)
        for note in arguments[1:]:
            if isinstance(note, Range) and not note.least <= checked <= note.most:
                raise TypeError(f"{path} is {checked}, and must be from {note.least} to {note.most}")
        return checked
    if origin in (typing.Union, types.UnionType):
        if value is None and type(None) in arguments:
            return None
        options = [argument for argument in arguments if argument is not type(None)]
        if len(options) == 1:
            return _check(options[0], value, path)
        for argument in options:
            try:
                return _check(argument, value, path)
            except TypeError:
                continue
        raise TypeError(f"{path} must be {_describe(hint)}, not {type(value).__name__}")
    if origin is tuple:
        if isinstance(value, str) or not isinstance(value, Sequence):
            raise TypeError(f"{path} must be {_describe(hint)}, not {type(value).__name__}")
        if len(arguments) == 2 and arguments[1] is Ellipsis:
            return tuple(_check(arguments[0], item, f"{path}[{index}]") for index, item in enumerate(value))
        if len(value) != len(arguments):
            raise TypeError(f"{path} must hold {len(arguments)} values, not {len(value)}")
        return tuple(_check(argument, item, f"{path}[{index}]") for index, (argument, item) in enumerate(zip(arguments, value)))
    if origin is collections.abc.Mapping:
        if not isinstance(value, Mapping):
            raise TypeError(f"{path} must be {_describe(hint)}, not {type(value).__name__}")
        key_hint, item_hint = arguments
        checked = {
            _check(key_hint, key, f"a key of {path}"): _check(item_hint, item, f"{path}[{key!r}]")
            for key, item in value.items()
        }
        return types.MappingProxyType(checked)
    if hint is float:
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            raise TypeError(f"{path} must be a number, not {type(value).__name__}")
        return float(value)
    if hint is int:
        if isinstance(value, bool) or not isinstance(value, int):
            raise TypeError(f"{path} must be a whole number, not {type(value).__name__}")
        return value
    if isinstance(hint, type) and isinstance(value, hint):
        if hint is str and "\0" in value:
            raise TypeError(f"{path} holds a zero byte")
        return value
    raise TypeError(f"{path} must be {_describe(hint)}, not {type(value).__name__}")


def _convert(hint: Any, value: Any, path: str) -> Any:
    """What a file or a dict holds, made into what the hint is: names into enums, dicts into classes."""
    origin = typing.get_origin(hint)
    arguments = typing.get_args(hint)
    if origin is typing.Annotated:
        return _convert(arguments[0], value, path)
    if origin in (typing.Union, types.UnionType):
        if value is None:
            return None
        rest = [argument for argument in arguments if argument is not type(None)]
        return _convert(rest[0], value, path) if len(rest) == 1 else value
    if origin is tuple:
        if isinstance(value, str) or not isinstance(value, Sequence):
            return value
        if len(arguments) == 2 and arguments[1] is Ellipsis:
            return tuple(_convert(arguments[0], item, f"{path}[{index}]") for index, item in enumerate(value))
        if len(value) != len(arguments):
            return value
        return tuple(_convert(argument, item, f"{path}[{index}]") for index, (argument, item) in enumerate(zip(arguments, value)))
    if origin is collections.abc.Mapping:
        if not isinstance(value, Mapping):
            return value
        return {key: _convert(arguments[1], item, f"{path}[{key!r}]") for key, item in value.items()}
    if isinstance(hint, type) and issubclass(hint, Enum):
        if isinstance(value, hint):
            return value
        try:
            return hint(value)
        except ValueError:
            names = ", ".join(repr(member.value) for member in hint)
            raise TypeError(f"{path} is {value!r}, and must be one of {names}") from None
    if isinstance(hint, type) and issubclass(hint, Model) and isinstance(value, Mapping):
        return hint._from_mapping(value, path)
    return value


def _plain(value: Any) -> Any:
    if isinstance(value, Model):
        return {field.name: _plain(getattr(value, field.name)) for field in fields(value)}
    if isinstance(value, Enum):
        return value.value
    if isinstance(value, Mapping):
        return {key: _plain(item) for key, item in value.items()}
    if isinstance(value, tuple):
        return [_plain(item) for item in value]
    return value


class Model:
    """A frozen dataclass that has checked its attributes, and the values they take, once made."""

    __slots__ = ()

    def __post_init__(self) -> None:
        for field_name, hint in _get_hints(type(self)).items():
            if field_name.startswith("_"):
                continue
            checked = _check(hint, getattr(self, field_name), f"{type(self).__name__}.{field_name}")
            object.__setattr__(self, field_name, checked)
        self._check_values()

    def _check_values(self) -> None:
        """Checks the ranges, which Rust owns, of what has the right types. None by default."""

    def to_dict(self) -> dict[str, Any]:
        """The plain values of the class: dicts, lists, numbers and text."""
        return _plain(self)

    @classmethod
    def from_dict(cls: type[ModelT], data: Mapping[str, Any]) -> ModelT:
        """Makes the class of plain values, as `to_dict` gives them.

        Raises TypeError for an attribute the class does not have, one it needs and lacks, or one
        of the wrong type, and RfqontrolError of the kind 'invalid_input' for one out of its range.
        """
        return cls._from_mapping(data, cls.__name__)

    @classmethod
    def _from_mapping(cls: type[ModelT], data: Mapping[str, Any], path: str) -> ModelT:
        if not isinstance(data, Mapping):
            raise TypeError(f"{path} must be a mapping, not {type(data).__name__}")
        hints = _get_hints(cls)
        names = {field.name for field in fields(cls)}  # type: ignore[arg-type]
        unknown = sorted(str(key) for key in data if key not in names)
        if unknown:
            raise TypeError(f"{path} has no {', '.join(unknown)}; it has {', '.join(sorted(names))}")
        return cls(**{key: _convert(hints[key], value, f"{path}.{key}") for key, value in data.items()})
