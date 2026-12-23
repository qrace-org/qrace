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
"""The OpenQASM 3 program that rfqontrol compiles of a circuit the backend parsed: its
gates, each done by a defcal of its calibrated pulses, and its
blocks of pulses, on the frames of the hardware config's ports and clocks"""

import math
from dataclasses import dataclass, field
from typing import Dict, List, Optional, Sequence, Set, Tuple

from utils.exc import UnsupportedCircuitError

from ..base import gates
from .device import (
    RELAXATION_DURATION,
    RESET_DURATION,
    TIMEGRID,
    Device,
    Qubit,
    get_element_name,
)
from .waveforms import (
    SAMPLE_TIME,
    format_samples,
    get_drag_samples,
    get_soft_square_samples,
)

# the bits the program measures into, and those its blocks capture into
MEASURED = "m"
CAPTURED = "p"


@dataclass(frozen=True)
class Program:
    """The program of a circuit, and where each acquisition of it is kept

    Attributes:
        text: the OpenQASM 3 program
        labels: the label of each acquisition channel's results, in the channels' order
    """

    text: str
    labels: Tuple[str, ...]


@dataclass
class _Frames:
    """The frames a program plays on, by their names in it, each with its port, its
    frequency and, for an acquisition, the clock it shares with its readout"""

    declared: Dict[str, Tuple[str, float, Optional[str]]] = field(default_factory=dict)

    def add(
        self, name: str, port: str, frequency: float, clock: Optional[str] = None
    ) -> str:
        self.declared.setdefault(name, (port, frequency, clock))
        return name


def get_program(
    circuit: gates.NativeCircuit,
    device: Device,
    qubit_ids: Sequence[int],
    ahead: Set[int],
    frame_frequencies: Dict[str, float],
    dt: float,
) -> Program:
    """Gets the program of a circuit, each circuit qubit i being the device's qubit
    qubit_ids[i], which the program declares as q[i]

    Every shot starts idle for the transmons to relax. A gate is done by a defcal of its
    calibrated pulses; a phase shift on the drive of a qubit whose carrier it moves ahead
    is negated. The measurements of a run of them start together, but one into a bit that
    one before it measures into follows it. A measurement and a capture are each kept
    under a bit of their own, every shot.

    Args:
        circuit: the circuit, as the backend parsed it
        device: the device's calibrated pulses
        qubit_ids: the device's qubit of each circuit qubit, by the number in its id
        ahead: the qubits whose carrier a positive phase shift moves ahead
        frame_frequencies: the calibrated frequency of each frame the device publishes
        dt: the time step of the circuit's samples, in seconds

    Returns:
        the program

    Raises:
        UnsupportedCircuitError: qubit {name} is not calibrated
        UnsupportedCircuitError: qubits {a} and {b} have no coupler
        UnsupportedCircuitError: frame {name} is not one of the device's: {names}
        UnsupportedCircuitError: a block's samples are {dt} s apart, but rfqontrol plays one a nanosecond
    """
    writer = _Writer(device, qubit_ids, ahead, frame_frequencies, dt)
    gate_list = list(circuit.gates)
    for index, gate in enumerate(gate_list):
        is_first = index == 0 or not isinstance(gate_list[index - 1], gates.Measure)
        if isinstance(gate, gates.Measure) and is_first:
            writer.align({measure.qubit for measure in _get_run(gate_list[index:])})
        writer.add(gate)
    return writer.get_program(circuit.num_qubits)


def _get_run(gate_list: List[gates.Gate]) -> List[gates.Measure]:
    """Gets the measurements that start together at the head of a list of gates: those up
    to the next gate that is not one, or to one into a bit that one before it measures into,
    which follows it"""
    run: List[gates.Measure] = []
    for gate in gate_list:
        if not isinstance(gate, gates.Measure) or gate.clbit in {m.clbit for m in run}:
            break
        run.append(gate)
    return run


class _Writer:
    """Writes a program, gate by gate"""

    def __init__(
        self,
        device: Device,
        qubit_ids: Sequence[int],
        ahead: Set[int],
        frame_frequencies: Dict[str, float],
        dt: float,
    ):
        self.device = device
        self.qubit_ids = list(qubit_ids)
        self.ahead = ahead
        self.frame_frequencies = frame_frequencies
        self.dt = dt
        self.frames = _Frames()
        self.defcals: Dict[str, str] = {}
        self.statements: List[str] = []
        self.blocks: List[str] = []
        # the label of each acquisition, by its channel
        self.labels: Dict[int, str] = {}
        self.measured = 0
        # the qubit last measured into each bit, which a measurement into it follows
        self.bit_qubits: Dict[int, int] = {}
        self.captured = 0
        # the frames whose frequency a block changes, which each shot starts at its own
        self.retuned: Dict[str, float] = {}
        self.waveforms = 0
        # the frames of the block being added
        self.block_frames: List[str] = []

    def get_program(self, num_qubits: int) -> Program:
        """Gets the program of the gates added"""
        lines = ["OPENQASM 3;", 'defcalgrammar "openpulse";', "", "cal {"]
        ports = []
        for name, (port, frequency, clock) in self.frames.declared.items():
            if port not in ports:
                ports.append(port)
                lines.append(f"    port {port};")
            if clock is not None:
                lines.append(f"    @rfqontrol.clock {clock}")
            lines.append(
                f"    frame {name} = newframe({port}, {_format_number(frequency)}, 0.0);"
            )
        if self.captured:
            lines.append(f"    bit[{self.captured}] {CAPTURED};")
        lines += ["}", ""]
        lines += list(self.defcals.values())
        lines.append(f"qubit[{max(num_qubits, 1)}] q;")
        if self.measured:
            lines.append(f"bit[{self.measured}] {MEASURED};")
        lines.append("")
        if self.retuned:
            lines.append("cal {")
            for name, frequency in self.retuned.items():
                lines.append(f"    set_frequency({name}, {_format_number(frequency)});")
            lines.append("}")
        lines.append(f"delay[{_format_duration(RELAXATION_DURATION)}];")
        lines += self.statements
        # every shot ends a grid interval after its last gate, as the quantify executor's did
        lines.append(f"delay[{_format_duration(TIMEGRID)}];")
        missing = sorted(set(range(len(self.labels))) - set(self.labels))
        if missing:
            raise UnsupportedCircuitError(f"acquisitions {missing} are kept nowhere")
        return Program(
            text="\n".join(lines) + "\n",
            labels=tuple(self.labels[channel] for channel in sorted(self.labels)),
        )

    def add(self, gate: gates.Gate) -> None:
        """Adds a gate's statements, and the defcals and frames they need"""
        if isinstance(gate, gates.Rxy):
            self._add_rxy_defcal(gate.qubit)
            self.statements.append(
                f"rxy({_format_number(gate.theta)}, {_format_number(gate.phi)}) q[{gate.qubit}];"
            )
        elif isinstance(gate, gates.Rz):
            self._add_rz_defcal(gate.qubit)
            self.statements.append(f"rz({_format_number(gate.theta)}) q[{gate.qubit}];")
        elif isinstance(gate, gates.CZ):
            self._add_cz_defcal(gate.control, gate.target)
            self.statements.append(f"cz q[{gate.control}], q[{gate.target}];")
        elif isinstance(gate, gates.Measure):
            self.align({self.bit_qubits.get(gate.clbit, gate.qubit), gate.qubit})
            self.bit_qubits[gate.clbit] = gate.qubit
            self._add_measure_defcal(gate.qubit)
            self.labels[gate.channel] = f"{MEASURED}[{self.measured}]"
            self.statements.append(
                f"{MEASURED}[{self.measured}] = measure q[{gate.qubit}];"
            )
            self.measured += 1
        elif isinstance(gate, gates.Reset):
            self.statements.append(
                f"delay[{_format_duration(RESET_DURATION)}] q[{gate.qubit}];"
            )
        elif isinstance(gate, gates.Delay):
            duration = round(gate.duration / TIMEGRID) * TIMEGRID
            if duration > 0:
                for qubit in gate.qubits:
                    self.statements.append(
                        f"delay[{_format_duration(duration)}] q[{qubit}];"
                    )
        elif isinstance(gate, gates.Barrier):
            qubits = ", ".join(f"q[{qubit}]" for qubit in gate.qubits)
            self.statements.append(f"barrier {qubits};" if qubits else "barrier q;")
        elif isinstance(gate, gates.PulseBlock):
            self._add_block(gate)
        else:
            raise UnsupportedCircuitError(f"{type(gate).__name__} is not supported")

    def align(self, qubits: Set[int]) -> None:
        """Starts what follows on two or more qubits together"""
        if len(qubits) > 1:
            listed = ", ".join(f"q[{qubit}]" for qubit in sorted(qubits))
            self.statements.append(f"barrier {listed};")

    def _get_qubit(self, index: int, is_read: bool = False) -> Tuple[int, Qubit]:
        """Gets the device's qubit of a circuit qubit, its drive or readout calibrated

        Raises:
            UnsupportedCircuitError: qubit {name} is not calibrated
        """
        qubit_id = self.qubit_ids[index]
        qubit = self.device.qubits.get(qubit_id)
        if qubit is None or not (qubit.is_read if is_read else qubit.is_driven):
            raise UnsupportedCircuitError(
                f"qubit {get_element_name(qubit_id)} is not calibrated"
            )
        return qubit_id, qubit

    def _get_drive_frame(self, qubit: Qubit) -> str:
        return self.frames.add(f"{qubit.name}_01", f"{qubit.name}_mw", qubit.frequency)

    def _get_readout_frames(self, qubit: Qubit) -> Tuple[str, str]:
        readout = self.frames.add(
            f"{qubit.name}_ro", f"{qubit.name}_res", qubit.readout_frequency
        )
        acquisition = self.frames.add(
            f"{qubit.name}_acq",
            f"{qubit.name}_res",
            qubit.readout_frequency,
            clock=f"{qubit.name}.ro",
        )
        return readout, acquisition

    def _sign(self, qubit_id: int) -> int:
        return -1 if qubit_id in self.ahead else 1

    def _add_rxy_defcal(self, index: int) -> None:
        # written once, as formatting a pulse's samples takes longer than the gate
        if f"rxy {index}" in self.defcals:
            return
        qubit_id, qubit = self._get_qubit(index)
        drive = self._get_drive_frame(qubit)
        # the samples the published x plays, so that a job's copy of it plays the same
        samples = format_samples(get_drag_samples(qubit))
        self.defcals.setdefault(
            f"rxy {index}",
            f"defcal rxy(float theta, float phi) ${index} {{\n"
            f"    waveform pi_pulse = {samples};\n"
            f"    play({drive}, phase_shift(scale(pi_pulse, theta / pi), phi));\n"
            f"}}\n",
        )

    def _add_rz_defcal(self, index: int) -> None:
        qubit_id, qubit = self._get_qubit(index)
        drive = self._get_drive_frame(qubit)
        self.defcals.setdefault(
            f"rz {index}",
            f"defcal rz(float theta) ${index} {{\n"
            f"    shift_phase({drive}, {self._sign(qubit_id)} * theta);\n"
            f"    delay[{_format_duration(TIMEGRID)}] {drive};\n"
            f"}}\n",
        )

    def _add_measure_defcal(self, index: int) -> None:
        _, qubit = self._get_qubit(index, is_read=True)
        readout, acquisition = self._get_readout_frames(qubit)
        delay = (
            f"    delay[{_format_duration(qubit.acq_delay)}] {acquisition};\n"
            if qubit.acq_delay > 0
            else ""
        )
        self.defcals.setdefault(
            f"measure {index}",
            f"defcal measure ${index} -> bit {{\n"
            f"    play({readout}, constant({_format_number(qubit.readout_amplitude)}, "
            f"{_format_duration(qubit.readout_duration)}));\n"
            f"{delay}"
            f"    return capture_v1({acquisition}, "
            f"{_format_duration(qubit.integration_time)});\n"
            f"}}\n",
        )

    def _add_cz_defcal(self, control: int, target: int) -> None:
        if f"cz {control} {target}" in self.defcals:
            return
        control_id, control_qubit = self._get_qubit(control)
        target_id, target_qubit = self._get_qubit(target)
        coupler = self.device.get_coupler(control_id, target_id)
        if coupler is None:
            raise UnsupportedCircuitError(
                f"qubits {control_qubit.name} and {target_qubit.name} have no coupler"
            )
        drives = {
            control_id: self._get_drive_frame(control_qubit),
            target_id: self._get_drive_frame(target_qubit),
        }
        flux = self.frames.add(
            f"{coupler.name}_cz", f"{coupler.name}_fl", coupler.frequency
        )
        body = []
        if coupler.duration > 0:
            if coupler.wait > 0:
                body.append(f"delay[{_format_duration(coupler.wait)}] {flux};")
            square = format_samples(get_soft_square_samples(coupler))
            body.append(f"waveform square = {square};")
            body.append(f"play({flux}, square);")
            if coupler.wait > 0:
                body.append(f"delay[{_format_duration(coupler.wait)}] {flux};")
        body.append(f"barrier {flux}, {drives[control_id]}, {drives[target_id]};")
        for qubit_id, phase in (
            (coupler.parent, coupler.parent_phase),
            (coupler.child, coupler.child_phase),
        ):
            body.append(f"shift_phase({drives[qubit_id]}, {_format_number(phase)});")
        for drive in drives.values():
            body.append(f"delay[{_format_duration(TIMEGRID)}] {drive};")
        lines = "".join(f"    {line}\n" for line in body)
        self.defcals.setdefault(
            f"cz {control} {target}",
            f"defcal cz ${control}, ${target} {{\n{lines}}}\n",
        )

    def _add_block(self, block: gates.PulseBlock) -> None:
        """Adds a block of pulses as a cal, which starts when its frames are free and the
        qubits they are of, and holds them until it is done"""
        frames = []
        body = []
        self.block_frames = frames
        for op in block.operations:
            if isinstance(op, gates.FrameBarrier):
                names = [self._get_frame(frame) for frame in op.frames]
                body.append(f"barrier {', '.join(names)};" if names else None)
                continue
            name = self._get_frame(op.frame)
            if name not in frames:
                frames.append(name)
            body += self._get_block_statements(op, name)
        held = list(frames)
        qubits = sorted(
            {
                self.qubit_ids.index(qubit_id)
                for name in frames
                for qubit_id in self._get_frame_qubits(name)
                if qubit_id in self.qubit_ids
            }
        )
        held += [f"${qubit}" for qubit in qubits]
        barrier = f"barrier {', '.join(held)};"
        statements = [barrier] + [
            statement if statement is not None else barrier for statement in body
        ]
        statements.append(barrier)
        self.statements.append(
            "cal {\n" + "".join(f"    {line}\n" for line in statements) + "}"
        )

    def _get_frame(self, frame: gates.Frame) -> str:
        """Declares a frame of a block: a qubit's drive, its readout, which a capture
        acquires on, or a coupler's flux

        Raises:
            UnsupportedCircuitError: frame {name} is not one of the device's: {names}
        """
        frequency = self.frame_frequencies.get(frame.name)
        if frequency is None:
            names = ", ".join(sorted(self.frame_frequencies)) or "none"
            raise UnsupportedCircuitError(
                f"frame {frame.name} is not one of the device's: {names}"
            )
        names = [get_element_name(qubit_id) for qubit_id in frame.qubit_ids]
        if frame.kind == "drive":
            return self.frames.add(f"{names[0]}_01", f"{names[0]}_mw", frequency)
        if frame.kind == "readout":
            return self.frames.add(f"{names[0]}_ro", f"{names[0]}_res", frequency)
        coupler = "_".join(names)
        return self.frames.add(f"{coupler}_cz", f"{coupler}_fl", frequency)

    def _get_frame_qubits(self, name: str) -> List[int]:
        """Gets the qubits a frame of the program is of, by their numbers"""
        element_names = name.rsplit("_", 1)[0].split("_")
        return [int(element.lstrip("q")) for element in element_names]

    def _get_block_statements(self, op: gates.PulseOperation, frame: str) -> List[str]:
        """Gets the statements of a block's operation on a frame, which hold the frame as
        long as a sequencer takes over it"""
        grid = f"delay[{_format_duration(TIMEGRID)}] {frame};"
        is_ahead_drive = (
            op.frame.kind == "drive" and op.frame.qubit_ids[0] in self.ahead
        )
        sign = -1 if is_ahead_drive else 1
        if isinstance(op, gates.Play):
            if not math.isclose(self.dt, SAMPLE_TIME):
                raise UnsupportedCircuitError(
                    f"a block's samples are {self.dt} s apart, but rfqontrol plays one "
                    f"a nanosecond"
                )
            first = complex(op.samples[0]) if len(op.samples) else 0j
            if len(op.samples) and all(sample == first for sample in op.samples):
                level = (
                    _format_complex(first) if first.imag else _format_number(first.real)
                )
                duration = _format_duration(len(op.samples) * SAMPLE_TIME)
                play = f"play({frame}, constant({level}, {duration}));"
                return [play, *_get_padding(frame, len(op.samples) * SAMPLE_TIME)]
            self.waveforms += 1
            name = f"w{self.waveforms}"
            samples = ", ".join(_format_complex(sample) for sample in op.samples)
            return [
                f"waveform {name} = {{{samples}}};",
                f"play({frame}, {name});",
                *_get_padding(frame, len(op.samples) * SAMPLE_TIME),
            ]
        if isinstance(op, gates.ShiftPhase):
            return [f"shift_phase({frame}, {_format_number(sign * op.phase)});", grid]
        if isinstance(op, gates.SetPhase):
            return [f"set_phase({frame}, {_format_number(sign * op.phase)});", grid]
        if isinstance(op, (gates.ShiftFrequency, gates.SetFrequency)):
            port, frequency, _ = self.frames.declared[frame]
            self.retuned.setdefault(frame, frequency)
            verb = (
                "shift_frequency"
                if isinstance(op, gates.ShiftFrequency)
                else "set_frequency"
            )
            return [f"{verb}({frame}, {_format_number(op.frequency)});", grid]
        if isinstance(op, gates.FrameDelay):
            return [f"delay[{_format_duration(_to_grid_after(op.duration))}] {frame};"]
        if isinstance(op, gates.Capture):
            qubit = get_element_name(op.frame.qubit_ids[0])
            port, frequency, _ = self.frames.declared[frame]
            acquisition = self.frames.add(
                f"{qubit}_acq", port, frequency, clock=f"{qubit}.ro"
            )
            if acquisition not in self.block_frames:
                self.block_frames.append(acquisition)
            self.labels[op.channel] = f"{CAPTURED}[{self.captured}]"
            statement = (
                f"{CAPTURED}[{self.captured}] = capture_v1({acquisition}, "
                f"{_format_duration(_to_grid_after(op.duration))});"
            )
            self.captured += 1
            # the capture holds the readout's frame as it does the acquisition's
            barrier = f"barrier {frame}, {acquisition};"
            return [barrier, statement, barrier]
        raise UnsupportedCircuitError(f"{type(op).__name__} is not supported")


def _to_grid_after(seconds: float) -> float:
    """The first time on the sequencers' grid at or after the given one, in seconds"""
    return math.ceil(round(seconds / TIMEGRID, 6)) * TIMEGRID


def _get_padding(frame: str, seconds: float) -> List[str]:
    """The delay, if any, that brings a frame from the end of an operation of the given
    duration to the grid, where what follows on it starts"""
    padding = _to_grid_after(seconds) - seconds
    if padding < SAMPLE_TIME / 2:
        return []
    return [f"delay[{_format_duration(padding)}] {frame};"]


def _format_number(value: float) -> str:
    """A number as the program writes it"""
    return repr(float(value))


def _format_complex(value: complex) -> str:
    """A complex sample as the program writes it"""
    value = complex(value)
    if value.imag == 0:
        return _format_number(value.real)
    sign = "-" if math.copysign(1.0, value.imag) < 0 else "+"
    return f"{_format_number(value.real)} {sign} {_format_number(abs(value.imag))}im"


def _format_duration(seconds: float) -> str:
    """A duration as the program writes it, in nanoseconds"""
    return f"{seconds * 1e9:.6f}".rstrip("0").rstrip(".") + "ns"
