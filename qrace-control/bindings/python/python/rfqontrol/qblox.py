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

"""Qblox clusters: compile schedules, run them, fetch what they acquired.

`compile` takes a timed schedule and a hardware configuration to the instructions for a Qblox
cluster, which a `Cluster` runs. A configuration, a schedule and the instructions are types of their
own, `HardwareConfig`, `TimedSchedule` and `ClusterInstructions`, made by reading a dict, JSON, YAML or
a file, and refused where they are read if they are not what they say. What a cluster answers is a
frozen class too: `Identity`, `Module`, `SequencerStatus`, `Acquisition` and `AcquisitionResult`.
"""

from __future__ import annotations

import math
from collections.abc import Mapping, Sequence as SequenceOf
from dataclasses import dataclass, field
from enum import Enum
from types import MappingProxyType, TracebackType
from typing import Any, Union

from rfqontrol import _native
from rfqontrol._native import (
    ClusterInstructions,
    CompiledInstructions,
    HardwareConfig,
    ModuleParameter,
    TimedSchedule,
    compile,
)
from rfqontrol._typed import Model

__all__ = [
    "Acquisition",
    "AcquisitionData",
    "AcquisitionProtocol",
    "AcquisitionResult",
    "AcquisitionSpec",
    "BinMode",
    "Bins",
    "Cluster",
    "ClusterInstructions",
    "CompiledInstructions",
    "Distribution",
    "HardwareConfig",
    "Identity",
    "Integration",
    "Module",
    "ModuleParameter",
    "Scope",
    "ScopePath",
    "ScpiVersion",
    "Sequence",
    "SequencerState",
    "SequencerStatus",
    "SequencerStatuses",
    "TimedSchedule",
    "Waveform",
    "compile",
    "join_bits",
]


class SequencerStatuses(Enum):
    """How bad a sequencer's flags are."""

    OKAY = "OKAY"
    WARNING = "WARNING"
    ERROR = "ERROR"


class SequencerState(Enum):
    """Where a sequencer is in a run."""

    IDLE = "IDLE"
    ARMED = "ARMED"
    RUNNING = "RUNNING"
    Q1_STOPPED = "Q1_STOPPED"
    """The program has ended; the real-time part is still finishing."""
    STOPPED = "STOPPED"


class AcquisitionProtocol(Enum):
    """What an acquisition measures, as qblox-scheduler names it."""

    SSB_INTEGRATION_COMPLEX = "SSBIntegrationComplex"
    NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION = "NumericalSeparatedWeightedIntegration"
    THRESHOLDED_IQ_INTEGRATION = "ThresholdedIQIntegration"
    TRACE = "Trace"
    TRIGGER_COUNT = "TriggerCount"
    THRESHOLDED_TRIGGER_COUNT = "ThresholdedTriggerCount"
    TIMETAG = "Timetag"
    TIMETAG_TRACE = "TimetagTrace"


class BinMode(Enum):
    """What repeating the schedule does to an acquisition."""

    AVERAGE = "average"
    """All repetitions are averaged into one bin."""
    APPEND = "append"
    """Each repetition has a bin of its own."""
    DISTRIBUTION = "distribution"
    """A count of triggers: one bin for each count, holding how many times it was reached."""


@dataclass(frozen=True, kw_only=True, slots=True)
class ScpiVersion(Model):
    """The version of the SCPI command set a cluster's firmware speaks."""

    major: int
    minor: int


@dataclass(frozen=True, kw_only=True, slots=True)
class Identity(Model):
    """A cluster's answer to `*IDN?`."""

    manufacturer: str
    model: str
    serial: str | None
    firmware_version: str | None
    scpi_version: ScpiVersion


@dataclass(frozen=True, kw_only=True, slots=True)
class Module(Model):
    """A module in one of a cluster's slots."""

    slot: int
    model: str
    """As the cluster names it, such as `cluster_qcm`."""
    is_rf: bool


@dataclass(frozen=True, kw_only=True, slots=True)
class SequencerStatus(Model):
    """A sequencer's status."""

    status: SequencerStatuses
    state: SequencerState
    exit_code: int
    info_flags: tuple[str, ...]
    warn_flags: tuple[str, ...]
    err_flags: tuple[str, ...]
    log: str


@dataclass(frozen=True, kw_only=True, slots=True)
class Waveform(Model):
    """Samples a program plays, or integrates an input against."""

    data: tuple[float, ...]
    """Each from -1 to 1."""
    index: int | None = None
    """The number the program refers to it by; the cluster picks one if there is none."""


@dataclass(frozen=True, kw_only=True, slots=True)
class AcquisitionSpec(Model):
    """Room for what a program acquires."""

    num_bins: int
    index: int | None = None
    """The number the program refers to it by; the cluster picks one if there is none."""


@dataclass(frozen=True, kw_only=True, slots=True)
class Sequence(Model):
    """What one sequencer runs, as in the sequence files of qblox-instruments.

    A program that is not ASCII, a name a cluster cannot hold or a sample outside -1 to 1 is refused
    where the sequence is made, with an `RfqontrolError` of the kind `ErrorKind.INVALID_INPUT`.
    """

    program: str
    """Q1ASM source."""
    waveforms: Mapping[str, Waveform] = field(default_factory=dict)
    weights: Mapping[str, Waveform] = field(default_factory=dict)
    acquisitions: Mapping[str, AcquisitionSpec] = field(default_factory=dict)

    def _check_values(self) -> None:
        _native.check_sequence(self.to_dict())


@dataclass(frozen=True, kw_only=True, slots=True)
class ScopePath(Model):
    """The raw input of one path."""

    data: tuple[float, ...]
    """Each sample from -1 to 1, averaged over `avg_cnt` traces."""
    is_out_of_range: bool
    avg_cnt: int


@dataclass(frozen=True, kw_only=True, slots=True)
class Scope(Model):
    """The raw input traces."""

    path0: ScopePath
    path1: ScopePath


@dataclass(frozen=True, kw_only=True, slots=True)
class Integration(Model):
    """The integrated input of each path, averaged over the bin's acquisitions.

    Of a QTM, `path0` is how many triggers a window counted and `path1` the time of its time tag.
    """

    path0: tuple[float, ...]
    path1: tuple[float, ...]


@dataclass(frozen=True, kw_only=True, slots=True)
class Bins(Model):
    """One entry per bin. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0."""

    integration: Integration
    threshold: tuple[float, ...]
    avg_cnt: tuple[int, ...]


@dataclass(frozen=True, kw_only=True, slots=True)
class AcquisitionData(Model):
    scope: Scope
    bins: Bins


@dataclass(frozen=True, kw_only=True, slots=True)
class Acquisition(Model):
    """One named acquisition of a sequencer."""

    index: int
    acquisition: AcquisitionData


@dataclass(frozen=True, kw_only=True, slots=True)
class Distribution(Model):
    """How many repetitions counted each number of triggers; a count that none had is left out."""

    counts: tuple[int, ...]
    occurrences: tuple[int, ...]


Values = Union[tuple[complex, ...], tuple[float, ...], tuple[tuple[float, ...], ...], Distribution]


@dataclass(frozen=True, kw_only=True, slots=True)
class AcquisitionResult(Model):
    """What the acquisitions of one label measured. A value nothing was acquired for is NaN."""

    protocol: AcquisitionProtocol
    bin_mode: BinMode
    repetitions: int
    """How many repetitions `values` holds: 1 if they were averaged into one."""
    values: Values
    """Complex numbers for an integration; floats for a thresholded acquisition, a count of
    triggers or a time tag (nanoseconds); a tuple of floats for each window of a trace of time tags;
    a `Distribution` of a count of triggers that is not averaged."""

    def _to_native(self) -> dict[str, Any]:
        values: Any = self.values
        if isinstance(values, Distribution):
            values = {"counts": list(values.counts), "occurrences": list(values.occurrences)}
        else:
            values = list(values)
        return {
            "protocol": self.protocol.value,
            "bin_mode": self.bin_mode.value,
            "repetitions": self.repetitions,
            "values": values,
        }


def _tuple(values: Any) -> tuple[Any, ...]:
    return tuple(values)


def _scope_path(data: Mapping[str, Any]) -> ScopePath:
    return ScopePath(
        data=_tuple(data["data"]), is_out_of_range=data["out-of-range"], avg_cnt=data["avg_cnt"]
    )


def _acquisition(data: Mapping[str, Any]) -> Acquisition:
    scope, bins = data["acquisition"]["scope"], data["acquisition"]["bins"]
    integration = bins["integration"]
    return Acquisition(
        index=data["index"],
        acquisition=AcquisitionData(
            scope=Scope(path0=_scope_path(scope["path0"]), path1=_scope_path(scope["path1"])),
            bins=Bins(
                integration=Integration(
                    path0=_tuple(integration["path0"]), path1=_tuple(integration["path1"])
                ),
                threshold=_tuple(bins["threshold"]),
                avg_cnt=_tuple(bins["avg_cnt"]),
            ),
        ),
    )


def _result(data: Mapping[str, Any]) -> AcquisitionResult:
    values = data["values"]
    if isinstance(values, Mapping):
        values = Distribution(counts=_tuple(values["counts"]), occurrences=_tuple(values["occurrences"]))
    elif values and isinstance(values[0], list):
        values = tuple(tuple(window) for window in values)
    else:
        values = tuple(values)
    return AcquisitionResult(
        protocol=AcquisitionProtocol(data["protocol"]),
        bin_mode=BinMode(data["bin_mode"]),
        repetitions=data["repetitions"],
        values=values,
    )


def join_bits(results: Mapping[str, AcquisitionResult], register: str) -> list[int]:
    """Joins the bits of a register into one number for each repetition.

    Bit `k` of the number is what `register[k]` was measured as; a bit that was not measured into is
    0. `results` is what `Cluster.get_results` returned. `register` is the name of a register of
    bits, or of one bit. Returns a list of ints, one for each repetition.
    """
    _expect(results, Mapping, "results")
    plain = {}
    for label, result in results.items():
        _expect(result, AcquisitionResult, f"results[{label!r}]")
        plain[label] = result._to_native()
    if not isinstance(register, str):
        raise TypeError(f"register must be a str, not {type(register).__name__}")
    return _native.join_bits(plain, register)


def _expect(value: Any, kind: type, name: str) -> None:
    if not isinstance(value, kind):
        raise TypeError(f"{name} must be a {kind.__name__}, not {type(value).__name__}")


def _index(value: Any, name: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise TypeError(f"{name} must be a whole number, not {type(value).__name__}")
    return value


def _seconds(value: Any, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise TypeError(f"{name} must be a number, not {type(value).__name__}")
    return float(value)


class Cluster:
    """An open connection to a Qblox cluster.

    Calls from several threads run one at a time. Close it when done, or use it in a `with`
    statement. Make one with `Cluster.connect`. Every call raises `RfqontrolError` if the cluster
    refuses it, does not answer in time or is closed.
    """

    __slots__ = ("_cluster",)

    def __init__(self) -> None:
        raise TypeError("a Cluster is made with Cluster.connect")

    @classmethod
    def connect(cls, address: str, timeout: float = 10.0) -> Cluster:
        """Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).

        `timeout`, in seconds, bounds the connection attempt and every later exchange.
        """
        _expect(address, str, "address")
        cluster = object.__new__(cls)
        cluster._cluster = _native._Cluster.connect(address, _seconds(timeout, "timeout"))
        return cluster

    def close(self) -> None:
        """Closes the connection. Closing twice does nothing; any other call after it fails."""
        self._cluster.close()

    def __enter__(self) -> Cluster:
        return self

    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None:
        self.close()

    def get_identity(self) -> Identity:
        """What the cluster said it is when it was connected to."""
        data = self._cluster.get_identity()
        return Identity(**{**data, "scpi_version": ScpiVersion(**data["scpi_version"])})

    def get_modules(self) -> Mapping[int, Module]:
        """The modules that were in the cluster when it was connected to, by slot."""
        modules = {int(slot): Module(**module) for slot, module in self._cluster.get_modules().items()}
        return MappingProxyType(modules)

    def check_error_queue(self) -> None:
        """Empties the cluster's error queue, raising if it held anything."""
        self._cluster.check_error_queue()

    def upload_sequence(self, slot: int, sequencer: int, sequence: Sequence) -> None:
        """Replaces the sequence of a sequencer."""
        _expect(sequence, Sequence, "sequence")
        self._cluster.upload_sequence(_index(slot, "slot"), _index(sequencer, "sequencer"), sequence.to_dict())

    def arm_sequencer(self, slot: int, sequencer: int) -> None:
        """Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`."""
        self._cluster.arm_sequencer(_index(slot, "slot"), _index(sequencer, "sequencer"))

    def start_sequencer(self, slot: int, sequencer: int) -> None:
        """Starts an armed sequencer."""
        self._cluster.start_sequencer(_index(slot, "slot"), _index(sequencer, "sequencer"))

    def stop_sequencer(self, slot: int, sequencer: int) -> None:
        """Stops a sequencer."""
        self._cluster.stop_sequencer(_index(slot, "slot"), _index(sequencer, "sequencer"))

    def start_all_sequencers(self) -> None:
        """Starts every armed sequencer of every module together."""
        self._cluster.start_all_sequencers()

    def stop_all_sequencers(self) -> None:
        """Stops every sequencer of every module, armed ones included."""
        self._cluster.stop_all_sequencers()

    def delete_acquisition_data(self, slot: int, sequencer: int) -> None:
        """Clears what a sequencer acquired, keeping its acquisitions."""
        self._cluster.delete_acquisition_data(_index(slot, "slot"), _index(sequencer, "sequencer"))

    def store_scope_acquisition(self, slot: int, sequencer: int, name: str) -> None:
        """Moves the trace the module's scope recorded into an acquisition of a sequencer."""
        _expect(name, str, "name")
        self._cluster.store_scope_acquisition(_index(slot, "slot"), _index(sequencer, "sequencer"), name)

    @staticmethod
    def _status(data: Mapping[str, Any]) -> SequencerStatus:
        return SequencerStatus(
            status=SequencerStatuses(data["status"]),
            state=SequencerState(data["state"]),
            exit_code=data["exit_code"],
            info_flags=_tuple(data["info_flags"]),
            warn_flags=_tuple(data["warn_flags"]),
            err_flags=_tuple(data["err_flags"]),
            log=data["log"],
        )

    def get_sequencer_status(self, slot: int, sequencer: int) -> SequencerStatus:
        """A sequencer's status."""
        return self._status(self._cluster.get_sequencer_status(_index(slot, "slot"), _index(sequencer, "sequencer")))

    def wait_for_sequencer(self, slot: int, sequencer: int, timeout: float = 10.0) -> SequencerStatus:
        """Waits until a sequencer is no longer running, and returns its status then.

        Raises with the kind `ErrorKind.TIMEOUT` if it is still running after `timeout` seconds.
        """
        status = self._cluster.wait_for_sequencer(
            _index(slot, "slot"), _index(sequencer, "sequencer"), _seconds(timeout, "timeout")
        )
        return self._status(status)

    def get_acquisitions(self, slot: int, sequencer: int) -> Mapping[str, Acquisition]:
        """Everything a sequencer acquired, by acquisition name. A bin nothing was acquired into is NaN."""
        data = self._cluster.get_acquisitions(_index(slot, "slot"), _index(sequencer, "sequencer"))
        return MappingProxyType({name: _acquisition(entry) for name, entry in data.items()})

    def prepare(self, instructions: ClusterInstructions) -> None:
        """Sets the cluster up to run instructions: its settings, and each sequencer's program,
        waveforms, weights and acquisitions. `instructions` is one cluster's entry of what `compile`
        returned."""
        self._cluster.prepare(instructions)

    def start(self, instructions: ClusterInstructions) -> None:
        """Starts the sequencers of prepared instructions together.

        Anything still running on the cluster is stopped first, and what the sequencers acquired
        before is cleared.
        """
        self._cluster.start(instructions)

    def wait_done(self, instructions: ClusterInstructions, timeout: float = 10.0) -> None:
        """Waits until every sequencer of the instructions has stopped.

        Raises if one is still running after `timeout` seconds, or stopped on an error.
        """
        self._cluster.wait_done(instructions, _seconds(timeout, "timeout"))

    def get_results(self, instructions: ClusterInstructions) -> Mapping[str, AcquisitionResult]:
        """What a run of the instructions measured, by acquisition label. Call it after `wait_done`."""
        data = self._cluster.get_results(instructions)
        return MappingProxyType({label: _result(entry) for label, entry in data.items()})

    def set_reference_source(self, is_internal: bool) -> None:
        """Takes the 10 MHz reference from the cluster's own clock, or from its reference input."""
        if not isinstance(is_internal, bool):
            raise TypeError(f"is_internal must be a bool, not {type(is_internal).__name__}")
        self._cluster.set_reference_source(is_internal)

    def set_module_parameter(self, slot: int, parameter: ModuleParameter, index: int, value: float) -> None:
        """Sets a setting of a module that is one number.

        `index` says which output, input or oscillator of the module.
        """
        _expect(parameter, ModuleParameter, "parameter")
        self._cluster.set_module_parameter(
            _index(slot, "slot"), parameter, _index(index, "index"), _seconds(value, "value")
        )

    def get_module_parameter(self, slot: int, parameter: ModuleParameter, index: int) -> float:
        """A setting of a module, as `set_module_parameter` sets it."""
        _expect(parameter, ModuleParameter, "parameter")
        return self._cluster.get_module_parameter(_index(slot, "slot"), parameter, _index(index, "index"))

    # The configurations the instrument keeps are its own, open-ended JSON: a change is a JSON
    # pointer and a value, which the instrument refuses if it has no such setting.

    def get_sequencer_config(self, slot: int, sequencer: int) -> dict[str, Any]:
        """The whole configuration of a sequencer, as the cluster keeps it (its own JSON)."""
        return self._cluster.get_sequencer_config(_index(slot, "slot"), _index(sequencer, "sequencer"))

    def update_sequencer_config(self, slot: int, sequencer: int, changes: Mapping[str, Any]) -> None:
        """Sets some values of a sequencer's configuration and leaves the rest as it is.

        Each key of `changes` is a JSON pointer into the configuration, such as '/awg/0/nco/freq_hz'.
        """
        _expect(changes, Mapping, "changes")
        self._cluster.update_sequencer_config(_index(slot, "slot"), _index(sequencer, "sequencer"), dict(changes))

    def get_channel_map(self, slot: int, sequencer: int) -> tuple[tuple[int, ...], tuple[int, ...]]:
        """The outputs a sequencer's paths are connected to: those of path 0 (I) and of path 1 (Q)."""
        path0, path1 = self._cluster.get_channel_map(_index(slot, "slot"), _index(sequencer, "sequencer"))
        return tuple(path0), tuple(path1)

    def set_channel_map(self, slot: int, sequencer: int, channel_map: SequenceOf[SequenceOf[int]]) -> None:
        """Connects a sequencer's paths to the module's outputs; `((), ())` disconnects it."""
        self._cluster.set_channel_map(_index(slot, "slot"), _index(sequencer, "sequencer"), _channels(channel_map))

    def get_acquisition_channel_map(self, slot: int, sequencer: int) -> tuple[tuple[int, ...], tuple[int, ...]]:
        """The inputs a sequencer's acquisition paths are connected to. Readout modules only."""
        path0, path1 = self._cluster.get_acquisition_channel_map(_index(slot, "slot"), _index(sequencer, "sequencer"))
        return tuple(path0), tuple(path1)

    def set_acquisition_channel_map(
        self, slot: int, sequencer: int, channel_map: SequenceOf[SequenceOf[int]]
    ) -> None:
        """Connects a sequencer's acquisition paths to the module's inputs. Readout modules only."""
        self._cluster.set_acquisition_channel_map(
            _index(slot, "slot"), _index(sequencer, "sequencer"), _channels(channel_map)
        )

    def get_scope_config(self, slot: int) -> dict[str, Any]:
        """The configuration of a readout module's scope (the cluster's own JSON)."""
        return self._cluster.get_scope_config(_index(slot, "slot"))

    def update_scope_config(self, slot: int, changes: Mapping[str, Any]) -> None:
        """Sets some values of a scope's configuration, as `update_sequencer_config` does."""
        _expect(changes, Mapping, "changes")
        self._cluster.update_scope_config(_index(slot, "slot"), dict(changes))

    def get_io_channel_config(self, slot: int, channel: int) -> dict[str, Any]:
        """The configuration of a channel of a QTM (the cluster's own JSON)."""
        return self._cluster.get_io_channel_config(_index(slot, "slot"), _index(channel, "channel"))

    def update_io_channel_config(self, slot: int, channel: int, changes: Mapping[str, Any]) -> None:
        """Sets some values of a QTM channel's configuration: each key is the name of a value, such as 'out_mode'."""
        _expect(changes, Mapping, "changes")
        self._cluster.update_io_channel_config(_index(slot, "slot"), _index(channel, "channel"), dict(changes))

    def get_io_channel_scope_data(self, slot: int, channel: int) -> list[Any]:
        """What the scope of a channel of a QTM recorded since it was last read.

        Its level each nanosecond, or `[kind, time]` for each event, as the channel's 'scope_mode' says.
        """
        return self._cluster.get_io_channel_scope_data(_index(slot, "slot"), _index(channel, "channel"))


def _channels(channel_map: Any) -> list[list[int]]:
    if isinstance(channel_map, (str, bytes)) or not isinstance(channel_map, SequenceOf):
        raise TypeError(f"channel_map must be two sequences of channels, not {type(channel_map).__name__}")
    return [[_index(channel, "a channel") for channel in path] for path in channel_map]
