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
"""Writes the corpus that shows a device configuration to play what a program writer plays.

The writer is tergite-backend's, which parses a circuit and writes an OpenQASM 3 program of
`defcal`s for it. For each circuit this keeps the circuit, that program, and the device
configuration built of the same calibration. Run it with the backend's environment:

    cd <tergite-backend> && uv run python <rfqontrol>/tests/reference/backend_corpus.py

`bindings/python/tests/test_backend_corpus.py` compares the two compiled.
"""

import gzip
import json
import math
import random
import re
import sys
from pathlib import Path

BACKEND = Path.cwd()
sys.path.insert(0, str(BACKEND))

from libs.device_parameters import BackendConfig  # noqa: E402
from libs.quantum_executor.base.circuits import QasmCircuit  # noqa: E402
from libs.quantum_executor.base.pulse_limits import (  # noqa: E402
    get_calibrated_frame_frequencies,
)
from libs.quantum_executor.base import gates  # noqa: E402
from libs.quantum_executor.base.qasm import to_native_circuit  # noqa: E402
from libs.quantum_executor.rfqontrol import device as devices  # noqa: E402
from libs.quantum_executor.rfqontrol.defcals import get_pulse_calibration  # noqa: E402
from libs.quantum_executor.rfqontrol.executor import _get_hardware_config  # noqa: E402
from libs.quantum_executor.rfqontrol.program import get_program  # noqa: E402
from libs.quantum_executor.rfqontrol.waveforms import (  # noqa: E402
    get_drag_samples,
    get_soft_square_samples,
)

OUTPUT = Path(__file__).with_name("backend_corpus") / "corpus.json.gz"
FIXTURES = BACKEND / "tests" / "fixtures"
DT = 1e-9
MAX_CLBITS = 8
SEED = 20261223
GATE_CIRCUITS = 260
PULSE_CIRCUITS = 140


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
        if coupler.duration > 0:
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
    for name, frequency in get_calibrated_frame_frequencies(backend_config).items():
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
            "delay_grid": devices.TIMEGRID,
            "gates": "cz_and_rotations",
            "measurements": "runs",
            "acquisitions": "numbered",
            "waveforms": "openpulse",
            "frames": frames,
            "frame_update_duration": devices.TIMEGRID,
            "capture_grid": devices.TIMEGRID,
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


def main():
    seed_file = FIXTURES / "sim_2q.seed.toml"
    backend_config = BackendConfig.from_toml(FIXTURES / "backend_config.simq2.toml", seed_file)
    qubit_ids = backend_config.device_config.qubit_numbers
    hardware_config = _get_hardware_config(FIXTURES / "dummy-quantify-config.json")
    OUTPUT.with_name("hardware.json").write_text(json.dumps(hardware_config, indent=1) + "\n")
    device = devices.get_device(backend_config)
    frequencies = get_calibrated_frame_frequencies(backend_config)

    # the two ways round that the qubits' carriers may move, and one of each
    variants = [set(), {12, 13}, {13}]
    builds = []
    for ahead in variants:
        config = backend_config.model_copy(deep=True)
        config.device_config.phase_directions = {
            f"q{q}": "ahead" if q in ahead else "behind" for q in qubit_ids
        }
        config.pulse_limits = None
        _, defcals = get_pulse_calibration(config, hardware_config)
        published = {}
        for defcal in defcals:
            if defcal.gate != "rz":
                published[f"{defcal.gate} {defcal.qubits}"] = defcal.program
        builds.append((ahead, config, published))

    cases, rejected = [], {}
    for index in range(GATE_CIRCUITS + PULSE_CIRCUITS):
        variant = index % len(builds)
        ahead, config, published = builds[variant]
        circuits = Circuits(SEED + index, published)
        is_pulse = index >= GATE_CIRCUITS
        body = circuits.pulse_circuit() if is_pulse else circuits.gate_circuit()
        qasm = f'OPENQASM 3.0;\ninclude "stdgates.inc";\n{body}\n'
        num_clbits = sum(map(int, re.findall(r"^bit\[(\d+)\]", body, re.MULTILINE)))
        try:
            circuit = QasmCircuit(name=f"c{index}", qasm=qasm, num_clbits=num_clbits)
            native = to_native_circuit(circuit, dt=DT, max_qubits=len(qubit_ids), max_clbits=MAX_CLBITS)
            program = get_program(native, device, qubit_ids, ahead, frequencies, DT)
        except Exception as error:  # what the backend refuses is not of the corpus
            reason = f"{type(error).__name__}: {str(error)[:80]}"
            rejected[reason] = rejected.get(reason, 0) + 1
            continue
        cases.append(
            {
                "name": f"{'pulse' if is_pulse else 'gate'}-{index}",
                "device": variant,
                "circuit": qasm,
                "program": program.text,
                "labels": list(program.labels),
            }
        )

    corpus = {
        "devices": [get_device_config(config, ahead) for ahead, config, _ in builds],
        "cases": cases,
    }
    data = json.dumps(corpus, separators=(",", ":")).encode()
    OUTPUT.write_bytes(gzip.compress(data, mtime=0))
    print(f"{len(cases)} cases, {OUTPUT.stat().st_size} bytes")
    for reason, count in sorted(rejected.items()):
        print(f"refused {count}: {reason}")


if __name__ == "__main__":
    main()
