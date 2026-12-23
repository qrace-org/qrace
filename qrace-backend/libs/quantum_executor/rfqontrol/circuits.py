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
from dataclasses import dataclass
from typing import Any, Dict, List, NoReturn, Optional, Tuple

import numpy as np
import rfqontrol
from rfqontrol import (
    DeviceConfig,
    ProgramSummary,
    RfqontrolError,
    Schedule,
    errors,
)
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
from ..base.frames import Frame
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
# why a parameter cannot be computed, as the device's users have been told it
_VALUE_FAULTS: Dict[errors.ValueFault, str] = {
    errors.ValueFault.DIVISION_BY_ZERO: "division by zero",
    errors.ValueFault.OVERFLOW: "overflow",
    errors.ValueFault.NOT_FINITE: "math domain error",
}
# the calls of a calibration that act on a frame, each taking it and one argument
_FRAME_INSTRUCTIONS = (
    "play",
    "shift_phase",
    "set_phase",
    "shift_frequency",
    "set_frequency",
)
_FRAME_NAMES = "q12_drive, q12_readout and q12_q13_coupler"
_CAPTURE_USAGE = "capture_v1(q12_readout, 2us)"
_NOT_CAPTURE_V1 = (
    "only a capture, as capture_v1, may be assigned in a pulse-level block"
)
_NOT_A_NUMBER = "Identifier is not a number"
_UNKEPT_MEASUREMENT = "a measurement that keeps no result is not supported"
_UNDECLARED_CAPTURE_BIT = "a capture is assigned to one declared classical bit"
# the node of OpenPulse's syntax tree each way of writing a value is, as a refusal of a
# waveform has named it
_NODE_TYPES: Dict[str, str] = {
    "name": "Identifier",
    "integer": "IntegerLiteral",
    "float": "FloatLiteral",
    "imaginary": "ImaginaryLiteral",
    "duration": "DurationLiteral",
    "boolean": "BooleanLiteral",
    "bitstring": "BitstringLiteral",
    "unary": "UnaryExpression",
    "binary": "BinaryExpression",
    "index": "IndexExpression",
    "cast": "Cast",
    "concatenation": "Concatenation",
    "durationof": "DurationOf",
    "sizeof": "SizeOf",
}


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
        refusal: why it cannot run although it was read, for the device's limits to
            refuse in their words first; none if it can
    """

    readout: CircuitReadout
    labels: Tuple[str, ...]
    pulses: Optional[PulseUse]
    needs: Tuple[GateNeed, ...]
    frames: Tuple[str, ...]
    refusal: Optional[str] = None


def read_circuit(circuit: QasmCircuit, backend_config: BackendConfig) -> ReadCircuit:
    """Reads a circuit of a gate-level job for the device, each circuit qubit i being
    the device's i-th qubit

    What the device's calibration holds, as which qubits are calibrated, is not checked:
    it may change before the circuit runs.

    Args:
        circuit: the circuit as uploaded
        backend_config: the device's backend config

    Returns:
        the circuit as read; one that moves a frame below 0 Hz has only that among its
        pulses, and a refusal

    Raises:
        UnsupportedCircuitError: the circuit is not one the device takes, with the reason
    """
    summary = _get_summary(circuit)
    num_clbits = _check_size(circuit, summary, backend_config)
    _check_declarations(summary)

    dt = backend_config.general_config.dt
    try:
        schedule, device_config, missing_frame = _convert(
            circuit, summary, backend_config
        )
    except RfqontrolError as exp:
        if isinstance(exp.detail, errors.NegativeFrequency):
            _check_num_clbits(circuit, num_clbits)
            return _get_refused_setting(circuit, num_clbits, exp.detail, exp.reason)
        _raise_refusal(exp, summary)
    bits = _get_bit_indices(summary)
    if any(bit not in bits for bit in schedule.acquisitions.values()):
        raise UnsupportedCircuitError(_UNKEPT_MEASUREMENT)
    _check_assignments(schedule.assigned_bits, summary)
    _check_num_clbits(circuit, num_clbits)
    try:
        timed = rfqontrol.compile_to_device(schedule, device_config)
    except RfqontrolError as exp:
        _raise_refusal(exp, summary)

    acquisitions: Dict[str, int] = {}
    needs: Dict[GateNeed, None] = {}
    frames: Dict[str, None] = {}
    operations: List[PulseOperation] = []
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

    if missing_frame is not None and missing_frame not in frames:
        # only delayed or barred, which leaves no operation to show it
        frames[missing_frame] = None
        operations.append(FrameUse(frame=missing_frame))

    measurements = [
        Measurement(qubit_id=acquisitions[label], clbit=bits[bit])
        for label, bit in schedule.acquisitions.items()
    ]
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


def _get_refused_setting(
    circuit: QasmCircuit,
    num_clbits: int,
    setting: errors.NegativeFrequency,
    reason: str,
) -> ReadCircuit:
    """A circuit that moves a frame below 0 Hz, which rfqontrol does not convert, as the
    setting of the frame's frequency alone: the device's limits are on how far a frame
    moves, and say that it is too far"""
    return ReadCircuit(
        readout=CircuitReadout(
            name=circuit.name, num_clbits=num_clbits, measurements=()
        ),
        labels=(),
        pulses=PulseUse(
            operations=(FrequencySetting(setting.frame, frequency=setting.hertz),),
            duration=0.0,
        ),
        needs=(),
        frames=(setting.frame,),
        refusal=f"rfqontrol refuses the circuit: {reason}",
    )


def _check_num_clbits(circuit: QasmCircuit, num_clbits: int) -> None:
    """Checks the circuit says it has as many classical bits as its OpenQASM declares

    Raises:
        UnsupportedCircuitError: circuit {name} declares {n} classical bits, but its
            OpenQASM has {m}
    """
    if circuit.num_clbits is not None and num_clbits != circuit.num_clbits:
        raise UnsupportedCircuitError(
            f"circuit {circuit.name} declares {circuit.num_clbits} classical bits, "
            f"but its OpenQASM has {num_clbits}"
        )


def _get_summary(circuit: QasmCircuit) -> ProgramSummary:
    """Reads what the circuit declares

    Raises:
        UnsupportedCircuitError: circuit {name} is not valid OpenQASM 3: {error}
        UnsupportedCircuitError: include {file} is not supported
        UnsupportedCircuitError: a register's size must be a whole number, not {size}
        UnsupportedCircuitError: an expression cannot be computed: {reason}
        UnsupportedCircuitError: Identifier is not a number
    """
    try:
        return rfqontrol.inspect_program(circuit.qasm)
    except RfqontrolError as exp:
        if isinstance(
            exp.detail, (errors.MissingInclude, errors.RegisterSize, errors.Computation)
        ):
            raise UnsupportedCircuitError(_get_refusal(exp.detail)) from exp
        # what is evaluated here is a register's size
        if isinstance(exp.detail, errors.UnknownValue):
            raise UnsupportedCircuitError(_NOT_A_NUMBER) from exp

        prefix = f"circuit {circuit.name} is not valid OpenQASM 3"
        if exp.line is None:
            raise UnsupportedCircuitError(f"{prefix}: {exp.reason}") from exp
        # rfqontrol counts columns from 1, the job's errors from 0
        raise UnsupportedCircuitError(
            f"{prefix}: line {exp.line}, column {exp.column - 1}: {exp.reason}",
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


def _check_assignments(assigned_bits: List[str], summary: ProgramSummary) -> None:
    """Refuses an assignment to a classical bit of other than what is measured into it,
    which rfqontrol leaves out of the results

    Args:
        assigned_bits: the bits given values other than by measurement, as c or c[1]
        summary: what the circuit declares

    Raises:
        UnsupportedCircuitError: an assignment to a classical bit is not supported
    """
    names = {reg.name for reg in summary.bit_registers if reg.is_global}
    if any(bit.partition("[")[0] in names for bit in assigned_bits):
        raise UnsupportedCircuitError(
            "an assignment to a classical bit is not supported: a job's results "
            "are what is measured into its bits"
        )


def _convert(
    circuit: QasmCircuit, summary: ProgramSummary, backend_config: BackendConfig
) -> Tuple[Schedule, DeviceConfig, Optional[str]]:
    """Converts the circuit for the device's calibrated frames; if it uses a frame of the
    device's that is not calibrated, converts it again with a stand-in for each, for the
    device's limits to refuse

    Returns:
        the schedule, the device configuration it was converted for, and the first frame
        it uses that is not calibrated, if any

    Raises:
        RfqontrolError: rfqontrol refuses the circuit
    """
    calibrated = get_calibrated_frame_frequencies(backend_config)
    frames = [
        (name, f"frame:{name}", frequency) for name, frequency in calibrated.items()
    ]
    device_config = _get_reading_config(backend_config, frames)
    missing = None
    try:
        schedule = _get_schedule(circuit, device_config, backend_config)
    except RfqontrolError as exp:
        missing = _get_unknown_frame(exp, summary)
        if missing is None or not _is_frame_name(missing):
            raise
        frames += [
            (name, f"placeholder:{name}", 1e9)
            for name in summary.frames
            if name not in calibrated and _is_frame_name(name)
        ]
        device_config = _get_reading_config(backend_config, frames)
        schedule = _get_schedule(circuit, device_config, backend_config)
    return schedule, device_config, missing


def _get_schedule(
    circuit: QasmCircuit, device_config: DeviceConfig, backend_config: BackendConfig
) -> Schedule:
    """Gets rfqontrol's schedule of the circuit on the device configuration"""
    return rfqontrol.convert_to_schedule(
        circuit.qasm,
        time_step=backend_config.general_config.dt,
        device=device_config,
        loop_strategy=LoopStrategy.UNROLLED,
        max_operations=MAX_OPERATIONS,
    )


def _get_unknown_frame(exp: RfqontrolError, summary: ProgramSummary) -> Optional[str]:
    """Gets the name rfqontrol takes for no frame of the device, if that is why it
    refuses the circuit: a delay or barrier of such a name it takes for one of a qubit"""
    detail = exp.detail
    if isinstance(detail, errors.UnknownFrame):
        return detail.name
    if isinstance(detail, errors.UndeclaredQubit) and detail.name in summary.frames:
        return detail.name
    return None


def _is_frame_name(name: str) -> bool:
    """Whether the name is one a device's frame may have"""
    try:
        return Frame.from_name(name).name == name
    except ValueError:
        return False


def _get_reading_config(
    backend_config: BackendConfig, frames: List[Tuple[str, str, float]]
) -> DeviceConfig:
    """Gets the device configuration to read circuits by, of the frames given as their
    names, ports and frequencies"""
    device = backend_config.device_config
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


def _raise_refusal(exp: RfqontrolError, summary: ProgramSummary) -> NoReturn:
    """Refuses a circuit that rfqontrol refuses, in the backend's words where the
    device's users have been told the reason in them

    Raises:
        UnsupportedCircuitError: always, with the reason
    """
    detail = exp.detail
    unknown_frame = _get_unknown_frame(exp, summary)
    if unknown_frame is not None:
        detail = errors.UnknownFrame(unknown_frame)
    message = None if detail is None else _get_refusal(detail)
    if message is None:
        message = f"rfqontrol refuses the circuit: {exp.reason}"
    raise UnsupportedCircuitError(message) from exp


def _get_refusal(detail: errors.Detail) -> Optional[str]:
    """Words what rfqontrol refuses a circuit for as the device's users have been told it;
    None if they have not been"""
    match detail:
        case errors.UncoupledQubits(qubits=(first, second)):
            return f"qubits {first} and {second} have no coupler"
        case errors.RepeatedQubit(qubit=qubit):
            return f"qubits {qubit} and {qubit} have no coupler"
        case errors.GateArity():
            return _get_arity_message(detail)
        case errors.UnknownGate(name=name) | errors.NoCalibration(gate=name):
            return f"gate {name} is not supported"
        case errors.Computation(fault=fault, gate=None):
            return f"an expression cannot be computed: {_VALUE_FAULTS[fault]}"
        case errors.Computation(fault=fault, gate=gate):
            return (
                f"gate {gate} has a parameter that cannot be computed: "
                f"{_VALUE_FAULTS[fault]}"
            )
        case (
            errors.NotANumber(gate=gate)
            | errors.UnknownValue(gate=str(gate))
            | errors.MeasuredValue(gate=str(gate))
        ):
            return f"gate {gate} has a parameter that is not a number"
        case errors.UnknownValue(is_duration=True) | errors.NotADuration():
            return "a duration of other than a number and a unit is not supported"
        case errors.UnknownValue(function=str()):
            return _NOT_A_NUMBER
        case errors.NotAWaveform(found=found):
            return f"waveform {_NODE_TYPES.get(found, found)} is not supported"
        case (
            errors.IndexOutOfRange(of_capture=True)
            | errors.NotARegister(of_capture=True)
            | errors.UndeclaredBit(of_capture=True)
            | errors.CaptureTarget()
        ):
            return _UNDECLARED_CAPTURE_BIT
        case (
            errors.IndexOutOfRange(name=str(name), is_of_bits=is_of_bits)
            | errors.NotARegister(name=name, is_of_bits=is_of_bits)
        ):
            kind = "classical bit" if is_of_bits else "qubit"
            return f"{kind} {name} is indexed by other than one number of its own"
        case errors.UndeclaredBit(name=name):
            return f"classical bit {name} is not declared"
        case errors.RegisterSizesDiffer():
            return "a gate on registers of different sizes is not supported"
        case errors.UndeclaredQubit(name=name):
            return f"qubit {name} is not declared"
        case errors.MeasurementSize(qubits=qubits, bits=bits):
            return (
                f"a measurement of {qubits} qubits into {bits} classical bits is not "
                "supported"
            )
        case errors.RegisterSize(written=written):
            return f"a register's size must be a whole number, not {written}"
        case errors.MissingInclude(file=file):
            return f"include {file} is not supported"
        case errors.MissingInput():
            return "inputs and outputs are not supported"
        case errors.UnknownGrammar(name=name):
            return f"calibration grammar {name} is not supported"
        case errors.UnknownExtern(name=name):
            return f"extern {name} is not supported"
        case errors.UnknownFrame(name=name):
            return (
                f"{name} is not a frame the device publishes: they are named "
                f"{_FRAME_NAMES}"
            )
        case errors.FrameDeclaration():
            return (
                "frames other than the device's are not supported: play on q12_drive, "
                "q12_readout or q12_q13_coupler"
            )
        case errors.UnknownWaveform(name=name):
            return f"waveform {name} is not supported"
        case errors.EmptyWaveform():
            return "a waveform of no samples is not supported"
        case errors.ArgumentCount(function="capture_v1"):
            return (
                f"capture_v1 takes a readout frame and a duration, as {_CAPTURE_USAGE}"
            )
        case errors.ArgumentCount(function=name) if name in _FRAME_INSTRUCTIONS:
            return f"{name} takes a frame and one argument"
        case errors.ArgumentCount(function=name, takes=takes):
            counts = " or ".join(map(str, takes))
            return f"waveform {name} takes {counts} arguments"
        case errors.UnknownFunction(name=name):
            return f"{name} in a pulse-level block is not supported"
        case errors.DiscardedCapture(function="capture_v1"):
            return (
                "a capture_v1 that keeps no result is not supported: assign it to a "
                f"classical bit, as c[0] = {_CAPTURE_USAGE}"
            )
        case errors.DiscardedCapture(function=name):
            return f"{name} in a pulse-level block is not supported"
        case errors.UnsupportedCapture() | errors.NotACapture():
            return _NOT_CAPTURE_V1
    return None


def _get_arity_message(arity: errors.GateArity) -> str:
    """Says what the gate takes and what it got"""
    given = []
    if arity.given_arguments != arity.takes_arguments:
        given.append(_get_quantity(arity.given_arguments, "parameter"))
    if arity.given_qubits != arity.takes_qubits:
        given.append(_get_quantity(arity.given_qubits, "qubit"))
    return (
        f"gate {arity.gate} takes "
        f"{_get_quantity(arity.takes_arguments, 'parameter')} and "
        f"{_get_quantity(arity.takes_qubits, 'qubit')}, but got {' and '.join(given)}"
    )


def _get_quantity(count: int, noun: str) -> str:
    """The count of the noun in words, as 1 qubit or 2 qubits"""
    return f"{count} {noun}" if count == 1 else f"{count} {noun}s"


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
