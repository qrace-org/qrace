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

# Every class here is frozen. Those made by keyword check what they are given as they are made:
# a value of the wrong type or an unknown keyword is a TypeError, and a value out of range an
# ControlError of the kind INVALID_INPUT. `from_dict` and the other readers raise the latter
# for anything wrong in what they read. `replace` makes a copy with some fields changed, checked
# as the constructor checks. Two are equal if their fields are, NaN included, and pickling and
# copying make them again by their constructor.

import enum
import os
from collections import abc
from types import TracebackType
from typing import Any, TypeAlias, final

from qrace.control.errors import Detail

class ErrorKind(enum.Enum):
    """What kind of failure a `ControlError` is."""

    CONNECTION = "connection"
    TIMEOUT = "timeout"
    PROTOCOL = "protocol"
    INSTRUMENT = "instrument"
    UNSUPPORTED = "unsupported"
    INVALID_INPUT = "invalid_input"
    STOPPED = "stopped"
    INTERNAL = "internal"

class ControlError(Exception):
    """Raised by every failing call."""

    kind: ErrorKind
    reason: str
    """The message without the kind of error and the place it starts with."""
    detail: Detail | None
    """What a program is refused for, in parts, one of `qrace.control.errors`."""
    line: int | None
    """The line of the program text the failure is in, from 1, if it is in one."""
    column: int | None
    """The column of that line, from 1 and in characters."""

class OutputType(enum.Enum):
    """The type an `output` of a program is declared with, or the type of its elements. An
    angle is in radians."""

    BOOL = "bool"
    INT = "int"
    UINT = "uint"
    FLOAT = "float"
    ANGLE = "angle"
    BIT = "bit"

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
@final
class CalibrationBlock:
    """A `cal`, or one use of a `defcal`, of a converted program, and how long its frames
    are busy."""

    @property
    def gate(self) -> str | None:
        """The gate, `measure` or `reset` that the `defcal` is for; None for a `cal`."""
    @property
    def qubits(self) -> list[str]:
        """The device elements the `defcal` is used on; empty for a `cal`."""
    @property
    def duration(self) -> float:
        """Seconds its longest frame takes, without what aligning to a grid adds."""
    @property
    def frames(self) -> list[str]:
        """The frames it names in what it does, each once; also those that it only waits on."""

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
    @property
    def acquisitions(self) -> dict[str, str | None]:
        """The bit each numbered acquisition of a converted program is for, by its label, in
        the order of the program; None for a measurement it keeps nowhere. Empty unless the
        device's `program_rules.acquisitions` is `numbered`."""
    @property
    def assigned_bits(self) -> list[str]:
        """The bits that a converted program assigns to other than by measurement, as `c` or
        `c[1]`, with aliases resolved."""
    @property
    def initialized_bits(self) -> list[str]:
        """The bits that a converted program declares with a value that is not measured."""
    @property
    def calibration_blocks(self) -> list[CalibrationBlock]:
        """The calibrations of a program converted for a device with `program_rules`, in the
        order of the program: each `cal`, and each use of a `defcal`."""
    def with_repetitions(self, repetitions: int) -> "Schedule":
        """A copy that is run `repetitions` times, at least once."""

class ReferencePoint(enum.Enum):
    """A point of an operation that another is placed against."""

    START = "start"
    CENTER = "center"
    END = "end"

class LoopStrategy(enum.Enum):
    """How a loop is run. What is acquired is the same either way: each pass has its own."""

    REALTIME = "realtime"
    """The instrument runs the loop: its program has the body once."""
    UNROLLED = "unrolled"
    """The body is written out in the timed schedule, pass after pass."""

class TriggerOperator(enum.Enum):
    """Which of the measurements a `ConditionalOperation` is on came to 1 for it to be done."""

    OR = "or"
    NOR = "nor"
    AND = "and"
    NAND = "nand"
    XOR = "xor"
    XNOR = "xnor"

class TriggerCondition(enum.Enum):
    """The counts of triggers that a thresholded count is 1 for."""

    LESS_THAN = "less_than"
    GREATER_THAN_EQUAL_TO = "greater_than_equal_to"

class TimeSource(enum.Enum):
    """The trigger of a window whose time a time tag is."""

    FIRST = "first"
    SECOND = "second"
    LAST = "last"

class TimeRef(enum.Enum):
    """What the time of a time tag is counted from."""

    START = "start"
    END = "end"
    FIRST = "first"
    TIMESTAMP = "timestamp"
    PORT = "port"
    """The first trigger on `time_ref_port`."""

class Interpolation(enum.Enum):
    """How a numerical pulse's samples become samples on the instrument's time grid."""

    LINEAR = "linear"
    NEAREST = "nearest"
    ZERO = "zero"
    SLINEAR = "slinear"
    QUADRATIC = "quadratic"
    CUBIC = "cubic"

@final
class IdlePulse:
    """Nothing, for `duration` seconds."""

    def __init__(self, *, duration: float) -> None: ...
    @property
    def duration(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "IdlePulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "IdlePulse": ...
    def __hash__(self) -> int: ...

@final
class SquarePulse:
    """A pulse of constant amplitude, a fraction of the output's full scale."""

    def __init__(
        self,
        *,
        amplitude: complex | float,
        duration: float,
        port: str,
        clock: str = "cl0.baseband",
        phase: float = 0.0,
    ) -> None: ...
    @property
    def amplitude(self) -> complex: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def phase(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SquarePulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SquarePulse": ...
    def __hash__(self) -> int: ...

@final
class DRAGPulse:
    """A Gaussian with its derivative on the other quadrature; `sigma` is an eighth of the duration
    if it is not given."""

    def __init__(
        self,
        *,
        amplitude: float,
        beta: float,
        duration: float,
        port: str,
        clock: str,
        sigma: float | None = None,
        phase: float = 0.0,
    ) -> None: ...
    @property
    def amplitude(self) -> float: ...
    @property
    def beta(self) -> float: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def sigma(self) -> float | None: ...
    @property
    def phase(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "DRAGPulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "DRAGPulse": ...
    def __hash__(self) -> int: ...

@final
class GaussPulse:
    """A Gaussian; `sigma` is an eighth of the duration if it is not given."""

    def __init__(
        self,
        *,
        amplitude: float,
        duration: float,
        port: str,
        clock: str = "cl0.baseband",
        sigma: float | None = None,
        phase: float = 0.0,
    ) -> None: ...
    @property
    def amplitude(self) -> float: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def sigma(self) -> float | None: ...
    @property
    def phase(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "GaussPulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "GaussPulse": ...
    def __hash__(self) -> int: ...

@final
class RampPulse:
    """A line from zero to the amplitude."""

    def __init__(
        self,
        *,
        amplitude: float,
        duration: float,
        port: str,
        clock: str = "cl0.baseband",
        phase: float = 0.0,
    ) -> None: ...
    @property
    def amplitude(self) -> float: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def phase(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "RampPulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "RampPulse": ...
    def __hash__(self) -> int: ...

@final
class SoftSquarePulse:
    """A square with Hann-shaped edges."""

    def __init__(
        self,
        *,
        amplitude: float,
        duration: float,
        port: str,
        clock: str = "cl0.baseband",
        phase: float = 0.0,
    ) -> None: ...
    @property
    def amplitude(self) -> float: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def phase(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SoftSquarePulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SoftSquarePulse": ...
    def __hash__(self) -> int: ...

@final
class NumericalPulse:
    """Samples, each at its time from the start of the pulse, interpolated onto the instrument's
    time grid."""

    def __init__(
        self,
        *,
        samples: abc.Sequence[complex | float],
        t_samples: abc.Sequence[float],
        port: str,
        clock: str = "cl0.baseband",
        amplitude: complex | float = 1.0,
        interpolation: Interpolation = Interpolation.LINEAR,
        phase: float = 0.0,
    ) -> None: ...
    @property
    def samples(self) -> tuple[complex, ...]: ...
    @property
    def t_samples(self) -> tuple[float, ...]: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def amplitude(self) -> complex: ...
    @property
    def interpolation(self) -> Interpolation: ...
    @property
    def phase(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "NumericalPulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "NumericalPulse": ...
    def __hash__(self) -> int: ...

@final
class VoltageOffset:
    """Sets a constant output level, which holds until it is set again."""

    def __init__(
        self,
        *,
        offset_path_i: float,
        offset_path_q: float,
        port: str,
        clock: str = "cl0.baseband",
    ) -> None: ...
    @property
    def offset_path_i(self) -> float: ...
    @property
    def offset_path_q(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "VoltageOffset": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "VoltageOffset": ...
    def __hash__(self) -> int: ...

@final
class ShiftClockPhase:
    """Shifts the phase of a clock by `phase_shift` degrees."""

    def __init__(self, *, phase_shift: float, clock: str) -> None: ...
    @property
    def phase_shift(self) -> float: ...
    @property
    def clock(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ShiftClockPhase": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ShiftClockPhase": ...
    def __hash__(self) -> int: ...

@final
class SetClockPhase:
    """Sets the phase of a clock, in degrees, whatever it was shifted by before."""

    def __init__(self, *, phase: float, clock: str) -> None: ...
    @property
    def phase(self) -> float: ...
    @property
    def clock(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SetClockPhase": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SetClockPhase": ...
    def __hash__(self) -> int: ...

@final
class ResetClockPhase:
    """Sets the phase of a clock to 0."""

    def __init__(self, *, clock: str) -> None: ...
    @property
    def clock(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ResetClockPhase": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ResetClockPhase": ...
    def __hash__(self) -> int: ...

@final
class StretchDelay:
    """A wait of `duration` seconds and of each stretch, by its name, times its factor,
    which compiling for a device solves. An extension of qrace-control."""

    def __init__(self, *, duration: float, stretches: abc.Mapping[str, float]) -> None: ...
    @property
    def duration(self) -> float: ...
    @property
    def stretches(self) -> dict[str, float]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "StretchDelay": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "StretchDelay": ...
    def __hash__(self) -> int: ...

@final
class Synchronize:
    """A point where lines meet, which the lines with a stretch end at. An extension of
    qrace-control."""

    def __init__(self) -> None: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Synchronize": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Synchronize": ...
    def __hash__(self) -> int: ...

@final
class ReadClockPhase:
    """Keeps the phase a clock has by then under a name. An extension of qrace-control."""

    def __init__(self, *, clock: str, reading: str) -> None: ...
    @property
    def clock(self) -> str: ...
    @property
    def reading(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ReadClockPhase": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ReadClockPhase": ...
    def __hash__(self) -> int: ...

@final
class ShiftClockPhaseByReadings:
    """Shifts the phase of a clock by `phase_shift` degrees and by each reading times its
    factor. An extension of qrace-control."""

    def __init__(self, *, clock: str, phase_shift: float, readings: abc.Mapping[str, float]) -> None: ...
    @property
    def clock(self) -> str: ...
    @property
    def phase_shift(self) -> float: ...
    @property
    def readings(self) -> dict[str, float]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ShiftClockPhaseByReadings": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ShiftClockPhaseByReadings": ...
    def __hash__(self) -> int: ...

@final
class SetClockPhaseByReadings:
    """Sets the phase of a clock to `phase` degrees and each reading times its factor. An
    extension of qrace-control."""

    def __init__(self, *, clock: str, phase: float, readings: abc.Mapping[str, float]) -> None: ...
    @property
    def clock(self) -> str: ...
    @property
    def phase(self) -> float: ...
    @property
    def readings(self) -> dict[str, float]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SetClockPhaseByReadings": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SetClockPhaseByReadings": ...
    def __hash__(self) -> int: ...

@final
class SetClockFrequency:
    """Sets the frequency of a clock, in hertz; `None` returns it to its own."""

    def __init__(self, *, clock: str, frequency: float | None = None) -> None: ...
    @property
    def clock(self) -> str: ...
    @property
    def frequency(self) -> float | None: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SetClockFrequency": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SetClockFrequency": ...
    def __hash__(self) -> int: ...

@final
class IQIntegration:
    """Integrates the input against weights, a square window unless they are given."""

    def __init__(
        self,
        *,
        port: str,
        clock: str,
        duration: float | None = None,
        acq_label: str,
        weights_a: abc.Sequence[float] | None = None,
        weights_b: abc.Sequence[float] | None = None,
        average_segment_repetitions: bool = True,
    ) -> None: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def duration(self) -> float | None: ...
    @property
    def acq_label(self) -> str: ...
    @property
    def weights_a(self) -> tuple[float, ...] | None: ...
    @property
    def weights_b(self) -> tuple[float, ...] | None: ...
    @property
    def average_segment_repetitions(self) -> bool: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "IQIntegration": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "IQIntegration": ...
    def __hash__(self) -> int: ...

@final
class ThresholdedIQIntegration:
    """Integrates the input and compares the rotated result with a threshold."""

    def __init__(
        self,
        *,
        port: str,
        clock: str,
        duration: float,
        acq_label: str,
        acq_rotation: float = 0.0,
        acq_threshold: float = 0.0,
        average_segment_repetitions: bool = True,
        feedback_trigger_label: str | None = None,
    ) -> None: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def duration(self) -> float: ...
    @property
    def acq_label(self) -> str: ...
    @property
    def acq_rotation(self) -> float: ...
    @property
    def acq_threshold(self) -> float: ...
    @property
    def average_segment_repetitions(self) -> bool: ...
    @property
    def feedback_trigger_label(self) -> str | None: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ThresholdedIQIntegration": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ThresholdedIQIntegration": ...
    def __hash__(self) -> int: ...

@final
class Trace:
    """Records the raw input."""

    def __init__(self, *, duration: float, port: str, clock: str, acq_label: str) -> None: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def acq_label(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Trace": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Trace": ...
    def __hash__(self) -> int: ...

@final
class TriggerCount:
    """Counts the triggers on an input."""

    def __init__(
        self,
        *,
        port: str,
        clock: str,
        duration: float,
        acq_label: str,
        average_segment_repetitions: bool = True,
        fine_start_delay: float = 0.0,
        fine_end_delay: float = 0.0,
    ) -> None: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def duration(self) -> float: ...
    @property
    def acq_label(self) -> str: ...
    @property
    def average_segment_repetitions(self) -> bool: ...
    @property
    def fine_start_delay(self) -> float: ...
    @property
    def fine_end_delay(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "TriggerCount": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "TriggerCount": ...
    def __hash__(self) -> int: ...

@final
class TriggerCountDistribution:
    """Counts the triggers on an input, and keeps how many repetitions had each count."""

    def __init__(
        self,
        *,
        port: str,
        clock: str,
        duration: float,
        acq_label: str,
        fine_start_delay: float = 0.0,
        fine_end_delay: float = 0.0,
    ) -> None: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def duration(self) -> float: ...
    @property
    def acq_label(self) -> str: ...
    @property
    def fine_start_delay(self) -> float: ...
    @property
    def fine_end_delay(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "TriggerCountDistribution": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "TriggerCountDistribution": ...
    def __hash__(self) -> int: ...

@final
class ThresholdedTriggerCount:
    """Counts the triggers on an input and compares the count with a threshold."""

    def __init__(
        self,
        *,
        port: str,
        clock: str,
        duration: float,
        threshold: int,
        feedback_trigger_condition: TriggerCondition = TriggerCondition.GREATER_THAN_EQUAL_TO,
        acq_label: str,
        average_segment_repetitions: bool = True,
        feedback_trigger_label: str | None = None,
    ) -> None: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def duration(self) -> float: ...
    @property
    def threshold(self) -> int: ...
    @property
    def feedback_trigger_condition(self) -> TriggerCondition: ...
    @property
    def acq_label(self) -> str: ...
    @property
    def average_segment_repetitions(self) -> bool: ...
    @property
    def feedback_trigger_label(self) -> str | None: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ThresholdedTriggerCount": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ThresholdedTriggerCount": ...
    def __hash__(self) -> int: ...

@final
class Timetag:
    """Records the time of one trigger on an input."""

    def __init__(
        self,
        *,
        duration: float,
        port: str,
        clock: str = "digital",
        acq_label: str,
        average_segment_repetitions: bool = True,
        time_source: TimeSource = TimeSource.FIRST,
        time_ref: TimeRef = TimeRef.START,
        time_ref_port: str | None = None,
        fine_start_delay: float = 0.0,
        fine_end_delay: float = 0.0,
    ) -> None: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def acq_label(self) -> str: ...
    @property
    def average_segment_repetitions(self) -> bool: ...
    @property
    def time_source(self) -> TimeSource: ...
    @property
    def time_ref(self) -> TimeRef: ...
    @property
    def time_ref_port(self) -> str | None: ...
    @property
    def fine_start_delay(self) -> float: ...
    @property
    def fine_end_delay(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Timetag": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Timetag": ...
    def __hash__(self) -> int: ...

@final
class TimetagTrace:
    """Records the times of all the triggers on an input."""

    def __init__(
        self,
        *,
        duration: float,
        port: str,
        clock: str = "digital",
        acq_label: str,
        time_ref: TimeRef = TimeRef.START,
        time_ref_port: str | None = None,
        fine_start_delay: float = 0.0,
        fine_end_delay: float = 0.0,
    ) -> None: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def acq_label(self) -> str: ...
    @property
    def time_ref(self) -> TimeRef: ...
    @property
    def time_ref_port(self) -> str | None: ...
    @property
    def fine_start_delay(self) -> float: ...
    @property
    def fine_end_delay(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "TimetagTrace": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "TimetagTrace": ...
    def __hash__(self) -> int: ...

@final
class MarkerPulse:
    """Holds a digital output high for a while."""

    def __init__(
        self,
        *,
        duration: float,
        port: str,
        clock: str = "digital",
        fine_start_delay: float = 0.0,
        fine_end_delay: float = 0.0,
    ) -> None: ...
    @property
    def duration(self) -> float: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @property
    def fine_start_delay(self) -> float: ...
    @property
    def fine_end_delay(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "MarkerPulse": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "MarkerPulse": ...
    def __hash__(self) -> int: ...

@final
class Timestamp:
    """Marks the instant that time tags with the `time_ref` `TimeRef.TIMESTAMP` are counted from."""

    def __init__(self, *, port: str, clock: str = "digital") -> None: ...
    @property
    def port(self) -> str: ...
    @property
    def clock(self) -> str: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Timestamp": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Timestamp": ...
    def __hash__(self) -> int: ...

@final
class Rxy:
    """A rotation by `theta` degrees about the axis in the equator at `phi` degrees from x."""

    def __init__(
        self,
        *,
        theta: float,
        phi: float,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def theta(self) -> float: ...
    @property
    def phi(self) -> float: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Rxy": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Rxy": ...
    def __hash__(self) -> int: ...

@final
class Rz:
    """A rotation by `theta` degrees about z."""

    def __init__(
        self,
        *,
        theta: float,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def theta(self) -> float: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Rz": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Rz": ...
    def __hash__(self) -> int: ...

@final
class X:
    """A rotation by 180 degrees about x."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "X": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "X": ...
    def __hash__(self) -> int: ...

@final
class Y:
    """A rotation by 180 degrees about y."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Y": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Y": ...
    def __hash__(self) -> int: ...

@final
class X90:
    """A rotation by 90 degrees about x."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "X90": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "X90": ...
    def __hash__(self) -> int: ...

@final
class Y90:
    """A rotation by 90 degrees about y."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Y90": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Y90": ...
    def __hash__(self) -> int: ...

@final
class Z:
    """A rotation by 180 degrees about z."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Z": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Z": ...
    def __hash__(self) -> int: ...

@final
class Z90:
    """A rotation by 90 degrees about z."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Z90": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Z90": ...
    def __hash__(self) -> int: ...

@final
class S:
    """A rotation by 90 degrees about z."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "S": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "S": ...
    def __hash__(self) -> int: ...

@final
class SDagger:
    """A rotation by -90 degrees about z."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SDagger": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SDagger": ...
    def __hash__(self) -> int: ...

@final
class T:
    """A rotation by 45 degrees about z."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "T": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "T": ...
    def __hash__(self) -> int: ...

@final
class TDagger:
    """A rotation by -45 degrees about z."""

    def __init__(
        self,
        *,
        qubit: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "TDagger": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "TDagger": ...
    def __hash__(self) -> int: ...

@final
class H:
    """A Hadamard gate on each qubit."""

    def __init__(
        self,
        *,
        qubits: abc.Sequence[str],
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubits(self) -> tuple[str, ...]: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "H": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "H": ...
    def __hash__(self) -> int: ...

@final
class Reset:
    """Waits for the qubits to relax."""

    def __init__(
        self,
        *,
        qubits: abc.Sequence[str],
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubits(self) -> tuple[str, ...]: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Reset": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Reset": ...
    def __hash__(self) -> int: ...

@final
class CZ:
    """A controlled Z on two qubits an edge of the device joins: qblox-scheduler's `qC` is `control`
    and `qT` is `target`."""

    def __init__(
        self,
        *,
        control: str,
        target: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def control(self) -> str: ...
    @property
    def target(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "CZ": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "CZ": ...
    def __hash__(self) -> int: ...

@final
class CNOT:
    """A controlled X: `target` is flipped if `control` is 1."""

    def __init__(
        self,
        *,
        control: str,
        target: str,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def control(self) -> str: ...
    @property
    def target(self) -> str: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "CNOT": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "CNOT": ...
    def __hash__(self) -> int: ...

@final
class Measure:
    """Measures the qubits. The result is returned under `acq_label`, the device's if there is none,
    by the protocol `acq_protocol`, `SSBIntegrationComplex` if there is none."""

    def __init__(
        self,
        *,
        qubits: abc.Sequence[str],
        acq_label: str | None = None,
        acq_protocol: str | None = None,
        average_segment_repetitions: bool = True,
        feedback_trigger_label: str | None = None,
        device_overrides: abc.Mapping[str, float | int | str | bool] = {},
    ) -> None: ...
    @property
    def qubits(self) -> tuple[str, ...]: ...
    @property
    def acq_label(self) -> str | None: ...
    @property
    def acq_protocol(self) -> str | None: ...
    @property
    def average_segment_repetitions(self) -> bool: ...
    @property
    def feedback_trigger_label(self) -> str | None: ...
    @property
    def device_overrides(self) -> dict[str, float | int | str | bool]: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Measure": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Measure": ...
    def __hash__(self) -> int: ...

@final
class ConditionalReset:
    """Measures a qubit and, if it is found in 1, turns it to 0 with an `X`."""

    def __init__(
        self,
        *,
        qubit: str,
        acq_label: str | None = None,
        average_segment_repetitions: bool = True,
    ) -> None: ...
    @property
    def qubit(self) -> str: ...
    @property
    def acq_label(self) -> str | None: ...
    @property
    def average_segment_repetitions(self) -> bool: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ConditionalReset": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ConditionalReset": ...
    def __hash__(self) -> int: ...

@final
class LoopOperation:
    """An operation done `repetitions` times, one after the other."""

    def __init__(
        self,
        *,
        body: Operation,
        repetitions: int,
        strategy: LoopStrategy | None = None,
    ) -> None: ...
    @property
    def body(self) -> Operation: ...
    @property
    def repetitions(self) -> int: ...
    @property
    def strategy(self) -> LoopStrategy | None: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "LoopOperation": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "LoopOperation": ...
    def __hash__(self) -> int: ...

@final
class SteppedOperation:
    """A pulse of which a parameter steps each pass of the loop it is in: what `operation` is
    given in the first pass, and `step` more in each pass after it. The parameter is the
    amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
    `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds."""

    def __init__(self, *, operation: Operation, step: float) -> None: ...
    @property
    def operation(self) -> Operation: ...
    @property
    def step(self) -> float: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "SteppedOperation": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "SteppedOperation": ...
    def __hash__(self) -> int: ...

@final
class ConditionalOperation:
    """An operation done only if the last measurement with the `feedback_trigger_label` came to 1,
    or, with `other_feedback_trigger_labels`, if the measurements of all the labels did as
    `feedback_trigger_operator` says."""

    def __init__(
        self,
        *,
        body: Operation,
        feedback_trigger_label: str,
        other_feedback_trigger_labels: abc.Sequence[str] = (),
        feedback_trigger_operator: TriggerOperator = TriggerOperator.OR,
    ) -> None: ...
    @property
    def body(self) -> Operation: ...
    @property
    def feedback_trigger_label(self) -> str: ...
    @property
    def other_feedback_trigger_labels(self) -> tuple[str, ...]: ...
    @property
    def feedback_trigger_operator(self) -> TriggerOperator: ...
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "ConditionalOperation": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "ConditionalOperation": ...
    def __hash__(self) -> int: ...

# An operation of a schedule: one of the classes above, or a `Schedule`, which is done as one.
Operation: TypeAlias = (
    IdlePulse
    | SquarePulse
    | DRAGPulse
    | GaussPulse
    | RampPulse
    | SoftSquarePulse
    | NumericalPulse
    | VoltageOffset
    | ShiftClockPhase
    | SetClockPhase
    | ResetClockPhase
    | StretchDelay
    | Synchronize
    | ReadClockPhase
    | ShiftClockPhaseByReadings
    | SetClockPhaseByReadings
    | SetClockFrequency
    | IQIntegration
    | ThresholdedIQIntegration
    | Trace
    | TriggerCount
    | TriggerCountDistribution
    | ThresholdedTriggerCount
    | Timetag
    | TimetagTrace
    | MarkerPulse
    | Timestamp
    | Rxy
    | Rz
    | X
    | Y
    | X90
    | Y90
    | Z
    | Z90
    | S
    | SDagger
    | T
    | TDagger
    | H
    | Reset
    | CZ
    | CNOT
    | Measure
    | ConditionalReset
    | LoopOperation
    | ConditionalOperation
    | Schedule
    | SteppedOperation
)


@final
class TimingConstraint:
    """One more place an operation may go: `rel_time` seconds from the point `ref_pt` of the
    operation labelled `ref_schedulable`, the start of the schedule if there is none, to its own
    point `ref_pt_new`. The operation starts at the latest of its places."""

    def __init__(
        self,
        *,
        rel_time: float = 0.0,
        ref_schedulable: str | None = None,
        ref_pt: ReferencePoint | None = None,
        ref_pt_new: ReferencePoint | None = None,
    ) -> None: ...
    @property
    def rel_time(self) -> float: ...
    @property
    def ref_schedulable(self) -> str | None: ...
    @property
    def ref_pt(self) -> ReferencePoint | None:
        """`END` if there is none."""
    @property
    def ref_pt_new(self) -> ReferencePoint | None:
        """`START` if there is none."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "TimingConstraint": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "TimingConstraint": ...
    def __hash__(self) -> int: ...

class ScheduleBuilder:
    """Builds a schedule: operations are added one by one, each where it goes, and the schedule
    is checked when it is built. A builder can be added to and built again."""

    def __init__(
        self,
        *,
        name: str = "",
        repetitions: int = 1,
        clocks: abc.Mapping[str, float] | None = None,
        duration: float | None = None,
    ) -> None:
        """A schedule with no operations, run `repetitions` times. `clocks` gives the frequency,
        in hertz, of clocks the device configuration does not have, or has with another
        frequency; `duration`, in seconds, how long it lasts, if it is given a length."""
    def add(
        self,
        operation: Operation,
        /,
        *,
        label: str | None = None,
        rel_time: float = 0.0,
        ref_op: str | None = None,
        ref_pt: ReferencePoint | None = None,
        ref_pt_new: ReferencePoint | None = None,
        timing_constraints: abc.Sequence[TimingConstraint] = (),
    ) -> None:
        """Adds an operation, or a `Schedule` to be done as one. It starts `rel_time` seconds
        from the point `ref_pt` of the operation labelled `ref_op` to its own point
        `ref_pt_new`: by default, when the operation before it ends, or at the start of the
        schedule for the first. `label` is a name other operations are placed against, which no
        other operation of the schedule has. The placement and the operation are checked here;
        a label placed against, when the schedule is built."""
    def build(self) -> Schedule:
        """The schedule of the operations added so far, checked."""
    def __len__(self) -> int: ...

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
    @property
    def operation(self) -> Operation:
        """What is done, as a class of `qrace.control.operations`: a `SquarePulse`, an
        `IQIntegration`, and so on. One made of others, a `LoopOperation` or a
        `ConditionalOperation`, is refused: see `TimedSchedule.leaf_operations`."""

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
    @property
    def leaf_operations(self) -> list[TimedOperation]:
        """The operations that are not made of others: those of a `ConditionalOperation`,
        and those of the first pass of a `LoopOperation`, in its place."""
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
    instruments qrace-control does not drive."""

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
        """What to set the local oscillators outside the clusters to, which qrace-control does not
        drive: by the oscillator's name, a dot, and what is set, such as `lo0.frequency`."""

# Compiling.

@final
class RegisterSummary:
    """A register a program declares."""

    @property
    def name(self) -> str: ...
    @property
    def size(self) -> int:
        """How many it has: 1 if it is declared without a size."""
    @property
    def is_global(self) -> bool:
        """Whether it is declared outside every block."""

@final
class CalibrationSummary:
    """A `defcal` of a program."""

    @property
    def name(self) -> str:
        """The gate, `measure`, `reset` or `delay`."""
    @property
    def qubits(self) -> list[str]:
        """What it is defined on, as written: `$0`, or a name that stands for any qubit."""
    @property
    def argument_count(self) -> int: ...
    @property
    def has_result(self) -> bool:
        """Whether it returns something, as a `defcal measure` does."""

@final
class ExternSummary:
    """An `extern` declaration of a program."""

    @property
    def name(self) -> str: ...
    @property
    def argument_count(self) -> int: ...

@final
class ProgramSummary:
    """What a program declares."""

    @property
    def qubit_registers(self) -> list[RegisterSummary]:
        """The qubit registers, `qubit` and `qreg`, in the order they are declared in."""
    @property
    def bit_registers(self) -> list[RegisterSummary]:
        """The bit registers, `bit` and `creg`, inputs and outputs among them."""
    @property
    def highest_hardware_qubit(self) -> int | None:
        """The highest `i` of a hardware qubit `$i` that is named anywhere."""
    @property
    def calibrations(self) -> list[CalibrationSummary]: ...
    @property
    def externs(self) -> list[ExternSummary]: ...
    @property
    def frames(self) -> list[str]:
        """The frames that `cal`s and `defcal`s name, in the order they are first named: what
        they play on, change, read, capture on, delay or bar. Whether a device or the program
        has them is not looked at."""

def inspect_program(
    program: str, *, includes: abc.Mapping[str, str] | None = None
) -> ProgramSummary:
    """Reads what a program, and the files it includes, declare, without converting it.

    Registers of any size are reported, and what a conversion would refuse is not looked
    for. It fails with `INVALID_INPUT` if a text does not parse, a file was not given, or the
    size of a register is not a whole number known from constants.
    """

def convert_to_schedule(
    program: str,
    *,
    inputs: abc.Mapping[str, bool | int | float | abc.Sequence[Any]] | None = None,
    includes: abc.Mapping[str, str] | None = None,
    time_step: float | None = None,
    loop_strategy: LoopStrategy | None = None,
    repetitions: int | None = None,
    device: DeviceConfig | None = None,
    max_operations: int | None = None,
) -> Schedule:
    """Converts an OpenQASM 3 program to a schedule of gates, run `repetitions` times (once if
    None).

    `inputs` is the value of each `input` of the program, by name; an array is a list, with a
    list in it for each dimension after the first, and a duration is a number of seconds.
    `includes` is the text of each file the program includes, by the name it is included as.
    `time_step` is how long `1dt` is, in seconds. A `for` over a range that the instrument
    can run is a `LoopOperation` of the schedule; with the `loop_strategy`
    `LoopStrategy.UNROLLED` every loop is written out. `device` is the device the program is
    for, which says how long its gates take: a `durationof` or a `stretch` of them needs it.

    A schedule of more than `max_operations` operations, those inside loops counted once, is
    refused as `Unsupported` while it is converted; None sets no limit.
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
    loop_strategy: LoopStrategy | None = None,
    max_operations: int | None = None,
) -> CompiledInstructions:
    """Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.

    `inputs`, `includes`, `time_step`, `loop_strategy` and `max_operations` are as for
    `convert_to_schedule`.
    """

@final
class OutputResult:
    """What one `output` of a program is in each repetition."""

    def __init__(
        self,
        *,
        kind: OutputType,
        width: int | None,
        shape: abc.Sequence[int],
        values: abc.Sequence[bool] | abc.Sequence[int] | abc.Sequence[float],
    ) -> None: ...
    @property
    def kind(self) -> OutputType: ...
    @property
    def width(self) -> int | None:
        """The width in bits an int or a uint is declared with."""
    @property
    def shape(self) -> tuple[int, ...]:
        """Empty for one value; the size of a register of bits, or the dimensions of an array."""
    @property
    def values(self) -> tuple[bool, ...] | tuple[int, ...] | tuple[float, ...]:
        """Repetition by repetition; within one, the elements in the order of their indexes, the
        last index changing first. Bit 0 of a register is first."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "OutputResult": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "OutputResult": ...
    def __hash__(self) -> int: ...

def compute_outputs(
    program: str,
    results: abc.Mapping[str, AcquisitionResult],
    repetitions: int,
    *,
    inputs: abc.Mapping[str, bool | int | float | abc.Sequence[Any]] | None = None,
    includes: abc.Mapping[str, str] | None = None,
    time_step: float | None = None,
    loop_strategy: LoopStrategy | None = None,
    device: DeviceConfig | None = None,
) -> dict[str, OutputResult]:
    """Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.

    `results` are those of all the clusters that ran the program, `repetitions` is what it was
    compiled for, and `inputs`, `includes`, `time_step` and `loop_strategy` are those it was
    compiled with. `device` is the device it was compiled for, which a program with a
    `durationof` or a `stretch` of its gates needs.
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
        """Starts the sequencers of prepared instructions together: `arm`, then
        `start_all_sequencers`."""
    def arm(self, instructions: ClusterInstructions) -> None:
        """Arms the sequencers of prepared instructions, to be started by `start_all_sequencers`.
        Anything still running on the cluster is stopped first, and what the sequencers
        acquired before is cleared. Clusters joined by SYNQ play together when each is armed
        before any is started."""
    def wait_done(self, instructions: ClusterInstructions, timeout: float = 10.0) -> None:
        """Waits until every sequencer of the instructions has stopped. Raises if one is still
        running after `timeout` seconds, or stopped on an error. Ctrl-C stops the run."""
    def stop_run(self) -> None:
        """Stops the run that another thread waits for: every sequencer of the cluster stops, and
        the call that waits raises with kind `STOPPED`. The next run is not stopped."""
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

    Every call raises ControlError if the rack refuses it, does not answer in time or is closed.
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
    def add_couplers(self, spi_config: str) -> None:
        """Adds the couplers of an SPI configuration, to set the current of each by its name.

        `spi_config` is the text of an `spi_config.toml`, which qrace.tuner reads too. This adds the S4g
        that each coupler is on, unless it was added before, and sets the ramp of its DAC. Nothing that
        the rack outputs changes.
        """
    def set_coupler_current(self, coupler: str, current: float) -> None:
        """Sets the current that biases a coupler, in amperes, as `set_current` does.

        It must be within the coupler's `max_current`, either way.
        """
    def get_coupler_current(self, coupler: str) -> float:
        """Reads the current that biases a coupler, in amperes."""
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
        residual_population: float = 0.0,
        frequency_drift: float = 0.0,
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
    @property
    def residual_population(self) -> float:
        """The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5."""
    @property
    def frequency_drift(self) -> float:
        """How far its frequency wanders, in Hz over the square root of a second the chip plays."""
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
class Crosstalk:
    """What a transmon's drive line plays that also reaches another transmon."""

    def __init__(self, *, line: str, transmon: str, gain: float, phase: float = 0.0) -> None: ...
    @property
    def line(self) -> str:
        """The transmon whose drive line it is."""
    @property
    def transmon(self) -> str:
        """The transmon it also reaches."""
    @property
    def gain(self) -> float:
        """Its amplitude at that transmon, against the line's at its own."""
    @property
    def phase(self) -> float:
        """How far its carrier is ahead there of the line's at its own, in degrees."""
    @classmethod
    def from_dict(cls, data: abc.Mapping[str, Any]) -> "Crosstalk": ...
    def to_dict(self) -> dict[str, Any]: ...
    def replace(self, **changes: Any) -> "Crosstalk": ...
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
        crosstalk: abc.Sequence[Crosstalk] = (),
        synq: abc.Sequence[str] = (),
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
    @property
    def crosstalk(self) -> tuple[Crosstalk, ...]:
        """What drive lines play that reaches other transmons."""
    @property
    def synq(self) -> tuple[str, ...]:
        """The clusters that SYNQ cables join, which share their reference, by name."""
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
class OtherCluster:
    """How a further cluster of a twin of several is started, besides `cluster`."""

    def __new__(
        cls,
        *,
        port: int | None = None,
        modules: abc.Mapping[int, ModuleType] | None = None,
    ) -> "OtherCluster": ...

class Twin:
    """A digital twin of the instruments, the wiring and the chip, which runs until it is stopped."""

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
        other_clusters: abc.Mapping[str, OtherCluster] | None = None,
    ) -> "Twin":
        """Starts the digital twin of a chip, its wiring and its instruments.

        `cluster` is the name the wiring calls the cluster by, `port` the cluster's TCP port (any
        free one if None), `seed` seeds its noise, `modules` adds modules to the cluster by slot,
        and `idn` is what it answers to `*IDN?`. `other_clusters` are the further clusters the
        wiring names, each by its name.
        """
    @property
    def cluster_address(self) -> str:
        """The cluster's address, `HOST:PORT`, which `Cluster.connect` takes."""
    @property
    def other_cluster_addresses(self) -> dict[str, str]:
        """The address, `HOST:PORT`, of each further cluster by name."""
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
