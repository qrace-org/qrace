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
#
# Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

"""What the functions of the layer are written with: handles, and values on their way to C and back."""

from __future__ import annotations

import array
import contextlib
import ctypes
import enum
import operator
import os
import threading
import weakref
from collections.abc import Callable, Iterator, Mapping, Sequence, Set
from typing import Any, ClassVar


class NativeHandle:
    """What is only known to the library: it is freed once nothing holds this, or by `close`.

    The library changes some through a pointer it takes for the only one, so a handle is used by one call at a
    time, and a call on another thread waits, unless several threads may read it.
    """

    FREE: ClassVar[Any]
    IS_SHARED: ClassVar[bool]

    def __init__(self, address: int | None) -> None:
        self._pointer: _OwnedPointer | None = _OwnedPointer(address, self.FREE)
        self._lock = threading.RLock()

    def close(self) -> None:
        """Frees what the library holds, once no call uses it. Closing it twice is safe."""
        self._pointer = None

    def __enter__(self) -> Any:
        return self

    def __exit__(self, *_error: object) -> None:
        self.close()

    def _get_pointer(self) -> _OwnedPointer:
        pointer = self._pointer
        if pointer is None:
            raise ValueError(f"the {type(self).__name__} is closed")
        return pointer


class _OwnedPointer:
    """A pointer that is freed once nothing holds this: neither the handle nor a call that uses it."""

    def __init__(self, address: int | None, free: Callable[[int], None]) -> None:
        self.address = address
        if address is not None:
            finalizer = weakref.finalize(self, _free_in_process, os.getpid(), free, address)
            # A thread may still be in a call while Python ends, and the system frees what is left.
            finalizer.atexit = False


@contextlib.contextmanager
def use_handles(*handles: tuple[NativeHandle | None, type[NativeHandle]]) -> Iterator[list[int | None]]:
    """Gives the addresses of the handles, each with the class it must be of, and keeps them for a call.

    Every call takes its handles in the same order, so that no two wait for each other.
    """
    for handle, expected in handles:
        if handle is not None:
            check_type(handle, expected)
    given = {id(handle): handle for handle, _ in handles if handle is not None}
    with _hold([handle._lock for _, handle in sorted(given.items()) if not handle.IS_SHARED]):
        pointers = [None if handle is None else handle._get_pointer() for handle, _ in handles]
        yield [None if pointer is None else pointer.address for pointer in pointers]


def check_type(value: object, expected: type) -> None:
    """Refuses a value that is not of a class."""
    if not isinstance(value, expected):
        raise TypeError(f"expected {expected.__name__}, not {type(value).__name__}")


def check_flag(value: Any, name: str) -> bool:
    """Refuses what is no bool, though Python would take any value for one."""
    if not isinstance(value, bool):
        raise TypeError(f"`{name}` must be a bool, not {type(value).__name__}")
    return value


def check_integer(value: Any, least: int, most: int, name: str) -> int:
    """Gives a whole number back if C has room for it, which would else cut it off without a word."""
    try:
        number = operator.index(value)
    except TypeError:
        raise TypeError(f"`{name}` must be an int, not {type(value).__name__}") from None
    if not least <= number <= most:
        raise OverflowError(f"`{name}` must be from {least} to {most}, not {number}")
    return number


def check_number(value: Any, name: str) -> float:
    """Gives a number as a float. A text is none, though `float` would read it as one."""
    try:
        return ctypes.c_double(value).value
    except TypeError:
        raise TypeError(f"`{name}` must be a number, not {type(value).__name__}") from None


def check_array(values: Sequence[Any], name: str) -> Sequence[Any]:
    """Refuses what Python can go through but which is no array: a text's letters, or a dict's keys."""
    if isinstance(values, (str, Mapping, Set)):
        raise TypeError(f"`{name}` must be a sequence of values, not one {type(values).__name__}")
    return values


def get_number(value: Any, expected: type[enum.Enum], name: str) -> int:
    """Gives the number that C has for a value of an enum."""
    if not isinstance(value, expected):
        raise TypeError(f"`{name}` must be of {expected.__name__}, not {value!r}")
    number: int = value.value
    return number


def encode_text(text: str | None, name: str) -> bytes | None:
    """Gives a text as C reads it: UTF-8 up to the first zero byte, so it may have none."""
    if text is None:
        return None
    if not isinstance(text, str):
        raise TypeError(f"`{name}` must be a str, not {type(text).__name__}")
    if "\0" in text:
        raise ValueError(f"`{name}` has a zero byte in it, which is where C would end it")
    return text.encode()


def list_optional(value: Any) -> list[Any]:
    """Gives a value that may be left out as a list of it, or of none."""
    return [] if value is None else [value]


def copy_array(kind: Any, values: list[Any]) -> Any:
    """Copies values for C to read, or gives None, which is a null pointer, for none."""
    return (kind * len(values))(*values) if values else None


def copy_in_place(kind: Any, size: int, values: list[Any], name: str, *, is_whole: bool) -> Any:
    """Copies values to an array that has room for `size`. What is left of it is 0."""
    if len(values) > size or (is_whole and 0 < len(values) < size):
        raise ValueError(f"`{name}` takes {'' if is_whole else 'at most '}{size} values, not {len(values)}")
    return (kind * size)(*values)


def get_length(name: str, *arrays: Sequence[Any]) -> int:
    """Gives the length that arrays share. An empty one is left out, which the library sees as null."""
    lengths = sorted({len(array) for array in arrays} - {0})
    if len(lengths) > 1:
        raise ValueError(f"the arrays that `{name}` counts differ in length: {' and '.join(map(str, lengths))}")
    return lengths[0] if lengths else 0


def read_text(text: bytes | None) -> str | None:
    """Reads a text that the library keeps."""
    return None if text is None else text.decode()


def read_optional(pointer: Any, convert: Callable[[Any], Any] | None = None) -> Any:
    """Reads the value C points to, or gives None for a null pointer."""
    values = read_array(pointer, 1 if pointer else 0, convert)
    return values[0] if values else None


def read_array(pointer: Any, count: int, convert: Callable[[Any], Any] | None = None) -> list[Any]:
    """Reads the values C points to, each as `convert` gives it."""
    if not pointer or count == 0:
        return []
    values: list[Any] = pointer[:count]
    return values if convert is None else [convert(value) for value in values]


def read_numbers(pointer: Any, count: int) -> array.array[float]:
    """Reads the numbers C points to as eight bytes each: a list would have an object for every one."""
    numbers = array.array("d")
    if pointer and count > 0:
        size = count * numbers.itemsize
        numbers.frombytes(ctypes.cast(pointer, ctypes.POINTER(ctypes.c_char * size)).contents)
    return numbers


@contextlib.contextmanager
def _hold(locks: list[Any]) -> Iterator[None]:
    # A `with` for each lock: an interrupt from the keyboard, wherever it lands, leaves none of them locked.
    if not locks:
        yield
        return
    with locks[0], _hold(locks[1:]):
        yield


def _free_in_process(process_id: int, free: Callable[[int], None], address: int) -> None:
    # A process that was forked has a copy of the pointer, and what it points to is not its own to free.
    if os.getpid() == process_id:
        free(address)
