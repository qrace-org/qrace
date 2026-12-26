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

"""What a program is refused for, in parts: the `detail` of an `RfqontrolError`.

It adds to the message, so that a caller who words refusals itself need not read it. Not
every error has one: `detail` is then None.

    try:
        convert_to_schedule(program)
    except RfqontrolError as error:
        if isinstance(error.detail, errors.UnknownGate):
            print(error.detail.name, error.line)
"""

import json
from dataclasses import dataclass
from enum import Enum


class ValueFault(Enum):
    """Why an expression has no value."""

    DIVISION_BY_ZERO = "division_by_zero"
    OVERFLOW = "overflow"
    """A whole number past what 64 bits hold."""
    NOT_FINITE = "not_finite"
    """What is not a finite number, as the square root of a negative one."""


class Detail:
    """What every detail is."""


@dataclass(frozen=True, slots=True)
class UncoupledQubits(Detail):
    """A two-qubit gate on two qubits that no edge of the device joins."""

    gate: str
    qubits: tuple[str, str]


@dataclass(frozen=True, slots=True)
class RepeatedQubit(Detail):
    """A gate on one qubit twice."""

    gate: str
    qubit: str


@dataclass(frozen=True, slots=True)
class GateArity(Detail):
    """A gate given another number of arguments or qubits than it takes. Qubits are counted
    as the operands that are written: a register is one."""

    gate: str
    takes_arguments: int
    takes_qubits: int
    given_arguments: int
    given_qubits: int


@dataclass(frozen=True, slots=True)
class NoCalibration(Detail):
    """A gate that only `defcal`s define, none of which is for these qubits and arguments."""

    gate: str
    qubits: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class UnknownGate(Detail):
    """A gate that is not built in, defined or given a `defcal`."""

    name: str


@dataclass(frozen=True, slots=True)
class ArgumentCount(Detail):
    """A function of a calibration, a waveform generator among them, given another number of
    arguments than it takes."""

    function: str
    takes: tuple[int, ...]
    given: int


@dataclass(frozen=True, slots=True)
class Computation(Detail):
    """An expression that has no value."""

    fault: ValueFault
    gate: str | None
    """The gate whose argument it is, if it is one of a gate without modifiers."""


@dataclass(frozen=True, slots=True)
class UnknownValue(Detail):
    """A name used as a value that is no constant or variable."""

    name: str
    gate: str | None
    function: str | None
    """The function of a calibration whose argument it is."""
    is_duration: bool
    """Whether a duration is needed where it is written."""


@dataclass(frozen=True, slots=True)
class MeasuredValue(Detail):
    """A value from what is measured, where it has to be known."""

    name: str
    gate: str | None


@dataclass(frozen=True, slots=True)
class IndexOutOfRange(Detail):
    """An index past the members of a register or an alias."""

    name: str | None
    """None for an alias that is indexed where it is made."""
    is_of_bits: bool
    """Whether its members are bits, and not qubits."""
    size: int
    index: int
    of_capture: bool
    """Whether it is of what a capture is assigned to."""


@dataclass(frozen=True, slots=True)
class UndeclaredQubit(Detail):
    """A qubit that is not declared."""

    name: str


@dataclass(frozen=True, slots=True)
class UndeclaredBit(Detail):
    """A bit that is not declared."""

    name: str
    of_capture: bool
    """Whether it is what a capture is assigned to."""


@dataclass(frozen=True, slots=True)
class UnknownFrame(Detail):
    """A frame that is neither the device's nor declared."""

    name: str


@dataclass(frozen=True, slots=True)
class FrameDeclaration(Detail):
    """A port or a frame declared for a device that publishes its own."""

    name: str


@dataclass(frozen=True, slots=True)
class UnknownWaveform(Detail):
    """A function that makes no waveform there is."""

    name: str


@dataclass(frozen=True, slots=True)
class EmptyWaveform(Detail):
    """A waveform, or a part of one, that lasts no time."""


@dataclass(frozen=True, slots=True)
class UnknownFunction(Detail):
    """A function a calibration does not have."""

    name: str


@dataclass(frozen=True, slots=True)
class UnknownExtern(Detail):
    """An `extern` of what is not built in."""

    name: str


@dataclass(frozen=True, slots=True)
class DiscardedCapture(Detail):
    """A capture whose result is kept nowhere."""

    function: str


@dataclass(frozen=True, slots=True)
class UnsupportedCapture(Detail):
    """A capture that is not converted, assigned to a bit."""

    function: str


@dataclass(frozen=True, slots=True)
class NotACapture(Detail):
    """An instruction on a frame that is no capture, assigned as if it measured."""

    function: str


@dataclass(frozen=True, slots=True)
class NotADuration(Detail):
    """A value that is no duration where one is needed."""


@dataclass(frozen=True, slots=True)
class NegativeFrequency(Detail):
    """A frame given a frequency below 0 Hz."""

    frame: str
    hertz: float
    """The frequency it would have."""


@dataclass(frozen=True, slots=True)
class NotANumber(Detail):
    """What is given as an argument of a gate, and is no number."""

    gate: str


@dataclass(frozen=True, slots=True)
class NotAWaveform(Detail):
    """What is played, and is no waveform."""

    found: str
    """How it is written: `name`, `integer`, `float`, `imaginary`, `duration`,
    `boolean`, `bitstring`, `unary`, `binary`, `index`, `cast`, `concatenation`,
    `durationof` or `sizeof`."""
    name: str | None
    """The name, if it is written as one."""


@dataclass(frozen=True, slots=True)
class NotARegister(Detail):
    """An index on a qubit or bit that is not in a register."""

    name: str
    is_of_bits: bool
    """Whether it is a bit, and not a qubit."""
    of_capture: bool
    """Whether it is of what a capture is assigned to."""


@dataclass(frozen=True, slots=True)
class CaptureTarget(Detail):
    """A capture assigned to more bits than one."""

    name: str
    size: int
    """How many bits are named."""


@dataclass(frozen=True, slots=True)
class RegisterSizesDiffer(Detail):
    """A gate on registers of different sizes."""

    gate: str
    sizes: tuple[int, ...]
    """The number of qubits of each operand, in the order they are written."""


@dataclass(frozen=True, slots=True)
class MissingInput(Detail):
    """An `input` that was given no value."""

    name: str


@dataclass(frozen=True, slots=True)
class MissingInclude(Detail):
    """An `include` of a file that was not given."""

    file: str


@dataclass(frozen=True, slots=True)
class UnknownGrammar(Detail):
    """A `defcalgrammar` that is not known."""

    name: str


@dataclass(frozen=True, slots=True)
class MeasurementSize(Detail):
    """Qubits measured into another number of bits."""

    qubits: int
    bits: int


@dataclass(frozen=True, slots=True)
class QubitNotOnDevice(Detail):
    """A qubit past those of a device that numbers them."""

    number: int
    device_qubits: int


@dataclass(frozen=True, slots=True)
class RegisterSize(Detail):
    """A register whose size is no whole number of 0 or more."""

    name: str
    written: str
    """The size as the program writes it."""


@dataclass(frozen=True, slots=True)
class TooManyOperations(Detail):
    """More operations than the conversion was allowed to write."""

    max: int


@dataclass(frozen=True, slots=True)
class TooDeep(Detail):
    """Blocks, calls, gate definitions, calibrations and includes inside one another, or
    boxes whose stretches are solved, more of them than are converted."""

    max: int


@dataclass(frozen=True, slots=True)
class TooMuchWork(Detail):
    """Converting takes more steps than the most there are."""

    max: int


@dataclass(frozen=True, slots=True)
class UnthresholdedCondition(Detail):
    """A branch on a measurement that the device integrates and does not threshold."""

    bit: str


def _read(text: str) -> Detail | None:
    """Reads a detail from the JSON that Rust writes it as."""
    fields = json.loads(text)
    class_name = "".join(part.capitalize() for part in fields.pop("kind").split("_"))
    if "fault" in fields:
        fields["fault"] = ValueFault(fields["fault"])
    detail_class = _KINDS.get(class_name)
    if detail_class is None:
        return None
    arguments = {
        name: tuple(value) if isinstance(value, list) else value
        for name, value in fields.items()
    }
    return detail_class(**arguments)


_KINDS: dict[str, type[Detail]] = {
    name: kind
    for name, kind in globals().items()
    if isinstance(kind, type) and issubclass(kind, Detail) and kind is not Detail
}
