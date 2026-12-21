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

"""The native module: a run crosses as tuples, dictionaries and the bytes of its arrays."""

from collections.abc import Callable
from typing import Any, TypeAlias

# (attributes JSON, {axis: (float64 bytes, attributes JSON)},
#  {variable: (axes, float64 or complex128 bytes, is_complex, attributes JSON)})
Dataset: TypeAlias = tuple[
    str, dict[str, tuple[bytes, str]], dict[str, tuple[list[str], bytes, bool, str]]
]
# {name: (value, error)}
Fits: TypeAlias = dict[str, tuple[float, float | None]]
# {element: ("fits", Fits) or ("error", kind, message)}
RunFits: TypeAlias = dict[str, tuple[Any, ...]]

class TunerError(Exception):
    kind: str

class Session:
    @staticmethod
    def open(session_json: str) -> Session: ...
    def run_node(self, node: str) -> tuple[RunFits, Dataset]: ...
    def tune(
        self, target: str, on_progress: Callable[[tuple[Any, ...]], None] | None = None
    ) -> list[tuple[str, RunFits, Dataset]]: ...
    def run_nodes(
        self, nodes: list[str], on_progress: Callable[[tuple[Any, ...]], None] | None = None
    ) -> list[tuple[str, RunFits, Dataset]]: ...
    def stop(self) -> None: ...
    def get_results(self) -> str: ...
    def get_device_file(self) -> str: ...
    def close(self) -> None: ...

class Twin:
    @staticmethod
    def start(chip: str, wiring: str, options_json: str | None = None) -> Twin: ...
    def get_addresses(self) -> str: ...
    def stop(self) -> None: ...

def analyse(node: str, dataset_path: str, element: str) -> Fits: ...
def read_dataset(dataset_path: str) -> Dataset: ...
