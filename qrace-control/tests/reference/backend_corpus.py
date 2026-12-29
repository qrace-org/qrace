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
"""Writes the corpus that shows a device configuration to play what a program writer plays.

The writer is tergite-backend's, on its branch that runs on qrace-control alone, which parses a circuit and writes an OpenQASM 3 program of
`defcal`s for it. For each circuit this keeps the circuit, that program, and the device
configuration built of the same calibration. Run it with the backend's environment:

    cd <tergite-backend> && uv run python <qrace-control>/tests/reference/backend_corpus.py

`bindings/python/tests/test_backend_corpus.py` compares the two compiled.
"""

import json
import lzma
import math
import random
import re
import sys
import tempfile
from pathlib import Path

import toml

BACKEND = Path.cwd()
sys.path.insert(0, str(BACKEND))

from libs.device_parameters import BackendConfig  # noqa: E402
from libs.quantum_executor.base.circuits import QasmCircuit  # noqa: E402
from libs.quantum_executor.base import gates  # noqa: E402
from libs.quantum_executor.base.qasm import to_native_circuit  # noqa: E402
from libs.quantum_executor.qrace-control import device as devices  # noqa: E402
from libs.quantum_executor.control.defcals import get_pulse_calibration  # noqa: E402
from libs.quantum_executor.control.executor import _get_hardware_config  # noqa: E402
from libs.quantum_executor.control.program import get_program  # noqa: E402
from libs.quantum_executor.control.waveforms import (  # noqa: E402
    get_drag_samples,
    get_soft_square_samples,
)

OUTPUT = Path(__file__).with_name("backend_corpus") / "corpus.json.xz"
FIXTURES = BACKEND / "tests" / "fixtures"
DT = 1e-9
MAX_CLBITS = 8
# of the circuits of the larger devices, whose measurements take more bits
MAX_LARGE_CLBITS = 12
SEED = 20261223
GATE_CIRCUITS = 260
PULSE_CIRCUITS = 140
# the qubits of the fixtures' hardware config, a ladder of two rows of five, and its flux lines
GRID_QUBITS = list(range(6, 16))
GRID_COUPLERS = [
    *[(q, q + 1) for q in (6, 7, 8, 9, 11, 12, 13, 14)],
    *[(q, q + 5) for q in (6, 7, 8, 9, 10)],
]


def get_device_config(backend_config, ahead):
    """The device configuration of a backend config's calibration"""
    device = devices.get_device(backend_config)
    qubit_ids = backend_config.device_config.qubit_numbers
    elements = {}
    for qubit_id in qubit_ids:
        qubit = device.qubits[qubit_id]
        element = {
            "element_type": "BasicTransmonElement",
            "name": qubit.name,
            "reset": {"duration": devices.RESET_DURATION},
            "rz": {
                "phase_direction": "ahead" if qubit_id in ahead else "behind",
                "duration": devices.TIMEGRID,
            },
            "clock_freqs": {},
        }
        if qubit.is_driven:
            element["rxy"] = {
                "samples": [_complex(s) for s in get_drag_samples(qubit)]
            }
            element["clock_freqs"]["f01"] = qubit.frequency
        if qubit.is_read:
            element["measure"] = {
                "pulse_amp": qubit.readout_amplitude,
                "pulse_duration": qubit.readout_duration,
                "acq_delay": qubit.acq_delay,
                "integration_time": qubit.integration_time,
                "reset_clock_phase": False,
            }
            element["clock_freqs"]["readout"] = qubit.readout_frequency
        elements[qubit.name] = element

    edges = {}
    for coupler in device.couplers.values():
        parent = devices.get_element_name(coupler.parent)
        child = devices.get_element_name(coupler.child)
        flux = {
            "wait_time": coupler.wait,
            "port": f"{coupler.name}:fl",
            "clock": f"{coupler.name}.cz",
        }
        # an uncalibrated coupler, at 0 Hz, plays no flux pulse
        if coupler.duration > 0 and coupler.frequency:
            flux["samples"] = [_complex(s) for s in get_soft_square_samples(coupler)]
        edges[coupler.name] = {
            "edge_type": "CompositeSquareEdge",
            "parent_element_name": parent,
            "child_element_name": child,
            "cz": {
                "parent_phase_correction": math.degrees(coupler.parent_phase),
                "child_phase_correction": math.degrees(coupler.child_phase),
                "flux_pulse": flux,
            },
        }

    frames = {}
    for name, frequency in devices.get_frame_frequencies(backend_config).items():
        frame = gates.Frame.from_name(name)
        if not set(frame.qubit_ids) <= set(qubit_ids):
            continue
        names = [devices.get_element_name(q) for q in frame.qubit_ids]
        if frame.kind == "drive":
            port, clock = f"{names[0]}:mw", f"{names[0]}.01"
        elif frame.kind == "readout":
            port, clock = f"{names[0]}:res", f"{names[0]}.ro"
        else:
            joined = "_".join(names)
            port, clock = f"{joined}:fl", f"{joined}.cz"
        frames[name] = {
            "port": port,
            "clock": clock,
            "frequency": frequency,
            "elements": names,
            "negates_phase": frame.kind == "drive" and frame.qubit_ids[0] in ahead,
        }

    return {
        "name": backend_config.general_config.name,
        "scheduling_strategy": "alap",
        "elements": elements,
        "edges": edges,
        "program_rules": {
            "qubits": [devices.get_element_name(q) for q in qubit_ids],
            "shot_start_delay": devices.RELAXATION_DURATION,
            # every shot ends a grid interval after its last gate
            "shot_end_delay": devices.TIMEGRID,
            "delay_grid": devices.TIMEGRID,
            "gates": "cz_and_rotations",
            "measurements": "runs",
            "acquisitions": "numbered",
            "waveforms": "openpulse",
            "frames": frames,
            "frame_update_duration": devices.TIMEGRID,
            "capture_grid": devices.TIMEGRID,
            "frame_grid": devices.TIMEGRID,
            "capture_holds_frame": True,
            # a circuit may index a qubit or bit of no register, as q[0]
            "scalar_index": True,
        },
    }


def _complex(value):
    value = complex(value)
    return value.real if value.imag == 0 else [value.real, value.imag]


class Circuits:
    """Random circuits of what the backend accepts, on two qubits"""

    ONE_QUBIT = ["x", "y", "z", "h", "s", "sdg", "t", "tdg", "sx", "id"]
    ROTATIONS = ["rx", "ry", "rz", "p", "u1", "phase"]
    TWO_QUBIT = ["cz", "cx", "CX", "swap", "cy", "ch"]
    TWO_QUBIT_ROTATIONS = ["cp", "cphase", "crx", "cry", "crz"]
    ANGLES = ["pi", "pi/2", "-pi/2", "pi/4", "-3*pi/2", "2*pi", "0", "0.3", "-1.7", "4.0"]

    def __init__(self, seed, published):
        self.random = random.Random(seed)
        # the published defcals of x, sx, rz and cz, by gate
        self.published = published
        self.waveforms = 0

    def angle(self):
        return self.random.choice(self.ANGLES)

    def gate_statement(self, a, b):
        kind = self.random.choices(
            ["one", "rotation", "u", "two", "two_rotation", "cu"],
            [30, 20, 8, 20, 10, 2],
        )[0]
        if kind == "one":
            return f"{self.random.choice(self.ONE_QUBIT)} {a};"
        if kind == "rotation":
            return f"{self.random.choice(self.ROTATIONS)}({self.angle()}) {a};"
        if kind == "u":
            name, count = self.random.choice([("U", 3), ("u3", 3), ("u2", 2)])
            angles = ", ".join(self.angle() for _ in range(count))
            return f"{name}({angles}) {a};"
        if kind == "two":
            return f"{self.random.choice(self.TWO_QUBIT)} {a}, {b};"
        if kind == "two_rotation":
            return f"{self.random.choice(self.TWO_QUBIT_ROTATIONS)}({self.angle()}) {a}, {b};"
        angles = ", ".join(self.angle() for _ in range(4))
        return f"cu({angles}) {a}, {b};"

    def gate_circuit(self):
        is_physical = self.random.random() < 0.5
        lines = []
        qubits = ["$0", "$1"] if is_physical else ["q[0]", "q[1]"]
        if not is_physical:
            lines.append("qubit[2] q;")
        num_clbits = self.random.choice([1, 2, 4])
        lines.append(f"bit[{num_clbits}] c;")
        for _ in range(self.random.randint(1, 14)):
            a, b = self.random.sample(qubits, 2)
            kind = self.random.choices(
                ["gate", "measure", "barrier", "delay", "reset", "register"],
                [60, 18, 6, 9, 4, 3],
            )[0]
            if kind == "gate":
                lines.append(self.gate_statement(a, b))
            elif kind == "measure":
                for qubit in [a, b][: self.random.choice([1, 2])]:
                    bit = self.random.randrange(num_clbits)
                    lines.append(f"c[{bit}] = measure {qubit};")
            elif kind == "barrier":
                lines.append(
                    self.random.choice(["barrier;", f"barrier {a};", f"barrier {a}, {b};"])
                )
            elif kind == "delay":
                duration = self.random.choice(["0ns", "1ns", "6ns", "17ns", "40ns", "1us", "13dt"])
                operands = self.random.choice(["", f" {a}", f" {a}, {b}"])
                lines.append(f"delay[{duration}]{operands};")
            elif kind == "reset":
                lines.append(f"reset {a};")
            elif not is_physical:
                lines.append(
                    self.random.choice(
                        ["x q;", "h q;", "reset q;", "rz(pi/3) q;"]
                        + (["c = measure q;"] if num_clbits == 2 else [])
                    )
                )
        return "\n".join(lines)

    def waveform(self):
        length = self.random.choice([4, 12, 24, 40])
        amplitude = self.random.choice(["0.2", "0.45", "-0.1", "0.3im", "0.1 + 0.2im"])
        sigma = max(length // 4, 1)
        return self.random.choice(
            [
                f"constant({amplitude}, {length}ns)",
                f"gaussian({amplitude}, {length}ns, {sigma}ns)",
                f"sech({amplitude}, {length}ns, {sigma}ns)",
                f"gaussian_square({amplitude}, {length}ns, {length // 2}ns, 2ns)",
                f"drag(0.2, {length}ns, {sigma}ns, 2e-9)",
                f"sine(0.3, {length}ns, 50e6, pi/2)",
                "samples",
                "flat",
                f"constant({amplitude}, {length}dt)",
            ]
        )

    def frame_statement(self, clbits):
        frame = self.random.choice(
            ["q12_drive", "q13_drive", "q12_readout", "q13_readout", "q12_q13_coupler"]
        )
        kind = self.random.choices(
            ["play", "shift_phase", "set_phase", "frequency", "delay", "barrier", "capture"],
            [35, 14, 6, 9, 12, 10, 12],
        )[0]
        if kind == "play":
            waveform = self.waveform()
            arrays = {"samples": "{0.1, 0.2im, -0.3}", "flat": "{0.25, 0.25, 0.25, 0.25}"}
            if waveform in arrays:
                self.waveforms += 1
                name = f"w{self.waveforms}"
                return [
                    f"waveform {name} = {arrays[waveform]};",
                    f"play({frame}, {name});",
                ]
            return [f"play({frame}, {waveform});"]
        if kind in ("shift_phase", "set_phase"):
            return [f"{kind}({frame}, {self.angle()});"]
        if kind == "frequency":
            if self.random.random() < 0.5:
                return [f"shift_frequency({frame}, {self.random.choice([-2e6, 1e6])});"]
            base = {"d": 4.51e9, "r": 7.26e9, "c": 3.91e9}
            letter = "d" if "drive" in frame else "r" if "readout" in frame else "c"
            return [f"set_frequency({frame}, {base[letter]});"]
        if kind == "delay":
            other = self.random.choice(["q12_drive", "q13_readout"])
            frames = frame if other == frame else self.random.choice([frame, f"{frame}, {other}"])
            return [f"delay[{self.random.choice(['1ns', '10ns', '100ns', '7dt'])}] {frames};"]
        if kind == "barrier":
            other = self.random.choice(["q12_drive", "q13_drive", "q12_q13_coupler"])
            if other == frame:
                return ["barrier;"]
            return [self.random.choice(["barrier;", f"barrier {frame}, {other};"])]
        readout = self.random.choice(["q12_readout", "q13_readout"])
        duration = self.random.choice(["100ns", "401ns", "2us"])
        return [f"c[{self.random.randrange(clbits)}] = capture_v1({readout}, {duration});"]

    def pulse_circuit(self):
        lines = ['defcalgrammar "openpulse";', "bit[3] c;"]
        calls = []
        if self.random.random() < 0.6:
            for gate in self.random.sample(sorted(self.published), k=self.random.randint(1, 3)):
                lines.append(self.published[gate])
        if self.random.random() < 0.3:
            qubit = self.random.randrange(2)
            frame = ["q12_drive", "q13_drive"][qubit]
            lines.append(
                f"defcal my_gate(angle theta) ${qubit} {{\n"
                f"    shift_phase({frame}, theta);\n"
                f"    play({frame}, constant(0.1, 16ns));\n}}"
            )
            calls.append(f"my_gate({self.angle()}) ${qubit};")
        for _ in range(self.random.randint(1, 6)):
            kind = self.random.choices(["cal", "gate", "measure", "delay"], [50, 35, 10, 5])[0]
            if kind == "cal":
                body = [s for _ in range(self.random.randint(1, 6)) for s in self.frame_statement(3)]
                lines.append("cal {\n" + "\n".join(f"    {s}" for s in body) + "\n}")
            elif kind == "gate":
                a, b = self.random.sample(["$0", "$1"], 2)
                choices = [f"x {a};", f"sx {a};", f"rz({self.angle()}) {a};", f"cz {a}, {b};", f"h {a};", f"cx {a}, {b};"]
                lines.append(self.random.choice(choices + calls * 3))
            elif kind == "measure":
                lines.append(f"c[{self.random.randrange(3)}] = measure ${self.random.randrange(2)};")
            else:
                lines.append(f"delay[{self.random.choice(['4ns', '30ns'])}] ${self.random.randrange(2)};")
        return "\n".join(lines)


class LargeCircuits(Circuits):
    """Random circuits on several qubits and couplers of a larger device"""

    def __init__(self, seed, published, qubit_ids, pairs):
        super().__init__(seed, published)
        self.qubit_ids = qubit_ids
        # the coupled pairs, as the indices a circuit writes
        self.pairs = pairs

    def layer(self, names):
        """Gates on qubits and couplers that are apart, which play at the same time"""
        free = set(range(len(names)))
        lines = []
        for a, b in self.random.sample(self.pairs, len(self.pairs)):
            if {a, b} <= free and self.random.random() < 0.5:
                free -= {a, b}
                if self.random.random() < 0.5:
                    a, b = b, a
                gate = self.random.choices(["cz", "cx", "swap", "crz(0.3)"], [5, 2, 1, 1])[0]
                lines.append(f"{gate} {names[a]}, {names[b]};")
        for qubit in sorted(free):
            if self.random.random() < 0.6:
                lines.append(self.gate_statement_on(names[qubit]))
        self.random.shuffle(lines)
        return lines

    def gate_statement_on(self, qubit):
        name = self.random.choice(self.ONE_QUBIT + self.ROTATIONS)
        if name in self.ROTATIONS:
            return f"{name}({self.angle()}) {qubit};"
        return f"{name} {qubit};"

    def measurements(self, names, num_clbits):
        """A run of measurements of several qubits, some into a bit of an earlier one"""
        count = self.random.randint(2, len(names))
        bits = [self.random.randrange(num_clbits) for _ in range(count)]
        if self.random.random() < 0.6 and count <= num_clbits:
            bits = self.random.sample(range(num_clbits), count)
        qubits = self.random.sample(names, count)
        return [f"c[{bit}] = measure {qubit};" for bit, qubit in zip(bits, qubits)]

    def gate_circuit(self):
        size = len(self.qubit_ids)
        is_physical = self.random.random() < 0.5
        lines = []
        names = [f"${i}" if is_physical else f"q[{i}]" for i in range(size)]
        if not is_physical:
            lines.append(f"qubit[{size}] q;")
        num_clbits = self.random.choice([4, 8, MAX_LARGE_CLBITS])
        lines.append(f"bit[{num_clbits}] c;")
        for _ in range(self.random.randint(1, 6)):
            kind = self.random.choices(
                ["layer", "pair", "measure", "barrier", "delay", "reset", "register"],
                [40, 24, 16, 8, 8, 3, 2],
            )[0]
            if kind == "layer":
                lines.extend(self.layer(names))
            elif kind == "pair":
                a, b = self.random.choice(self.pairs)
                if self.random.random() < 0.5:
                    a, b = b, a
                lines.append(self.gate_statement(names[a], names[b]))
            elif kind == "measure":
                lines.extend(self.measurements(names, num_clbits))
            else:
                some = ", ".join(self.random.sample(names, self.random.randint(1, min(size, 4))))
                if kind == "barrier":
                    lines.append(self.random.choice(["barrier;", f"barrier {some};"]))
                elif kind == "delay":
                    duration = self.random.choice(["1ns", "6ns", "40ns", "1us", "13dt"])
                    operands = self.random.choice(["", f" {some}"])
                    lines.append(f"delay[{duration}]{operands};")
                elif kind == "reset":
                    lines.append(f"reset {self.random.choice(names)};")
                elif not is_physical:
                    lines.append(self.random.choice(["x q;", "h q;", "rz(pi/3) q;"]))
        return "\n".join(lines)

    def frame_statement_on(self, frames, clbits):
        frame = self.random.choice(frames)
        kind = self.random.choices(
            ["play", "shift_phase", "set_phase", "frequency", "delay", "barrier", "capture"],
            [35, 14, 6, 7, 12, 12, 14],
        )[0]
        if kind == "play":
            waveform = self.waveform()
            arrays = {"samples": "{0.1, 0.2im, -0.3}", "flat": "{0.25, 0.25, 0.25, 0.25}"}
            if waveform in arrays:
                self.waveforms += 1
                name = f"w{self.waveforms}"
                return [f"waveform {name} = {arrays[waveform]};", f"play({frame}, {name});"]
            return [f"play({frame}, {waveform});"]
        if kind in ("shift_phase", "set_phase"):
            return [f"{kind}({frame}, {self.angle()});"]
        if kind == "frequency":
            return [f"shift_frequency({frame}, {self.random.choice([-2e6, 1e6])});"]
        some = self.random.sample(frames, self.random.randint(1, min(len(frames), 4)))
        if kind == "delay":
            duration = self.random.choice(["1ns", "10ns", "100ns", "7dt"])
            return [f"delay[{duration}] {', '.join(some)};"]
        if kind == "barrier":
            return [f"barrier {', '.join(some)};"]
        readouts = [f for f in frames if f.endswith("_readout")]
        duration = self.random.choice(["100ns", "401ns", "2us"])
        bit = self.random.randrange(clbits)
        return [f"c[{bit}] = capture_v1({self.random.choice(readouts)}, {duration});"]

    def pulse_circuit(self):
        size = len(self.qubit_ids)
        names = [f"q{q:02d}" for q in self.qubit_ids]
        # the frames of a few coupled qubits and their couplers
        chosen = {i for pair in self.random.sample(self.pairs, 2) for i in pair}
        frames = [f"{names[i]}_{kind}" for i in chosen for kind in ("drive", "readout")]
        frames += [
            f"{names[a]}_{names[b]}_coupler"
            for a, b in self.pairs
            if a in chosen and b in chosen
        ]
        frames.sort()
        lines = ['defcalgrammar "openpulse";', f"bit[{MAX_LARGE_CLBITS}] c;"]
        calls = []
        if self.random.random() < 0.6:
            for gate in self.random.sample(sorted(self.published), k=self.random.randint(1, 4)):
                lines.append(self.published[gate])
        if self.random.random() < 0.3:
            qubit = self.random.choice(sorted(chosen))
            frame = f"{names[qubit]}_drive"
            lines.append(
                f"defcal my_gate(angle theta) ${qubit} {{\n"
                f"    shift_phase({frame}, theta);\n"
                f"    play({frame}, constant(0.1, 16ns));\n}}"
            )
            calls.append(f"my_gate({self.angle()}) ${qubit};")
        physical = [f"${i}" for i in range(size)]
        for _ in range(self.random.randint(1, 6)):
            kind = self.random.choices(
                ["cal", "layer", "measure", "delay", "call"], [50, 30, 12, 8, 5]
            )[0]
            if kind == "cal":
                body = [
                    s
                    for _ in range(self.random.randint(1, 8))
                    for s in self.frame_statement_on(frames, MAX_LARGE_CLBITS)
                ]
                lines.append("cal {\n" + "\n".join(f"    {s}" for s in body) + "\n}")
            elif kind == "layer":
                lines.extend(self.layer(physical))
            elif kind == "measure":
                lines.extend(self.measurements(physical, MAX_LARGE_CLBITS))
            elif kind == "delay":
                some = self.random.sample(physical, self.random.randint(1, 3))
                duration = self.random.choice(["4ns", "30ns"])
                lines.append(f"delay[{duration}] {', '.join(some)};")
            elif calls:
                lines.append(self.random.choice(calls))
        return "\n".join(lines)


def get_fixture_config(folder):
    """The backend config of the fixtures' three qubits and two couplers"""
    return BackendConfig.from_toml(
        FIXTURES / "backend_config.toml", FIXTURES / "system.seed.toml"
    )


def get_grid_config(folder, hardware_config):
    """A backend config of every qubit and flux line of the fixtures' hardware config, each
    with values of its own, and frequencies within reach of its line's LO"""
    values = random.Random(SEED)
    config = toml.load(FIXTURES / "backend_config.toml")
    seed = toml.load(FIXTURES / "system.seed.toml")["calibration_config"]
    lines = hardware_config["hardware_options"]["modulation_frequencies"]
    names = [f"q{q:02d}" for q in GRID_QUBITS]
    config["general_config"].update(num_qubits=len(names), num_couplers=len(GRID_COUPLERS))
    config["device_config"].update(
        qubit_ids=names,
        coordinates=[[i // 5, i % 5] for i in range(len(names))],
        meas_map=[list(range(len(names)))],
        coupling_dict={
            f"u{n}": [f"q{a:02d}", f"q{b:02d}"] for n, (a, b) in enumerate(GRID_COUPLERS)
        },
    )

    def near(line, low, high):
        offset = values.choice([-1, 1]) * values.uniform(low, high)
        return lines[line]["lo_freq"] + offset

    seed["qubit"] = [
        {
            "id": name,
            "frequency": near(f"{name}:mw-{name}.01", 5e7, 3e8),
            "pi_pulse_amplitude": values.uniform(0.05, 0.4),
            "pi_pulse_duration": values.choice([20e-9, 32e-9, 56e-9, 63e-9]),
            "pi_pulse_motzoi": values.choice([0.0, -0.2, 0.35]),
        }
        for name in names
    ]
    seed["readout_resonator"] = [
        {
            "id": name,
            "acq_delay": values.choice([0.0, 5e-8, 2.2e-7]),
            "acq_integration_time": values.choice([1e-6, 2.5e-6]),
            "frequency": near(f"{name}:res-{name}.ro", 5e7, 4e8),
            "pulse_amplitude": values.uniform(0.02, 0.15),
            "pulse_duration": values.choice([9e-7, 2.5e-6]),
        }
        for name in names
    ]
    couplers = []
    for n, (a, b) in enumerate(GRID_COUPLERS):
        name = f"q{a:02d}_q{b:02d}"
        couplers.append(
            {
                "id": f"u{n}",
                # either of the two may be the control of the calibration
                "control_qubit": f"q{values.choice([a, b]):02d}",
                "frequency": near(f"{name}:fl-{name}.cz", 3e7, 3e8),
                "cz_pulse_amplitude": values.uniform(0.05, 0.4),
                "cz_pulse_duration_before": values.choice([0.0, 4e-9, 12e-9, 17e-9]),
                "cz_pulse_duration_rise": values.choice([4e-9, 16e-9, 25e-9]),
                # one coupler has phase corrections and no pulse
                "cz_pulse_duration_constant": 0.0 if n == 3 else values.choice([8e-8, 1.3e-7]),
                "control_rz_lambda": values.choice([0.0, 0.6, -2.9, 3.5]),
                "target_rz_lambda": values.choice([0.0, 0.3, -1.1, 6.5]),
            }
        )
    couplers[3]["cz_pulse_duration_rise"] = 0.0
    seed["coupler"] = couplers
    seed["discriminators"] = {}

    paths = folder / "backend_config.toml", folder / "seed.toml"
    paths[0].write_text(toml.dumps(config))
    paths[1].write_text(toml.dumps({"calibration_config": seed}))
    return BackendConfig.from_toml(*paths)


def get_build(backend_config, hardware_config, ahead):
    """A device with its qubits' carriers moving as `ahead` says, and its published defcals"""
    qubit_ids = backend_config.device_config.qubit_numbers
    config = backend_config.model_copy(deep=True)
    config.device_config.phase_directions = {
        f"q{q:02d}": "ahead" if q in ahead else "behind" for q in qubit_ids
    }
    config.pulse_limits = None
    _, defcals = get_pulse_calibration(config, hardware_config)
    published = {
        f"{defcal.gate} {defcal.qubits}": defcal.program
        for defcal in defcals
        if defcal.gate != "rz"
    }
    return ahead, config, published


def get_case(name, qasm, build, device_index, max_clbits):
    """The circuit and the backend's program of it, or why the backend refuses it"""
    ahead, config, _ = build
    qubit_ids = config.device_config.qubit_numbers
    device = devices.get_device(config)
    frequencies = devices.get_frame_frequencies(config)
    num_clbits = sum(map(int, re.findall(r"^bit\[(\d+)\]", qasm, re.MULTILINE)))
    try:
        circuit = QasmCircuit(name=name, qasm=qasm, num_clbits=num_clbits)
        native = to_native_circuit(
            circuit, dt=DT, max_qubits=len(qubit_ids), max_clbits=max_clbits
        )
        program = get_program(native, device, qubit_ids, ahead, frequencies, DT)
    except Exception as error:  # what the backend refuses is not of the corpus
        return f"{type(error).__name__}: {str(error)[:80]}"
    return {
        "name": name,
        "device": device_index,
        "circuit": qasm,
        "program": program.text,
        "labels": list(program.labels),
    }


def main():
    seed_file = FIXTURES / "sim_2q.seed.toml"
    two_qubits = BackendConfig.from_toml(FIXTURES / "backend_config.simq2.toml", seed_file)
    hardware_config = _get_hardware_config(FIXTURES / "dummy-hardware-config.json")
    OUTPUT.with_name("hardware.json").write_text(json.dumps(hardware_config, indent=1) + "\n")
    with tempfile.TemporaryDirectory() as folder:
        three_qubits = get_fixture_config(Path(folder))
        grid = get_grid_config(Path(folder), hardware_config)

    # the two ways round that the qubits' carriers may move, and one of each
    builds = [
        get_build(two_qubits, hardware_config, ahead) for ahead in (set(), {12, 13}, {13})
    ]
    # as the carriers of the three qubits move by their LOs, and of the grid's as their
    # LOs and as some other choice has them
    for backend_config, chosen in ((three_qubits, None), (grid, None), (grid, {6, 9, 11, 14})):
        if chosen is None:
            chosen = set(
                devices.get_ahead_qubits(
                    devices.get_device(backend_config), backend_config, hardware_config
                )
            )
        builds.append(get_build(backend_config, hardware_config, chosen))

    cases, rejected = [], {}

    def add(case):
        if isinstance(case, str):
            rejected[case] = rejected.get(case, 0) + 1
        else:
            cases.append(case)

    header = 'OPENQASM 3.0;\ninclude "stdgates.inc";\n'
    for index in range(GATE_CIRCUITS + PULSE_CIRCUITS):
        variant = index % 3
        circuits = Circuits(SEED + index, builds[variant][2])
        is_pulse = index >= GATE_CIRCUITS
        body = circuits.pulse_circuit() if is_pulse else circuits.gate_circuit()
        name = f"{'pulse' if is_pulse else 'gate'}-{index}"
        add(get_case(name, f"{header}{body}\n", builds[variant], variant, MAX_CLBITS))

    # each larger device's gate and pulse circuits
    for variant, gate_count, pulse_count in ((3, 40, 20), (4, 70, 50), (5, 40, 30)):
        _, config, published = builds[variant]
        qubit_ids = config.device_config.qubit_numbers
        pairs = [
            (qubit_ids.index(coupler.parent), qubit_ids.index(coupler.child))
            for coupler in devices.get_device(config).couplers.values()
        ]
        for index in range(gate_count + pulse_count):
            circuits = LargeCircuits(SEED + 1000 * variant + index, published, qubit_ids, pairs)
            is_pulse = index >= gate_count
            body = circuits.pulse_circuit() if is_pulse else circuits.gate_circuit()
            name = f"{'pulse' if is_pulse else 'gate'}-{len(qubit_ids)}q-{variant}-{index}"
            case = get_case(name, f"{header}{body}\n", builds[variant], variant, MAX_LARGE_CLBITS)
            add(case)

    corpus = {
        "devices": [get_device_config(config, ahead) for ahead, config, _ in builds],
        "cases": cases,
    }
    data = json.dumps(corpus, separators=(",", ":")).encode()
    OUTPUT.write_bytes(lzma.compress(data, preset=9 | lzma.PRESET_EXTREME))
    print(f"{len(cases)} cases, {OUTPUT.stat().st_size} bytes")
    for reason, count in sorted(rejected.items()):
        print(f"refused {count}: {reason}")


if __name__ == "__main__":
    main()
