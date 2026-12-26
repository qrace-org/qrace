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

"""What a node measured: values over the axes of its sweeps, as numpy arrays."""

from __future__ import annotations

import os
from dataclasses import dataclass, field
from typing import Any

import numpy as np

from rfqontrol_tuner import _native


# Arrays have no single truth value, so these compare by identity.
@dataclass(frozen=True, eq=False)
class Axis:
    """What a sweep steps through."""

    values: np.ndarray
    attributes: dict[str, Any] = field(default_factory=dict)


@dataclass(frozen=True, eq=False)
class Variable:
    """What was measured over the axes it names: `values` has one dimension per axis, in that order.

    Its type is float64, or complex128 for an acquisition of I and Q.
    """

    axes: tuple[str, ...]
    values: np.ndarray
    attributes: dict[str, Any] = field(default_factory=dict)


@dataclass(frozen=True, eq=False)
class Dataset:
    """A node's run: its axes and variables by name, and what it was run with."""

    axes: dict[str, Axis]
    variables: dict[str, Variable]
    attributes: dict[str, Any] = field(default_factory=dict)

    def __getitem__(self, name: str) -> Variable:
        """The variable of that name."""
        return self.variables[name]


def read_dataset(path: str | os.PathLike[str]) -> Dataset:
    """Reads the dataset recorded in the folder at `path`, as a session with an output writes it."""
    return to_dataset(_native.read_dataset(path))


def to_dataset(data: tuple[dict[str, Any], dict[str, Any], dict[str, Any]]) -> Dataset:
    """The dataset of the native module's tuple: attributes as dicts, and arrays as their bytes.

    The arrays are read-only views of those bytes.
    """
    attributes, axes_data, variables_data = data
    axes = {
        name: Axis(np.frombuffer(values, dtype="<f8"), axis_attributes)
        for name, (values, axis_attributes) in axes_data.items()
    }
    variables = {name: _to_variable(variable, axes) for name, variable in variables_data.items()}
    return Dataset(axes, variables, attributes)


def _to_variable(
    data: tuple[list[str], bytes, bool, dict[str, Any]], axes: dict[str, Axis]
) -> Variable:
    """The variable of the native module's tuple, shaped by the lengths of its axes."""
    names, values, is_complex, attributes = data
    shape = tuple(len(axes[name].values) for name in names)
    array = np.frombuffer(values, dtype="<c16" if is_complex else "<f8").reshape(shape)
    return Variable(tuple(names), array, attributes)
