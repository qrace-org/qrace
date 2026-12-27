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

"""What is kept by the library, outside Python's own memory."""

from __future__ import annotations

from typing import TYPE_CHECKING, Generic, TypeVar

from alqontrol._layer.runtime import NativeHandle

if TYPE_CHECKING:
    from typing_extensions import Self

Handle = TypeVar("Handle", bound=NativeHandle)


class Held(Generic[Handle]):
    """An object that the library keeps, and that its handle stands for.

    Its memory is freed once nothing uses it. `close`, or the end of a `with`, frees it before that. What cannot be
    changed is its own copy, as a tuple is.
    """

    _handle: Handle

    @classmethod
    def _hold(cls, handle: Handle) -> Self:
        held = cls.__new__(cls)
        held._handle = handle
        return held

    def close(self) -> None:
        """Gives the memory back now. Closing twice is safe, and what is closed cannot be used."""
        self._handle.close()

    def __copy__(self) -> Self:
        return self

    def __deepcopy__(self, _memo: object) -> Self:
        return self

    def __reduce__(self) -> str | tuple[object, ...]:
        raise TypeError(f"a {type(self).__name__} cannot be pickled: it is kept by the library of this process")

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_error: object) -> None:
        self.close()
