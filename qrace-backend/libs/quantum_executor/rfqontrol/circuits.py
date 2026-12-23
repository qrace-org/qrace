# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Reads a job's circuit with rfqontrol before it is compiled: whether the device takes it,
where its acquisitions go and what its cal blocks and defcals do on the device's frames

The circuit is converted and timed as it was written, on a device configuration of the
device's qubits and couplers with a stand-in for every calibrated pulse, so that what is
refused here does not change with the calibration.
"""

import functools
import re
from dataclasses import dataclass
from typing import Any, Dict, List, NoReturn, Optional, Tuple

import numpy as np
import rfqontrol
from rfqontrol import DeviceConfig, ProgramSummary, RfqontrolError
from rfqontrol.operations import (
    IQIntegration,
    LoopStrategy,
    NumericalPulse,
    SetClockFrequency,
    ShiftClockPhase,
    SquarePulse,
    ThresholdedIQIntegration,
    Trace,
)

from libs.device_parameters import BackendConfig
from utils.exc import UnsupportedCircuitError

from ..base.circuits import CircuitReadout, Measurement, QasmCircuit
from ..base.frames import FRAME_NAME_REGEX, Frame
from ..base.pulse_limits import get_calibrated_frame_frequencies
from ..base.pulses import (
    Capture,
    FrameUse,
    FrequencySetting,
    Play,
    PulseOperation,
    PulseUse,
)
from .configuration import get_reading_config

# the most operations a circuit may write out, its loops and subroutines counted each
# time they are run: a Q1 sequencer holds 16384 instructions, and 100000 operations take
# a few hundred MB to compile
MAX_OPERATIONS = 100_000
# the parameters and qubits each of OpenQASM's standard gates takes
_GATE_ARITIES: Dict[str, Tuple[int, int]] = {
    **{name: (0, 1) for name in ("x", "y", "z", "h", "s", "sdg", "t", "tdg")},
    **{name: (0, 1) for name in ("sx", "sxdg", "id", "i")},
    **{name: (1, 1) for name in ("rx", "ry", "rz", "p", "u1", "phase")},
    "u2": (2, 1),
    **{name: (3, 1) for name in ("u", "U", "u3")},
    **{name: (0, 2) for name in ("cz", "cx", "CX", "swap", "cy", "ch")},
    **{name: (1, 2) for name in ("cp", "cphase", "crx", "cry", "crz")},
    "cu": (4, 2),
    **{name: (0, 3) for name in ("ccx", "cswap")},
}
# why a parameter cannot be computed, as the device's users have been told it
_COMPUTATION_ERRORS: Dict[str, str] = {
    "division by zero": "division by zero",
    "the number is too large": "overflow",
    "the value is not a finite number": "math domain error",
}
_FRAME_NAMES = "q12_drive, q12_readout and q12_q13_coupler"
_CAPTURE_USAGE = "capture_v1(q12_readout, 2us)"
_NOT_CAPTURE_V1 = (
    "only a capture, as capture_v1, may be assigned in a pulse-level block"
)
_UNKEPT_MEASUREMENT = "a measurement that keeps no result is not supported"
_UNDECLARED_CAPTURE_BIT = "a capture is assigned to one declared classical bit"
# the arguments each of OpenPulse's waveform generators takes
_WAVEFORM_ARITIES: Dict[str, int] = {
    "constant": 2,
    "gaussian": 3,
    "sech": 3,
    "gaussian_square": 4,
    "drag": 4,
    "sine": 4,
}
# the refusals of rfqontrol that the device's users have been told in the backend's words
_REASONS: Tuple[Tuple[str, str], ...] = (
    (r"there is no gate named '(.+)'", "gate {0} is not supported"),
    (r"the input '.+' is given no value", "inputs and outputs are not supported"),
    (r"the grammar '(.+)' is not known.*", "calibration grammar {0} is not supported"),
    (
        r"(\d+) qubits? (?:is|are) measured into (\d+) bits?",
        "a measurement of {0} qubits into {1} classical bits is not supported",
    ),
    (
        r"'(.+)' is not a frame;.*",
        "{0} is not a frame the device publishes: they are named " + _FRAME_NAMES,
    ),
    (
        r"a program on this device declares no ports or frames.*",
        "frames other than the device's are not supported: play on q12_drive, "
        "q12_readout or q12_q13_coupler",
    ),
    (r"there is no waveform named '(.+?)';.*", "waveform {0} is not supported"),
    (r"'extern (.+)' is not of a built-in.*", "extern {0} is not supported"),
    (
        r"what '(capture_v[023])' measures is kept nowhere.*",
        "{0} in a pulse-level block is not supported",
    ),
    (
        r"what '(.+)' measures is kept nowhere.*",
        "a {0} that keeps no result is not supported: assign it to a classical bit, "
        "as c[0] = " + _CAPTURE_USAGE,
    ),
    (r"'capture_v\d+' is not converted.*", _NOT_CAPTURE_V1),
    (
        r"'capture_v1' takes a frame and.*",
        "capture_v1 takes a readout frame and a duration, as " + _CAPTURE_USAGE,
    ),
    (
        r"'(play|shift_phase|set_phase|shift_frequency|set_frequency)' takes a frame.*",
        "{0} takes a frame and one argument",
    ),
    (
        r"expected a duration, such as 100ns",
        "a duration of other than a number and a unit is not supported",
    ),
    (
        r"there is no '(.+)' in a calibration;.*",
        "{0} in a pulse-level block is not supported",
    ),
    (
        r"the duration of a waveform is above 0",
        "a waveform of no samples is not supported",
    ),
)
_COMMENT_REGEX = re.compile(r"//[^\n]*|/\*.*?\*/", re.DOTALL)
_APPLICATION_REGEX = re.compile(
    r"\s*(?P<modifiers>(?:(?:ctrl|negctrl|inv|pow)\b[^@]*@\s*)*)(?P<name>[^\W\d]\w*)\s*"
)


@dataclass(frozen=True)
class GateNeed:
    """A calibrated pulse that a circuit's gates need

    Attributes:
        kind: the pulse needed: a qubit's drive or readout, or a coupler's flux
        qubit_ids: the numbers in the ids of the qubit, or of the coupler's two
    """

    kind: str
    qubit_ids: Tuple[int, ...]


@dataclass(frozen=True)
class ReadCircuit:
    """A circuit as read for a device

    Attributes:
        readout: where its acquisitions go
        labels: the label of each acquisition channel's results, in the channels' order
        pulses: what its cal blocks and defcals do on the frames; none if it has neither
        needs: the calibrated pulses its gates need, in the order they first need them
        frames: the published frames it uses, in the order it first uses them
    """

    readout: CircuitReadout
    labels: Tuple[str, ...]
    pulses: Optional[PulseUse]
    needs: Tuple[GateNeed, ...]
    frames: Tuple[str, ...]


def read_circuit(circuit: QasmCircuit, backend_config: BackendConfig) -> ReadCircuit:
    """Reads a circuit of a gate-level job for the device, each circuit qubit i being
    the device's i-th qubit

    What the device's calibration holds, as which qubits are calibrated, is not checked:
    it may change before the circuit runs.

    Args:
        circuit: the circuit as uploaded
        backend_config: the device's backend config

    Returns:
        the circuit as read

    Raises:
        UnsupportedCircuitError: the circuit is not one the device takes, with the reason
    """
    summary = _get_summary(circuit)
    num_clbits = _check_size(circuit, summary, backend_config)
    _check_declarations(summary)
    _check_assignments(circuit.qasm, summary)

    device_config = _get_reading_config(circuit.qasm, backend_config)
    try:
        schedule = rfqontrol.convert_to_schedule(
            circuit.qasm,
            time_step=backend_config.general_config.dt,
            device=device_config,
            loop_strategy=LoopStrategy.UNROLLED,
            max_operations=MAX_OPERATIONS,
        )
        if circuit.num_clbits is not None and num_clbits != circuit.num_clbits:
            raise UnsupportedCircuitError(
                f"circuit {circuit.name} declares {circuit.num_clbits} classical bits, "
                f"but its OpenQASM has {num_clbits}"
            )
        timed = rfqontrol.compile_to_device(schedule, device_config)
    except RfqontrolError as exp:
        _raise_refusal(exp, circuit.qasm, summary)

    bits = _get_bit_indices(summary)
    acquisitions: Dict[str, int] = {}
    needs: Dict[GateNeed, None] = {}
    frames: Dict[str, None] = {}
    operations: List[PulseOperation] = []
    dt = backend_config.general_config.dt
    for timed_operation in timed.leaf_operations:
        op = timed_operation.operation
        if isinstance(op, ShiftClockPhase):
            kind, _, name = op.clock.partition(".")
            if kind in ("frame", "placeholder"):
                frames[name] = None
                operations.append(FrameUse(frame=name))
            else:
                # a gate's phase shift, on the clock of a qubit's drive
                needs[GateNeed("drive", (_get_qubit_id(kind),))] = None
        elif isinstance(op, SetClockFrequency):
            name = op.clock.partition(".")[2]
            frames[name] = None
            if op.frequency is not None:
                operations.append(FrequencySetting(name, frequency=op.frequency))
        elif isinstance(op, (SquarePulse, NumericalPulse)):
            kind, name, *line = op.port.split(":")
            if kind == "gate":
                needs[_get_need(name, line[0])] = None
            else:
                frames[name] = None
                operations.append(_get_play(name, op, timed_operation.duration, dt))
        elif isinstance(op, (IQIntegration, ThresholdedIQIntegration, Trace)):
            kind, name, *line = op.port.split(":")
            if kind == "gate":
                needs[_get_need(name, line[0])] = None
                acquisitions[op.acq_label] = _get_qubit_id(name)
            else:
                frames[name] = None
                _check_capture(name, op)
                operations.append(Capture(name, duration=timed_operation.duration))
                acquisitions[op.acq_label] = Frame.from_name(name).qubit_ids[0]

    measurements = []
    for label, bit in schedule.acquisitions.items():
        if bit not in bits:
            raise UnsupportedCircuitError(_UNKEPT_MEASUREMENT)
        measurements.append(Measurement(qubit_id=acquisitions[label], clbit=bits[bit]))
    blocks = schedule.calibration_blocks
    return ReadCircuit(
        readout=CircuitReadout(
            name=circuit.name,
            num_clbits=num_clbits,
            measurements=tuple(measurements),
        ),
        labels=tuple(schedule.acquisitions),
        pulses=(
            PulseUse(
                operations=tuple(operations),
                duration=sum(block.duration for block in blocks),
            )
            if blocks
            else None
        ),
        needs=tuple(needs),
        frames=tuple(frames),
    )


def _get_summary(circuit: QasmCircuit) -> ProgramSummary:
    """Reads what the circuit declares

    Raises:
        UnsupportedCircuitError: circuit {name} is not valid OpenQASM 3: {error}
        UnsupportedCircuitError: include {file} is not supported
        UnsupportedCircuitError: a register's size must be a whole number, not {size}
        UnsupportedCircuitError: an expression cannot be computed: {reason}
    """
    try:
        return rfqontrol.inspect_program(circuit.qasm)
    except RfqontrolError as exp:
        reason = _get_reason(exp)
        included = re.match(r"the file '(.*)' is included", reason)
        if included:
            raise UnsupportedCircuitError(
                f"include {included[1]} is not supported"
            ) from exp
        if reason in _COMPUTATION_ERRORS:
            raise UnsupportedCircuitError(
                f"an expression cannot be computed: {_COMPUTATION_ERRORS[reason]}"
            ) from exp
        if reason.startswith("the size of ") and exp.line is not None:
            line = circuit.qasm.split("\n")[exp.line - 1]
            size = line[exp.column - 1 :].partition("]")[0].lstrip("[ ").strip()
            raise UnsupportedCircuitError(
                f"a register's size must be a whole number, not {size}"
            ) from exp

        prefix = f"circuit {circuit.name} is not valid OpenQASM 3"
        if exp.line is None:
            raise UnsupportedCircuitError(f"{prefix}: {reason}") from exp
        # rfqontrol counts columns from 1, the job's errors from 0
        raise UnsupportedCircuitError(
            f"{prefix}: line {exp.line}, column {exp.column - 1}: {reason}",
            line=exp.line,
            column=exp.column - 1,
        ) from exp


def _check_size(
    circuit: QasmCircuit, summary: ProgramSummary, backend_config: BackendConfig
) -> int:
    """Checks the circuit's qubits and classical bits are within the device's, counted
    without making its registers, and gets the number of its classical bits

    Raises:
        UnsupportedCircuitError: circuit {name} has {n} qubits, but the device has {m}
        UnsupportedCircuitError: circuit {name} has {n} classical bits, but the device
            takes at most {max_clbits}
    """
    declared = sum(reg.size for reg in summary.qubit_registers if reg.is_global)
    highest = summary.highest_hardware_qubit
    num_qubits = max(declared, 0 if highest is None else highest + 1)
    max_qubits = len(backend_config.device_config.qubit_numbers)
    if num_qubits > max_qubits:
        raise UnsupportedCircuitError(
            f"circuit {circuit.name} has {num_qubits} qubits, "
            f"but the device has {max_qubits}"
        )
    num_clbits = sum(reg.size for reg in summary.bit_registers if reg.is_global)
    max_clbits = backend_config.general_config.max_clbits
    if num_clbits > max_clbits:
        raise UnsupportedCircuitError(
            f"circuit {circuit.name} has {num_clbits} classical bits, "
            f"but the device takes at most {max_clbits}"
        )
    return num_clbits


def _check_declarations(summary: ProgramSummary) -> None:
    """Refuses the defcals and externs the device takes none of

    Raises:
        UnsupportedCircuitError: a defcal of other than physical qubits is not supported
        UnsupportedCircuitError: a defcal with a result, as of measure, is not supported
        UnsupportedCircuitError: a defcal of reset is not supported
        UnsupportedCircuitError: extern {name} is not supported
    """
    for calibration in summary.calibrations:
        if not all(qubit.startswith("$") for qubit in calibration.qubits):
            raise UnsupportedCircuitError(
                "a defcal of other than physical qubits, as $0, is not supported"
            )
        if calibration.has_result or calibration.name == "measure":
            raise UnsupportedCircuitError(
                "a defcal with a result, as of measure, is not supported"
            )
        if calibration.name == "reset":
            raise UnsupportedCircuitError("a defcal of reset is not supported")
    for extern in summary.externs:
        if extern.name in ("capture_v0", "capture_v2", "capture_v3"):
            raise UnsupportedCircuitError(f"extern {extern.name} is not supported")


def _check_assignments(qasm: str, summary: ProgramSummary) -> None:
    """Refuses an assignment to a classical bit of other than what is measured into it,
    which rfqontrol leaves out of the results

    Raises:
        UnsupportedCircuitError: an assignment to a classical bit is not supported
    """
    names = {reg.name for reg in summary.bit_registers}
    if not names:
        return
    source = _get_uncommented(qasm)
    assignment = (
        rf"(?<![\w$.])(?:{'|'.join(map(re.escape, names))})\s*(?:\[[^\]]*\]\s*)?"
        r"(?:=(?!=)|(?:\*\*|<<|>>|[|&^~+\-*/%])=)"
    )
    for match in re.finditer(assignment, source):
        declaration = re.search(
            r"\b(?:bit|creg)\s*(?:\[[^\]]*\]\s*)?$", source[: match.start()]
        )
        value = source[match.end() :].lstrip()
        if not declaration and not re.match(r"measure\b|[^\W\d]\w*\s*\(", value):
            raise UnsupportedCircuitError(
                "an assignment to a classical bit is not supported: a job's results "
                "are what is measured into its bits"
            )


def _get_reading_config(qasm: str, backend_config: BackendConfig) -> DeviceConfig:
    """Gets the device configuration to read the circuit by: its calibrated frames, and a
    stand-in for each other frame the circuit names, for the limits to refuse"""
    device = backend_config.device_config
    calibrated = get_calibrated_frame_frequencies(backend_config)
    frames = [
        (name, f"frame:{name}", frequency) for name, frequency in calibrated.items()
    ]
    named = set(re.findall(r"\bq\d+(?:_q\d+)?_(?:drive|readout|coupler)\b", qasm))
    frames += [
        (name, f"placeholder:{name}", 1e9)
        for name in sorted(named - set(calibrated))
        if FRAME_NAME_REGEX.match(name) and Frame.from_name(name).name == name
    ]
    return _get_cached_reading_config(
        tuple(device.qubit_numbers),
        tuple(pair for pair, _ in device.qubit_ids_coupler_map),
        tuple(frames),
    )


@functools.lru_cache(maxsize=16)
def _get_cached_reading_config(
    qubit_ids: Tuple[int, ...],
    couplings: Tuple[Tuple[int, int], ...],
    frames: Tuple[Tuple[str, str, float], ...],
) -> DeviceConfig:
    """get_reading_config, made once for the same device"""
    return get_reading_config(qubit_ids, couplings, frames)


def _raise_refusal(exp: RfqontrolError, qasm: str, summary: ProgramSummary) -> NoReturn:
    """Refuses a circuit that rfqontrol refuses, in the backend's words where the
    device's users have been told the reason in them

    Raises:
        UnsupportedCircuitError: always, with the reason
    """
    reason = _get_reason(exp)
    uncoupled = re.match(r"CZ is on '(\w+)' and '(\w+)', which no edge", reason)
    if uncoupled:
        raise UnsupportedCircuitError(
            f"qubits {uncoupled[1]} and {uncoupled[2]} have no coupler"
        ) from exp

    application = None
    if exp.line is not None:
        application = _get_application(qasm, exp.line, exp.column, summary)
    if application is not None:
        name, arity, got = application
        if arity != got:
            raise UnsupportedCircuitError(_get_arity_message(name, arity, got)) from exp
    if reason in _COMPUTATION_ERRORS:
        what = (
            "an expression cannot be computed"
            if application is None
            else f"gate {application[0]} has a parameter that cannot be computed"
        )
        raise UnsupportedCircuitError(f"{what}: {_COMPUTATION_ERRORS[reason]}") from exp

    is_of_a_value = re.fullmatch(
        r"'\w+' is not a constant or a variable|a value from .*", reason
    )
    if is_of_a_value and application is not None:
        raise UnsupportedCircuitError(
            f"gate {application[0]} has a parameter that is not a number"
        ) from exp
    waveform = re.match(r"'(\w+)' takes ", reason)
    if waveform and waveform[1] in _WAVEFORM_ARITIES:
        raise UnsupportedCircuitError(
            f"waveform {waveform[1]} takes {_WAVEFORM_ARITIES[waveform[1]]} arguments"
        ) from exp
    indexed = re.fullmatch(r"'(\w+)' has \d+ members; there is no -?\d+", reason)
    if indexed:
        bit_names = {reg.name for reg in summary.bit_registers}
        kind = "classical bit" if indexed[1] in bit_names else "qubit"
        raise UnsupportedCircuitError(
            f"{kind} {indexed[1]} is indexed by other than one number of its own"
        ) from exp
    undeclared = re.fullmatch(r"'(\w+)' is not a declared (qubit|bit)", reason)
    if undeclared:
        if undeclared[2] == "qubit":
            raise UnsupportedCircuitError(
                f"qubit {undeclared[1]} is not declared"
            ) from exp
        raise UnsupportedCircuitError(_UNDECLARED_CAPTURE_BIT) from exp

    for pattern, message in _REASONS:
        matched = re.fullmatch(pattern, reason)
        if matched:
            raise UnsupportedCircuitError(message.format(*matched.groups())) from exp
    raise UnsupportedCircuitError(f"rfqontrol refuses the circuit: {reason}") from exp


def _get_reason(exp: RfqontrolError) -> str:
    """rfqontrol's reason, without the kind of error and the place it starts with"""
    return re.sub(r"^[a-z ]+: (?:line \d+, column \d+: )?", "", str(exp))


def _get_application(
    qasm: str, line: int, column: int, summary: ProgramSummary
) -> Optional[Tuple[str, Tuple[int, int], Tuple[int, int]]]:
    """Gets the gate applied by the statement at the line and column: its name, the
    parameters and qubits it takes and those it is given; None if the statement is not
    one of a gate known, without modifiers"""
    source = _get_uncommented(qasm)
    lines = source.split("\n")
    offset = sum(len(text) + 1 for text in lines[: line - 1]) + column - 1
    start = max(source.rfind(mark, 0, offset) for mark in ";{}") + 1
    end = source.find(";", offset)
    statement = source[start : None if end < 0 else end]

    matched = _APPLICATION_REGEX.match(statement)
    if matched is None or matched["modifiers"]:
        return None
    name, rest = matched["name"], statement[matched.end() :]
    num_parameters = 0
    if rest.startswith("("):
        parameters, rest = _split_bracketed(rest)
        num_parameters = len(parameters)
    num_qubits = len([part for part in _split_top_level(rest) if part.strip()])
    got = (num_parameters, num_qubits)

    arity = _GATE_ARITIES.get(name)
    if arity is None:
        arity = _get_defined_arity(source, name)
    if arity is None:
        arities = [
            (calibration.argument_count, len(calibration.qubits))
            for calibration in summary.calibrations
            if calibration.name == name
        ]
        arity = got if got in arities else (arities[-1] if arities else None)
    return None if arity is None else (name, arity, got)


def _get_defined_arity(source: str, name: str) -> Optional[Tuple[int, int]]:
    """The parameters and qubits the program's definition of the gate takes, if it has
    one"""
    definition = re.search(
        rf"\bgate\s+{re.escape(name)}(?!\w)\s*(?:\(([^)]*)\))?([^{{]*)\{{", source
    )
    if definition is None:
        return None
    parameters, qubits = (definition[1] or "").split(","), definition[2].split(",")
    return (
        len([part for part in parameters if part.strip()]),
        len([part for part in qubits if part.strip()]),
    )


def _split_bracketed(text: str) -> Tuple[List[str], str]:
    """Splits text that starts with ( into the parts of the brackets and what follows"""
    depth = 0
    for index, character in enumerate(text):
        depth += {"(": 1, ")": -1}.get(character, 0)
        if depth == 0:
            inner = text[1:index]
            parts = _split_top_level(inner) if inner.strip() else []
            return parts, text[index + 1 :]
    return [], ""


def _split_top_level(text: str) -> List[str]:
    """Splits text at its commas outside any brackets"""
    parts, depth, start = [], 0, 0
    for index, character in enumerate(text):
        depth += {"(": 1, "[": 1, ")": -1, "]": -1}.get(character, 0)
        if character == "," and depth == 0:
            parts.append(text[start:index])
            start = index + 1
    return parts + [text[start:]]


def _get_arity_message(name: str, arity: Tuple[int, int], got: Tuple[int, int]) -> str:
    """Says what the gate takes and what it got"""
    (parameters, qubits), (num_parameters, num_qubits) = arity, got
    given = []
    if num_parameters != parameters:
        given.append(_get_quantity(num_parameters, "parameter"))
    if num_qubits != qubits:
        given.append(_get_quantity(num_qubits, "qubit"))
    return (
        f"gate {name} takes {_get_quantity(parameters, 'parameter')} and "
        f"{_get_quantity(qubits, 'qubit')}, but got {' and '.join(given)}"
    )


def _get_quantity(count: int, noun: str) -> str:
    """The count of the noun in words, as 1 qubit or 2 qubits"""
    return f"{count} {noun}" if count == 1 else f"{count} {noun}s"


def _get_uncommented(qasm: str) -> str:
    """The program with its comments blanked, its lines and columns kept"""
    return _COMMENT_REGEX.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), qasm)


def _get_bit_indices(summary: ProgramSummary) -> Dict[str, int]:
    """The index of each classical bit of the program's global registers, by the names
    rfqontrol gives it, as c or c[1]; a name a local register shares is left out"""
    local_names = {reg.name for reg in summary.bit_registers if not reg.is_global}
    indices: Dict[str, int] = {}
    first = 0
    for register in summary.bit_registers:
        if not register.is_global:
            continue
        if register.name not in local_names:
            if register.size == 1:
                indices[register.name] = first
            for index in range(register.size):
                indices[f"{register.name}[{index}]"] = first + index
        first += register.size
    return indices


def _get_qubit_id(element_name: str) -> int:
    """The number in the qubit's element name, e.g. 6 of q06"""
    return int(element_name.lstrip("q"))


def _get_need(name: str, line: str) -> GateNeed:
    """The calibrated pulse a gate's pulse on the element's line needs"""
    if line == "fl":
        return GateNeed("coupler", tuple(map(_get_qubit_id, name.split("_"))))
    kind = "drive" if line == "mw" else "read"
    return GateNeed(kind, (_get_qubit_id(name),))


def _get_play(name: str, pulse: Any, duration: float, dt: float) -> Play:
    """Gets the play of a pulse on a frame

    Raises:
        UnsupportedCircuitError: a waveform has samples of a magnitude beyond 1
    """
    if isinstance(pulse, SquarePulse):
        num_samples = round(duration / dt)
        peak = abs(pulse.amplitude)
        total = num_samples * peak**2
    else:
        # its last sample is there for the last one's time to end at
        samples = np.abs(np.asarray(pulse.samples[:-1]) * pulse.amplitude)
        num_samples = len(samples)
        peak = float(np.max(samples))
        total = float(np.sum(samples**2))
    if peak > 1 + 1e-9:
        raise UnsupportedCircuitError("a waveform has samples of a magnitude beyond 1")
    return Play(frame=name, num_samples=num_samples, peak=peak, energy=total * dt)


def _check_capture(name: str, capture: Any) -> None:
    """Refuses a capture on a frame that is not capture_v1's of a readout frame

    Raises:
        UnsupportedCircuitError: only a capture, as capture_v1, may be assigned
        UnsupportedCircuitError: capture_v1 takes a readout frame and a duration
    """
    if not isinstance(capture, IQIntegration):
        raise UnsupportedCircuitError(_NOT_CAPTURE_V1)
    if Frame.from_name(name).kind != "readout":
        raise UnsupportedCircuitError(
            f"capture_v1 takes a readout frame and a duration, as {_CAPTURE_USAGE}"
        )
