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

# Every class here is frozen. Those made by keyword check what they are given as they are made:
# a value of the wrong type or an unknown keyword is a TypeError, and a value out of range an
# RfqontrolError of the kind INVALID_INPUT. `from_dict` and the other readers raise the latter
# for anything wrong in what they read. `replace` makes a copy with some fields changed, checked
# as the constructor checks. Two are equal if their fields are, NaN included, and pickling and
# copying make them again by their constructor.

import enum
import os
from collections import abc
from types import TracebackType
from typing import Any, final

class ErrorKind(enum.Enum):
    """What kind of failure an `RfqontrolError` is."""

    CONNECTION = "connection"
    TIMEOUT = "timeout"
    PROTOCOL = "protocol"
    INSTRUMENT = "instrument"
    UNSUPPORTED = "unsupported"
    INVALID_INPUT = "invalid_input"
    STOPPED = "stopped"
    INTERNAL = "internal"

class RfqontrolError(Exception):
    """Raised by every failing call."""

    kind: ErrorKind
    line: int | None
    """The line of the program text the failure is in, from 1, if it is in one."""
    column: int | None
    """The column of that line, from 1 and in characters."""

class SchedulingStrategy(enum.Enum):
    """Whether a device schedules each operation as soon or as late as it can."""

    ASAP = "asap"
    ALAP = "alap"

class ModuleParameter(enum.Enum):
    """A setting of a module of a cluster that is one number."""

    OUTPUT_ATTENUATION = "output_attenuation"
    """Decibels, a whole even number. RF modules only."""
    INPUT_ATTENUATION = "input_attenuation"
    """Decibels, a whole even number. RF readout modules only."""
    INPUT_GAIN = "input_gain"
    """Decibels, a whole number. Baseband readout modules only."""
    DAC_OFFSET = "dac_offset"
    """Volts, on a baseband module's output."""
    OUTPUT_AMPLIFIER_OFFSET = "output_amplifier_offset"
    """Millivolts, on one path of an RF module's output."""
    INPUT_OFFSET = "input_offset"
    """Volts, on a readout module's input."""
    LO_FREQUENCY = "lo_frequency"
    """Hertz, a whole number. RF modules only."""
    LO_ENABLED = "lo_enabled"
    """1 if the local oscillator is on, else 0. RF modules only."""

class SequencerStatuses(enum.Enum):
    """How bad a sequencer's flags are."""

    OKAY = "OKAY"
    WARNING = "WARNING"
    ERROR = "ERROR"

class SequencerState(enum.Enum):
    """Where a sequencer is in a run."""

    IDLE = "IDLE"
    ARMED = "ARMED"
    RUNNING = "RUNNING"
    Q1_STOPPED = "Q1_STOPPED"
    """The program has ended; the real-time part is still finishing."""
    STOPPED = "STOPPED"

class AcquisitionProtocol(enum.Enum):
    """What an acquisition measures, as qblox-scheduler names it."""

    SSB_INTEGRATION_COMPLEX = "SSBIntegrationComplex"
    NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION = "NumericalSeparatedWeightedIntegration"
    THRESHOLDED_IQ_INTEGRATION = "ThresholdedIQIntegration"
    TRACE = "Trace"
    TRIGGER_COUNT = "TriggerCount"
    THRESHOLDED_TRIGGER_COUNT = "ThresholdedTriggerCount"
    TIMETAG = "Timetag"
    TIMETAG_TRACE = "TimetagTrace"

class BinMode(enum.Enum):
    """What repeating the schedule does to an acquisition."""

    AVERAGE = "average"
    """All repetitions are averaged into one bin."""
    APPEND = "append"
    """Each repetition has a bin of its own."""
    DISTRIBUTION = "distribution"
    """A count of triggers: one bin for each count, holding how many times it was reached."""

class SpiModuleType(enum.Enum):
    """The kind of a module in an SPI rack."""

    S4G = "S4g"
    """Four current sources."""
    D5A = "D5a"
    """Sixteen voltage sources."""

class Span(enum.Enum):
    """The range of a DAC of an SPI rack."""

    RANGE_MAX_UNI = "range_max_uni"
    """Of an S4g: 0 to 50 mA."""
    RANGE_MAX_BI = "range_max_bi"
    """Of an S4g: -50 to 50 mA."""
    RANGE_MIN_BI = "range_min_bi"
    """Of an S4g: -25 to 25 mA."""
    RANGE_4V_UNI = "range_4V_uni"
    """Of a D5a: 0 to 4 V."""
    RANGE_4V_BI = "range_4V_bi"
    """Of a D5a: -4 to 4 V."""
    RANGE_8V_UNI = "range_8V_uni"
    """Of a D5a: 0 to 8 V."""
    RANGE_8V_BI = "range_8V_bi"
    """Of a D5a: -8 to 8 V."""
    RANGE_2V_BI = "range_2V_bi"
    """Of a D5a: -2 to 2 V."""

class PhaseDirection(enum.Enum):
    """Where a transmon's drive carrier goes by a positive phase shift."""

    AHEAD = "ahead"
    BEHIND = "behind"

class ModuleType(enum.Enum):
    """The kind of a module of the twin's cluster."""

    QCM = "qcm"
    QCM_RF = "qcm-rf"
    QRM = "qrm"
    QRM_RF = "qrm-rf"
    QTM = "qtm"

# Documents: the formats of qblox-scheduler, read whole.

@final
class HardwareConfig:
    """A qblox-scheduler hardware configuration (`QbloxHardwareCompilationConfig`)."""

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "HardwareConfig":
        """Reads a dict of plain values, as `to_dict` gives them."""
    @classmethod
    def from_json(cls, text: str) -> "HardwareConfig":
        """Reads JSON text."""
    @classmethod
    def from_yaml(cls, text: str) -> "HardwareConfig":
        """Reads YAML text; the tags qblox-scheduler writes for its Python classes are ignored."""
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "HardwareConfig":
        """Reads a file by its extension: `.json`, `.yaml` or `.yml`."""
    def to_dict(self) -> dict[str, Any]:
        """Its plain values: dicts, lists, numbers and text."""
    def to_json(self) -> str:
        """JSON text, which `from_json` reads."""
    def __hash__(self) -> int: ...

@final
class DeviceConfig:
    """A qblox-scheduler device configuration: the qubits and what it takes to do a gate on each."""

    def __init__(
        self, *, name: str = "", scheduling_strategy: SchedulingStrategy = SchedulingStrategy.ASAP
    ) -> None:
        """A device of no qubits, which compiles a schedule of pulses alone."""
    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "DeviceConfig": ...
    @classmethod
    def from_json(cls, text: str) -> "DeviceConfig": ...
    @classmethod
    def from_yaml(cls, text: str) -> "DeviceConfig":
        """Reads YAML text."""
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "DeviceConfig": ...
    def to_dict(self) -> dict[str, Any]:
        """Its plain values: dicts, lists, numbers and text."""
    def to_json(self) -> str:
        """JSON text, which `from_json` reads."""
    def __hash__(self) -> int: ...
    @property
    def name(self) -> str: ...
    @property
    def scheduling_strategy(self) -> SchedulingStrategy: ...
    @property
    def elements(self) -> list[str]:
        """The names of its qubits."""

@final
class Schedule:
    """A schedule of gates and pulse-level operations, without times."""

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "Schedule": ...
    @classmethod
    def from_json(cls, text: str) -> "Schedule": ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "Schedule": ...
    def to_dict(self) -> dict[str, Any]:
        """Its plain values: dicts, lists, numbers and text."""
    def to_json(self) -> str:
        """JSON text, which `from_json` reads."""
    def __hash__(self) -> int: ...
    @property
    def name(self) -> str: ...
    @property
    def repetitions(self) -> int:
        """How many times the whole schedule is run."""
    def with_repetitions(self, repetitions: int) -> "Schedule":
        """A copy that is run `repetitions` times, at least once."""

@final
class TimedOperation:
    """An operation of a timed schedule, and when it starts."""

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "TimedOperation": ...
    @classmethod
    def from_json(cls, text: str) -> "TimedOperation": ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "TimedOperation": ...
    def to_dict(self) -> dict[str, Any]:
        """Its plain values: dicts, lists, numbers and text."""
    def to_json(self) -> str:
        """JSON text, which `from_json` reads."""
    def __hash__(self) -> int: ...
    @property
    def time(self) -> float:
        """Seconds from the start of a repetition."""
    @property
    def duration(self) -> float:
        """Seconds it lasts; 0 for one that happens at an instant."""

@final
class TimedSchedule:
    """What to play and acquire, and when. It names no instrument."""

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "TimedSchedule": ...
    @classmethod
    def from_json(cls, text: str) -> "TimedSchedule": ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "TimedSchedule": ...
    def to_dict(self) -> dict[str, Any]:
        """Its plain values: dicts, lists, numbers and text."""
    def to_json(self) -> str:
        """JSON text, which `from_json` reads."""
    def __hash__(self) -> int: ...
    @property
    def name(self) -> str: ...
    @property
    def repetitions(self) -> int:
        """How many times the whole schedule is run."""
    @property
    def clocks(self) -> dict[str, float]:
        """The frequency, in hertz, of each clock an operation is on."""
    @property
    def duration(self) -> float:
        """Seconds from the start of a repetition until its last operation ends."""
    @property
    def operations(self) -> list[TimedOperation]:
        """Its operations, in the order it has them; made on each access."""
    def with_repetitions(self, repetitions: int) -> "TimedSchedule":
        """A copy that is run `repetitions` times, at least once."""

@final
class ClusterInstructions:
    """What one cluster is set up and run with."""

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "ClusterInstructions": ...
    @classmethod
    def from_json(cls, text: str) -> "ClusterInstructions": ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "ClusterInstructions": ...
    def to_dict(self) -> dict[str, Any]:
        """Its plain values: dicts, lists, numbers and text."""
    def to_json(self) -> str:
        """JSON text, which `from_json` reads."""
    def __hash__(self) -> int: ...
    @property
    def repetitions(self) -> int:
        """How many times the schedule is run."""

@final
class CompiledInstructions:
    """Everything needed to run a schedule: each cluster's instructions, and the settings of the
    instruments rfqontrol does not drive."""

    @classmethod
    def from_dict(cls, data: dict[str, Any]) -> "CompiledInstructions": ...
    @classmethod
    def from_json(cls, text: str) -> "CompiledInstructions": ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "CompiledInstructions": ...
    def to_dict(self) -> dict[str, Any]:
        """Its plain values: dicts, lists, numbers and text."""
    def to_json(self) -> str:
        """JSON text, which `from_json` reads."""
    def __hash__(self) -> int: ...
    @property
    def clusters(self) -> dict[str, ClusterInstructions]:
        """Each cluster's instructions, by the cluster's name. The same objects on each access."""
    @property
    def generic(self) -> dict[str, float]:
        """What to set the local oscillators outside the clusters to, which rfqontrol does not
        drive: by the oscillator's name, a dot, and what is set, such as `lo0.frequency`."""

# Compiling.

def convert_to_schedule(
    program: str,
    *,
    inputs: abc.Mapping[str, bool | int | float | abc.Sequence[Any]] | None = None,
    includes: abc.Mapping[str, str] | None = None,
    time_step: float | None = None,
    repetitions: int | None = None,
) -> Schedule:
    """Converts an OpenQASM 3 program to a schedule of gates, run `repetitions` times (once if
    None).

    `inputs` is the value of each `input` of the program, by name; an array is a list, with a
    list in it for each dimension after the first, and a duration is a number of seconds.
    `includes` is the text of each file the program includes, by the name it is included as.
    `time_step` is how long `1dt` is, in seconds.
    """

def compile_program(
    program: str,
    device_config: DeviceConfig,
    hardware_config: HardwareConfig,
    repetitions: int = 1,
    *,
    inputs: abc.Mapping[str, bool | int | float | abc.Sequence[Any]] | None = None,
    includes: abc.Mapping[str, str] | None = None,
    time_step: float | None = None,
) -> CompiledInstructions:
    """Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.

    `inputs`, `includes` and `time_step` are as for `convert_to_schedule`.
    """

def compile_to_device(schedule: Schedule, device_config: DeviceConfig) -> TimedSchedule:
    """Compiles a schedule of gates and pulse-level operations to a timed schedule."""

def compile(schedule: TimedSchedule, hardware_config: HardwareConfig) -> CompiledInstructions:
    """Compiles a timed schedule for the Qblox clusters of a hardware configuration."""

# A cluster.

@final
class Waveform:
    """Samples a program plays, or integrates an input against."""

    def __init__(self, *, data: abc.Sequence[float], index: int | None = None) -> None: ...
    @property
    def data(self) -> tuple[float, ...]:
        """Each from -1 to 1."""
    @property
    def index(self) -> int | None:
        """The number the program refers to it by; the cluster picks one if there is none."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Waveform": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Waveform": ...
    def __hash__(self) -> int: ...

@final
class AcquisitionSpec:
    """Room for what a program acquires."""

    def __init__(self, *, num_bins: int, index: int | None = None) -> None: ...
    @property
    def num_bins(self) -> int: ...
    @property
    def index(self) -> int | None:
        """The number the program refers to it by; the cluster picks one if there is none."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "AcquisitionSpec": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "AcquisitionSpec": ...
    def __hash__(self) -> int: ...

@final
class Sequence:
    """What one sequencer runs, as in the sequence files of qblox-instruments.

    A program that is not ASCII, a name a cluster cannot hold or a sample outside -1 to 1 is
    refused where the sequence is made.
    """

    def __init__(
        self,
        *,
        program: str,
        waveforms: abc.Mapping[str, Waveform] = {},
        weights: abc.Mapping[str, Waveform] = {},
        acquisitions: abc.Mapping[str, AcquisitionSpec] = {},
    ) -> None: ...
    @property
    def program(self) -> str:
        """Q1ASM source."""
    @property
    def waveforms(self) -> dict[str, Waveform]: ...
    @property
    def weights(self) -> dict[str, Waveform]: ...
    @property
    def acquisitions(self) -> dict[str, AcquisitionSpec]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Sequence": ...
    @classmethod
    def from_json(cls, text: str) -> "Sequence":
        """Reads the JSON of a sequence file."""
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "Sequence":
        """Reads a sequence file."""
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Sequence": ...
    def __hash__(self) -> int: ...

@final
class ScpiVersion:
    """The version of the SCPI command set a cluster's firmware speaks."""

    def __init__(self, *, major: int, minor: int) -> None: ...
    @property
    def major(self) -> int: ...
    @property
    def minor(self) -> int: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ScpiVersion": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ScpiVersion": ...
    def __hash__(self) -> int: ...

@final
class Identity:
    """A cluster's answer to `*IDN?`."""

    def __init__(
        self,
        *,
        manufacturer: str,
        model: str,
        serial: str | None,
        firmware_version: str | None,
        scpi_version: ScpiVersion,
    ) -> None: ...
    @property
    def manufacturer(self) -> str: ...
    @property
    def model(self) -> str: ...
    @property
    def serial(self) -> str | None: ...
    @property
    def firmware_version(self) -> str | None: ...
    @property
    def scpi_version(self) -> ScpiVersion: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Identity": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Identity": ...
    def __hash__(self) -> int: ...

@final
class Module:
    """A module in one of a cluster's slots."""

    def __init__(self, *, slot: int, model: str, is_rf: bool) -> None: ...
    @property
    def slot(self) -> int: ...
    @property
    def model(self) -> str:
        """As the cluster names it, such as `cluster_qcm`."""
    @property
    def is_rf(self) -> bool: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Module": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Module": ...
    def __hash__(self) -> int: ...

@final
class SequencerStatus:
    """A sequencer's status."""

    def __init__(
        self,
        *,
        status: SequencerStatuses,
        state: SequencerState,
        exit_code: int,
        info_flags: abc.Sequence[str],
        warn_flags: abc.Sequence[str],
        err_flags: abc.Sequence[str],
        log: str,
    ) -> None: ...
    @property
    def status(self) -> SequencerStatuses: ...
    @property
    def state(self) -> SequencerState: ...
    @property
    def exit_code(self) -> int: ...
    @property
    def info_flags(self) -> tuple[str, ...]: ...
    @property
    def warn_flags(self) -> tuple[str, ...]: ...
    @property
    def err_flags(self) -> tuple[str, ...]: ...
    @property
    def log(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SequencerStatus": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SequencerStatus": ...
    def __hash__(self) -> int: ...

@final
class ScopePath:
    """The raw input of one path."""

    def __init__(self, *, data: abc.Sequence[float], is_out_of_range: bool, avg_cnt: int) -> None: ...
    @property
    def data(self) -> tuple[float, ...]:
        """Each sample from -1 to 1, averaged over `avg_cnt` traces."""
    @property
    def is_out_of_range(self) -> bool: ...
    @property
    def avg_cnt(self) -> int: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ScopePath": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ScopePath": ...
    def __hash__(self) -> int: ...

@final
class Scope:
    """The raw input traces."""

    def __init__(self, *, path0: ScopePath, path1: ScopePath) -> None: ...
    @property
    def path0(self) -> ScopePath: ...
    @property
    def path1(self) -> ScopePath: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Scope": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Scope": ...
    def __hash__(self) -> int: ...

@final
class Integration:
    """The integrated input of each path, averaged over the bin's acquisitions.

    Of a QTM, `path0` is how many triggers a window counted and `path1` the time of its time tag.
    """

    def __init__(self, *, path0: abc.Sequence[float], path1: abc.Sequence[float]) -> None: ...
    @property
    def path0(self) -> tuple[float, ...]: ...
    @property
    def path1(self) -> tuple[float, ...]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Integration": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Integration": ...
    def __hash__(self) -> int: ...

@final
class Bins:
    """One entry per bin. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0."""

    def __init__(
        self, *, integration: Integration, threshold: abc.Sequence[float], avg_cnt: abc.Sequence[int]
    ) -> None: ...
    @property
    def integration(self) -> Integration: ...
    @property
    def threshold(self) -> tuple[float, ...]: ...
    @property
    def avg_cnt(self) -> tuple[int, ...]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Bins": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Bins": ...
    def __hash__(self) -> int: ...

@final
class AcquisitionData:
    """What one acquisition of a sequencer holds: its scope traces and its bins."""

    def __init__(self, *, scope: Scope, bins: Bins) -> None: ...
    @property
    def scope(self) -> Scope: ...
    @property
    def bins(self) -> Bins: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "AcquisitionData": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "AcquisitionData": ...
    def __hash__(self) -> int: ...

@final
class Acquisition:
    """One named acquisition of a sequencer."""

    def __init__(self, *, index: int, acquisition: AcquisitionData) -> None: ...
    @property
    def index(self) -> int: ...
    @property
    def acquisition(self) -> AcquisitionData: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Acquisition": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Acquisition": ...
    def __hash__(self) -> int: ...

@final
class Distribution:
    """How many repetitions counted each number of triggers; a count that none had is left out."""

    def __init__(self, *, counts: abc.Sequence[int], occurrences: abc.Sequence[int]) -> None: ...
    @property
    def counts(self) -> tuple[int, ...]: ...
    @property
    def occurrences(self) -> tuple[int, ...]:
        """How many repetitions had each count; as many as there are counts."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Distribution": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Distribution": ...
    def __hash__(self) -> int: ...

Values = tuple[complex, ...] | tuple[float, ...] | tuple[tuple[float, ...], ...] | Distribution

@final
class AcquisitionResult:
    """What the acquisitions of one label measured. A value nothing was acquired for is NaN."""

    def __init__(
        self,
        *,
        protocol: AcquisitionProtocol,
        bin_mode: BinMode,
        repetitions: int,
        values: abc.Sequence[complex] | abc.Sequence[float] | abc.Sequence[abc.Sequence[float]] | Distribution,
    ) -> None: ...
    @property
    def protocol(self) -> AcquisitionProtocol: ...
    @property
    def bin_mode(self) -> BinMode: ...
    @property
    def repetitions(self) -> int:
        """How many repetitions `values` holds: 1 if they were averaged into one."""
    @property
    def values(self) -> Values:
        """Complex numbers for an integration; floats for a thresholded acquisition, a count of
        triggers or a time tag (nanoseconds); a tuple of floats for each window of a trace of
        time tags; a `Distribution` of a count of triggers that is not averaged."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "AcquisitionResult": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "AcquisitionResult": ...
    def __hash__(self) -> int: ...

def join_bits(results: abc.Mapping[str, AcquisitionResult], register: str) -> list[int]:
    """Joins the bits of a register into one number for each repetition: bit `k` of the number is
    what `register[k]` was measured as. A bit that was not measured into is 0."""

@final
class Cluster:
    """An open connection to a Qblox cluster.

    Calls from several threads run one at a time. Close it when done, or use it in a `with`
    statement.
    """

    @staticmethod
    def connect(address: str, timeout: float = 10.0) -> "Cluster":
        """Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to
        5025). `timeout`, in seconds, bounds the connection attempt and every later exchange."""
    def close(self) -> None:
        """Closes the connection. Closing twice does nothing; any other call after it fails."""
    def __enter__(self) -> "Cluster": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...
    def get_identity(self) -> Identity:
        """What the cluster said it is when it was connected to."""
    def get_modules(self) -> dict[int, Module]:
        """The modules that were in the cluster when it was connected to, by slot."""
    def check_error_queue(self) -> None:
        """Empties the cluster's error queue, raising if it held anything."""
    def upload_sequence(self, slot: int, sequencer: int, sequence: Sequence) -> None:
        """Replaces the sequence of a sequencer."""
    def arm_sequencer(self, slot: int, sequencer: int) -> None:
        """Readies a sequencer to start. What it acquired before is kept until
        `delete_acquisition_data`."""
    def start_sequencer(self, slot: int, sequencer: int) -> None:
        """Starts an armed sequencer."""
    def stop_sequencer(self, slot: int, sequencer: int) -> None:
        """Stops a sequencer."""
    def start_all_sequencers(self) -> None:
        """Starts every armed sequencer of every module together."""
    def stop_all_sequencers(self) -> None:
        """Stops every sequencer of every module, armed ones included."""
    def delete_acquisition_data(self, slot: int, sequencer: int) -> None:
        """Clears what a sequencer acquired, keeping its acquisitions."""
    def store_scope_acquisition(self, slot: int, sequencer: int, name: str) -> None:
        """Moves the trace the module's scope recorded into an acquisition of a sequencer."""
    def get_sequencer_status(self, slot: int, sequencer: int) -> SequencerStatus:
        """A sequencer's status."""
    def wait_for_sequencer(self, slot: int, sequencer: int, timeout: float = 10.0) -> SequencerStatus:
        """Waits until a sequencer is no longer running, and returns its status then. Raises with
        kind `TIMEOUT` if it is still running after `timeout` seconds."""
    def get_acquisitions(self, slot: int, sequencer: int) -> dict[str, Acquisition]:
        """Everything a sequencer acquired, by acquisition name."""
    def prepare(self, instructions: ClusterInstructions) -> None:
        """Sets the cluster up to run instructions: its settings, and each sequencer's program,
        waveforms, weights and acquisitions."""
    def start(self, instructions: ClusterInstructions) -> None:
        """Starts the sequencers of prepared instructions together. Anything still running on the
        cluster is stopped first, and what the sequencers acquired before is cleared."""
    def wait_done(self, instructions: ClusterInstructions, timeout: float = 10.0) -> None:
        """Waits until every sequencer of the instructions has stopped. Raises if one is still
        running after `timeout` seconds, or stopped on an error."""
    def get_results(self, instructions: ClusterInstructions) -> dict[str, AcquisitionResult]:
        """What a run of the instructions measured, by acquisition label. Call it after
        `wait_done`."""
    def set_reference_source(self, is_internal: bool) -> None:
        """Takes the 10 MHz reference from the cluster's own clock, or from its reference input."""
    def set_module_parameter(
        self, slot: int, parameter: ModuleParameter, index: int, value: float
    ) -> None:
        """Sets a setting of a module that is one number. `index` says which output, input or
        oscillator of the module."""
    def get_module_parameter(self, slot: int, parameter: ModuleParameter, index: int) -> float:
        """A setting of a module, as `set_module_parameter` sets it."""
    def get_sequencer_config(self, slot: int, sequencer: int) -> dict[str, Any]:
        """The whole configuration of a sequencer, as the cluster keeps it: its own JSON."""
    def update_sequencer_config(self, slot: int, sequencer: int, changes: dict[str, Any]) -> None:
        """Sets some values of a sequencer's configuration and leaves the rest as it is. Each key
        of `changes` is a JSON pointer into the configuration, such as '/awg/0/nco/freq_hz'."""
    def get_channel_map(self, slot: int, sequencer: int) -> tuple[tuple[int, ...], tuple[int, ...]]:
        """The outputs a sequencer's paths are connected to: those of path 0 (I) and of path 1 (Q)."""
    def set_channel_map(
        self, slot: int, sequencer: int, channel_map: abc.Sequence[abc.Sequence[int]]
    ) -> None:
        """Connects a sequencer's paths to the module's outputs; `((), ())` disconnects it."""
    def get_acquisition_channel_map(
        self, slot: int, sequencer: int
    ) -> tuple[tuple[int, ...], tuple[int, ...]]:
        """The inputs a sequencer's acquisition paths are connected to. Readout modules only."""
    def set_acquisition_channel_map(
        self, slot: int, sequencer: int, channel_map: abc.Sequence[abc.Sequence[int]]
    ) -> None:
        """Connects a sequencer's acquisition paths to the module's inputs. Readout modules only."""
    def get_scope_config(self, slot: int) -> dict[str, Any]:
        """The configuration of a readout module's scope, which records raw input: its own JSON."""
    def update_scope_config(self, slot: int, changes: dict[str, Any]) -> None:
        """Sets some values of a scope's configuration, as `update_sequencer_config` does."""
    def get_io_channel_config(self, slot: int, channel: int) -> dict[str, Any]:
        """The configuration of a channel of a QTM: its own JSON."""
    def update_io_channel_config(self, slot: int, channel: int, changes: dict[str, Any]) -> None:
        """Sets some values of the configuration of a channel of a QTM and leaves the rest as it
        is. Each key of `changes` is the name of a value, such as 'out_mode'."""
    def get_io_channel_scope_data(self, slot: int, channel: int) -> list[Any]:
        """What the scope of a channel of a QTM recorded since it was last read."""

# An SPI rack.

@final
class Ramp:
    """How a DAC ramps: in steps of at most `max_step` amperes or volts, `rate` of them a second."""

    def __init__(self, *, rate: float, max_step: float) -> None: ...
    @property
    def rate(self) -> float:
        """Steps a second, above 0."""
    @property
    def max_step(self) -> float:
        """Amperes or volts, above 0."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Ramp": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Ramp": ...
    def __hash__(self) -> int: ...

@final
class SpiRack:
    """An open connection to a Qblox SPI rack.

    Every call raises RfqontrolError if the rack refuses it, does not answer in time or is closed.
    """

    @staticmethod
    def connect(port: str, timeout: float = 1.0) -> "SpiRack":
        """Opens the serial port of the rack's controller and unlocks it.

        `timeout`, in seconds and above 0, is how long the rack has to answer anything asked of
        it. A rack takes one connection at a time. A port that starts with `socket://`, as
        `socket://127.0.0.1:5026` does, is the TCP socket of an emulated rack.
        """
    def close(self) -> None:
        """Closes the port. What the rack outputs stays as it is.

        Waits for a ramp that is under way; `stop_ramp` first closes at once.
        """
    def __enter__(self) -> "SpiRack": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...
    def get_firmware_version(self) -> str:
        """The version of the firmware of the controller, such as "v1.6"."""
    def get_temperature(self) -> float:
        """The temperature of the controller, in degrees Celsius."""
    def get_battery_voltages(self) -> tuple[float, float]:
        """The positive and the negative battery voltage, in volts."""
    def add_spi_module(self, address: int, module_type: SpiModuleType) -> None:
        """Says what module is at an address, 1 to 15. Its DACs are read and not changed.

        A rack cannot tell an S4g from a D5a: check the type against the module.
        """
    def get_modules(self) -> dict[int, SpiModuleType]:
        """The modules that were added, by address."""
    def set_current(self, module: int, dac: int, current: float) -> None:
        """Sets the current of a DAC of an S4g, in amperes, within its span.

        Returns when the DAC has read it back, after its ramp if it has one. A ramp that is
        stopped with `stop_ramp` raises an error of the kind 'stopped'; Ctrl-C stops it and
        raises KeyboardInterrupt, when the main thread is in a call on the rack. The DAC then
        stays at the step it is on.
        """
    def get_current(self, module: int, dac: int) -> float:
        """Reads the current a DAC of an S4g outputs, in amperes."""
    def set_voltage(self, module: int, dac: int, voltage: float) -> None:
        """Sets the voltage of a DAC of a D5a, in volts, within its span.

        Returns when the DAC has read it back, after its ramp if it has one, which is stopped
        as that of `set_current` is.
        """
    def get_voltage(self, module: int, dac: int) -> float:
        """Reads the voltage a DAC of a D5a outputs, in volts."""
    def set_span(self, module: int, dac: int, span: Span) -> None:
        """Changes the span of a DAC, keeping what it outputs."""
    def get_span(self, module: int, dac: int) -> Span:
        """Reads the span of a DAC."""
    def get_stepsize(self, module: int, dac: int) -> float:
        """The smallest change a DAC makes in its span, in amperes or volts."""
    def set_ramp(self, module: int, dac: int, ramp: Ramp) -> None:
        """Makes a DAC go to each new value by a ramp. A rate that takes more than a day to cross
        the widest span of the module is taken for a mistake, and refused."""
    def clear_ramp(self, module: int, dac: int) -> None:
        """Makes a DAC go to each new value at once, which is how it starts."""
    def get_ramp(self, module: int, dac: int) -> Ramp | None:
        """The ramp of a DAC; None if it has none."""
    def set_dacs_zero(self) -> None:
        """Sets every DAC of every module that was added to 0, each by its ramp if it has one.

        It is stopped as a whole: the DACs it had not come to are as they were.
        """
    def stop_ramp(self) -> None:
        """Stops the ramp that is under way, if one is, from another thread than the one that
        ramps. The DAC stays at the step it is on, and the call that ramps raises an error of the
        kind 'stopped'. Does nothing if no ramp is under way.
        """
    def is_ramping(self) -> bool:
        """Whether a call that ramps is under way: a set of a DAC with a ramp, or `set_dacs_zero`."""

# The twin.

@final
class Transmon:
    """A fixed-frequency transmon, as it is, not as its calibration finds it."""

    def __init__(
        self,
        *,
        frequency: float,
        anharmonicity: float,
        rabi_frequency: float,
        t1: float,
        t2: float,
        phase_direction: PhaseDirection = PhaseDirection.BEHIND,
    ) -> None: ...
    @property
    def frequency(self) -> float:
        """Of the transition from |0> to |1>, in Hz."""
    @property
    def anharmonicity(self) -> float:
        """The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0."""
    @property
    def rabi_frequency(self) -> float:
        """The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip."""
    @property
    def t1(self) -> float:
        """The relaxation time, in seconds."""
    @property
    def t2(self) -> float:
        """The dephasing time, in seconds: at most twice `t1`."""
    @property
    def phase_direction(self) -> PhaseDirection:
        """Where its drive's carrier goes by a positive phase shift."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Transmon": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Transmon": ...
    def __hash__(self) -> int: ...

@final
class Resonator:
    """A transmon's readout resonator, a hanger on its feedline.

    Its dip moves with its transmon's level, and towards its bare frequency as the readout grows
    stronger.
    """

    def __init__(
        self,
        *,
        frequency: float,
        dispersive_shift: float,
        bare_frequency: float,
        critical_amplitude: float,
        internal_quality: float,
        coupling_quality: float,
    ) -> None: ...
    @property
    def frequency(self) -> float:
        """Of its dip with its transmon in |0>, at a weak readout, in Hz."""
    @property
    def dispersive_shift(self) -> float:
        """The shift of its dip, in Hz, with its transmon in |1>; twice that in |2>."""
    @property
    def bare_frequency(self) -> float:
        """Of its dip at a readout too strong for the transmon to shift it, in Hz."""
    @property
    def critical_amplitude(self) -> float:
        """The amplitude at the chip at which its dip is half way to its bare frequency."""
    @property
    def internal_quality(self) -> float: ...
    @property
    def coupling_quality(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Resonator": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Resonator": ...
    def __hash__(self) -> int: ...

@final
class Coupler:
    """A flux-tunable coupler: a transmon of a SQUID between two transmons."""

    def __init__(
        self,
        *,
        transmons: abc.Sequence[str],
        max_frequency: float,
        anharmonicity: float,
        couplings: abc.Sequence[float],
        flux_per_amplitude: float,
        asymmetry: float = 0.0,
        direct_coupling: float = 0.0,
        t1: float | None = None,
        t2: float | None = None,
        flux_offset: float = 0.0,
        flux_per_current: float = 0.0,
    ) -> None: ...
    @property
    def transmons(self) -> tuple[str, str]:
        """The names of the two transmons it couples."""
    @property
    def max_frequency(self) -> float:
        """Of its transition from |0> to |1> at zero flux, in Hz."""
    @property
    def asymmetry(self) -> float:
        """Of its SQUID's junctions: the part of its Josephson energy left at half a flux
        quantum, from 0 to 1; 0 for a symmetric SQUID."""
    @property
    def anharmonicity(self) -> float:
        """In Hz; negative for a transmon."""
    @property
    def couplings(self) -> tuple[float, float]:
        """Its exchange coupling to each of its transmons, in their order, in Hz."""
    @property
    def direct_coupling(self) -> float:
        """The exchange coupling between its transmons themselves, in Hz. A chip sets it to cancel
        the ZZ the coupler gives them where it idles."""
    @property
    def t1(self) -> float | None:
        """Its relaxation time, in seconds; None if it does not decay."""
    @property
    def t2(self) -> float | None:
        """Its dephasing time, in seconds; given with its `t1`, and at most twice it."""
    @property
    def flux_offset(self) -> float:
        """Its flux, in flux quanta, without a current or a pulse."""
    @property
    def flux_per_current(self) -> float:
        """The flux, in flux quanta, of an ampere of DC current."""
    @property
    def flux_per_amplitude(self) -> float:
        """The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Coupler": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Coupler": ...
    def __hash__(self) -> int: ...

@final
class Chip:
    """A chip: its transmons and their resonators, by transmon name, and its couplers."""

    def __init__(
        self,
        *,
        transmons: abc.Mapping[str, Transmon],
        resonators: abc.Mapping[str, Resonator],
        couplers: abc.Mapping[str, Coupler] = {},
        static_zz: bool = True,
        noise_seed: int | None = None,
        flux_phase_bins: int | None = None,
    ) -> None: ...
    @property
    def transmons(self) -> dict[str, Transmon]:
        """Each transmon, by name."""
    @property
    def resonators(self) -> dict[str, Resonator]:
        """The resonator of each transmon, by the transmon's name."""
    @property
    def couplers(self) -> dict[str, Coupler]:
        """Each coupler, by name, between two of the transmons; one to a pair."""
    @property
    def static_zz(self) -> bool:
        """Whether two driven transmons pick up the static ZZ of the parked coupler between them,
        which plays them together."""
    @property
    def noise_seed(self) -> int | None:
        """Seeds which level each reading finds and the noise on it, so that a run reads the same
        each time; fresh for each twin if None."""
    @property
    def flux_phase_bins(self) -> int | None:
        """How many bins a turn of a flux pulse's carrier phase is rounded to, from 4 to 2**20, so
        that the pulses of shots whose phases run on share what they play; None leaves them exact."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Chip": ...
    @classmethod
    def from_toml(cls, text: str) -> "Chip": ...
    @classmethod
    def from_json(cls, text: str) -> "Chip": ...
    @classmethod
    def from_yaml(cls, text: str) -> "Chip": ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "Chip":
        """Reads a file of JSON, YAML or TOML, by its extension."""
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Chip": ...
    def __hash__(self) -> int: ...

@final
class Connector:
    """An RF output or input of a module of a cluster, and the gain of the cable on it."""

    def __init__(self, *, component: str, slot: int, index: int, gain: float = 0.0) -> None: ...
    @property
    def component(self) -> str:
        """The name of the cluster."""
    @property
    def slot(self) -> int:
        """The slot of the module, from 1 to 20."""
    @property
    def index(self) -> int:
        """The index of the output or the input on the module."""
    @property
    def gain(self) -> float:
        """The gain of the cable in dB, attenuators and amplifiers together."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Connector": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Connector": ...
    def __hash__(self) -> int: ...

@final
class Feedline:
    """A readout feedline: the resonators hanging on it, and where it meets the cluster."""

    def __init__(
        self,
        *,
        transmons: abc.Sequence[str],
        source: Connector,
        sink: Connector,
        noise: float = 0.0,
        delay: int = 0,
    ) -> None: ...
    @property
    def transmons(self) -> tuple[str, ...]:
        """The names of the transmons whose resonators hang on it; at least one."""
    @property
    def source(self) -> Connector:
        """The output that drives it, with its gain to the chip."""
    @property
    def sink(self) -> Connector:
        """The input it reaches, with its gain from the chip."""
    @property
    def noise(self) -> float:
        """The standard deviation of the I, and of the Q, that the input averages over a
        microsecond, in full-scale units, before the module's attenuation; 0 or more."""
    @property
    def delay(self) -> int:
        """The time of flight from its output to its input, in ns; 0 or more."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Feedline": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Feedline": ...
    def __hash__(self) -> int: ...

@final
class FluxLine:
    """A coupler's flux line: the output that drives it, through a mixer if the output is RF."""

    def __init__(self, *, port: Connector, mixer_frequency: float | None = None) -> None: ...
    @property
    def port(self) -> Connector:
        """The output, with its gain to the chip."""
    @property
    def mixer_frequency(self) -> float | None:
        """The frequency of the local oscillator that mixes an RF output down, in Hz; None for a
        baseband output."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "FluxLine": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "FluxLine": ...
    def __hash__(self) -> int: ...

@final
class BiasLine:
    """A coupler's DC bias: an output of a module of an SPI rack, whose current it takes."""

    def __init__(
        self, *, component: str, module: int, dac: int, resistance: float | None = None
    ) -> None: ...
    @property
    def component(self) -> str:
        """The name of the rack."""
    @property
    def module(self) -> int:
        """The module's address in the rack, from 1 to 15."""
    @property
    def dac(self) -> int:
        """The output's index on the module."""
    @property
    def resistance(self) -> float | None:
        """The resistance, in ohms, that turns the voltage of a D5a into a current; None on an
        S4g, which drives a current."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "BiasLine": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "BiasLine": ...
    def __hash__(self) -> int: ...

@final
class Wiring:
    """How the instruments are wired to the chip."""

    def __init__(
        self,
        *,
        drives: abc.Mapping[str, Connector],
        feedlines: abc.Sequence[Feedline],
        fluxes: abc.Mapping[str, FluxLine] = {},
        biases: abc.Mapping[str, BiasLine] = {},
    ) -> None: ...
    @property
    def drives(self) -> dict[str, Connector]:
        """The output that drives each transmon's drive line, by transmon name."""
    @property
    def feedlines(self) -> tuple[Feedline, ...]:
        """Each readout feedline."""
    @property
    def fluxes(self) -> dict[str, FluxLine]:
        """The flux line of each coupler, by coupler name."""
    @property
    def biases(self) -> dict[str, BiasLine]:
        """The DC bias of each coupler, by coupler name."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Wiring": ...
    @classmethod
    def from_toml(cls, text: str) -> "Wiring": ...
    @classmethod
    def from_json(cls, text: str) -> "Wiring": ...
    @classmethod
    def from_yaml(cls, text: str) -> "Wiring": ...
    @classmethod
    def from_file(cls, path: str | os.PathLike[str]) -> "Wiring":
        """Reads a file of JSON, YAML or TOML, by its extension."""
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Wiring": ...
    def __hash__(self) -> int: ...

@final
class Twin:
    """A twin that runs until it is stopped: a chip behind an emulated cluster and SPI racks."""

    @staticmethod
    def start(
        chip: Chip,
        wiring: Wiring,
        *,
        cluster: str = "cluster",
        port: int | None = None,
        seed: int | None = None,
        modules: abc.Mapping[int, ModuleType] | None = None,
        idn: str | None = None,
    ) -> "Twin":
        """Starts a twin of a chip and the wiring of the instruments to it.

        `cluster` is the name the wiring calls the cluster by, `port` the cluster's TCP port (any
        free one if None), `seed` seeds its noise, `modules` adds modules to the cluster by slot,
        and `idn` is what it answers to `*IDN?`.
        """
    @property
    def cluster_address(self) -> str:
        """The cluster's address, `HOST:PORT`, which `Cluster.connect` takes."""
    @property
    def rack_addresses(self) -> dict[str, str]:
        """Each SPI rack's port by name, `socket://HOST:PORT`, which `SpiRack.connect` takes."""
    def stop(self) -> None:
        """Stops its instruments. Stopping twice does nothing."""
    def __enter__(self) -> "Twin": ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> None: ...
