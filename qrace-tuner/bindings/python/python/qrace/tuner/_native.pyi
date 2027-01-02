# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""The native module: the configurations' own types, and a run as tuples, dicts and bytes."""

import enum
import os
from collections.abc import Callable, Mapping, Sequence
from typing import Any, TypeAlias

from qrace.control.qblox import HardwareConfig
from typing_extensions import Self

# (attributes, {axis: (float64 bytes, attributes)},
#  {variable: (axes, float64 or complex128 bytes, is_complex, attributes)})
Dataset: TypeAlias = tuple[
    dict[str, Any],
    dict[str, tuple[bytes, dict[str, Any]]],
    dict[str, tuple[list[str], bytes, bool, dict[str, Any]]],
]
# {name: (value, error)}
Fits: TypeAlias = dict[str, tuple[float, float | None]]
# {element: ("fits", Fits) or ("error", kind, message)}
RunFits: TypeAlias = dict[str, tuple[Any, ...]]

class ErrorKind(enum.Enum):
    CONNECTION = "connection"
    TIMEOUT = "timeout"
    PROTOCOL = "protocol"
    INSTRUMENT = "instrument"
    UNSUPPORTED = "unsupported"
    INVALID_INPUT = "invalid_input"
    STOPPED = "stopped"
    IO = "io"
    ANALYSIS_FAILED = "analysis_failed"
    INTERNAL = "internal"

class Status(enum.Enum):
    CALIBRATED = "calibrated"
    NOT_CALIBRATED = "not_calibrated"

class Event(enum.Enum):
    STARTED = "started"
    FINISHED = "finished"

class TunerError(Exception):
    kind: ErrorKind

class _Document:
    @classmethod
    def from_toml(cls, text: str) -> Self: ...
    @classmethod
    def from_json(cls, text: str) -> Self: ...
    @classmethod
    def from_dict(cls, data: Mapping[str, Any]) -> Self: ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> Self: ...
    def to_dict(self) -> dict[str, Any]: ...
    def to_json(self) -> str: ...

class DeviceConfig(_Document):
    @property
    def name(self) -> str: ...

class NodeConfig(_Document): ...
class SpiConfig(_Document): ...
class Limits(_Document): ...

class DeviceState(_Document):
    @property
    def transmons(self) -> dict[str, Any]: ...
    @property
    def couplers(self) -> dict[str, Any]: ...
    @property
    def statuses(self) -> dict[str, dict[str, Status]]: ...
    def to_calibration_seed(self) -> str: ...

class Session:
    @staticmethod
    def open(
        *,
        qubits: Sequence[str],
        device_config: DeviceConfig,
        hardware_config: HardwareConfig,
        clusters: Mapping[str, str],
        couplers: Sequence[str] = (),
        node_config: NodeConfig | None = None,
        spi_config: SpiConfig | None = None,
        spi_port: str | None = None,
        start: DeviceState | None = None,
        output: str | os.PathLike[str] | None = None,
        timeout: float | None = None,
        depends_on: Mapping[str, Sequence[str]] | None = None,
        limits: Limits | None = None,
    ) -> Session: ...
    def run_node(self, node: str) -> tuple[RunFits, Dataset]: ...
    def tune(
        self, target: str, on_progress: Callable[[tuple[Any, ...]], None] | None = None
    ) -> list[tuple[str, RunFits, Dataset]]: ...
    def run_nodes(
        self, nodes: Sequence[str], on_progress: Callable[[tuple[Any, ...]], None] | None = None
    ) -> list[tuple[str, RunFits, Dataset]]: ...
    def stop(self) -> None: ...
    def get_device_state(self) -> DeviceState: ...
    def get_device_file(self) -> str: ...
    def close(self) -> None: ...

def analyse(node: str, dataset_path: str | os.PathLike[str], element: str) -> Fits: ...
def read_dataset(dataset_path: str | os.PathLike[str]) -> Dataset: ...
