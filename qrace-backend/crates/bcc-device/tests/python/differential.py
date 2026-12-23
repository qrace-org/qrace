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
"""Runs the Python backend's reading, upload check and preprocessing of circuits, for
tests/differential.rs to compare bcc-device's with

Writes to <folder>/cases.json the devices, as files both read, and each circuit on a
device with what Python made of it. The circuits are those of the Python tests, a few
of its own, and, given its file, rfqontrol's backend corpus.

    python differential.py <folder> [corpus.json.xz]
"""

import io
import json
import lzma
import math
import os
import subprocess
import sys
import tempfile
from pathlib import Path

_HERE = Path(__file__).resolve().parent
_ROOT = _HERE.parents[3]
sys.path.insert(0, str(_ROOT))

from tests.utils.env import setup_test_env  # noqa: E402

setup_test_env()

import toml  # noqa: E402

from dev.check_gate_level import check_configs  # noqa: E402
from libs.device_parameters import BackendConfig  # noqa: E402
from libs.quantum_executor.base.circuits import CircuitJobParams  # noqa: E402
from libs.quantum_executor.base.executor import preprocess_circuits  # noqa: E402
from libs.quantum_executor.base.pulses import PulseOperation  # noqa: E402,F401
from libs.quantum_executor.rfqontrol.circuits import read_circuit  # noqa: E402
from libs.quantum_executor.rfqontrol.defcals import (  # noqa: E402
    get_pulse_calibration,
)
from libs.quantum_executor.rfqontrol.executor import (  # noqa: E402
    RfqontrolExecutor,
    _get_hardware_config,
)
from rfqontrol.qblox import HardwareConfig  # noqa: E402
from services.scheduler.service import _check_circuits  # noqa: E402
from utils.exc import (  # noqa: E402
    InvalidCircuitError,
    InvalidRequestError,
    UnauthorizedError,
    UnsupportedCircuitError,
)

_FIXTURES = _ROOT / "tests" / "fixtures"
_TESTS = [
    "tests/services/test_reading_circuits.py",
    "tests/services/test_rfqontrol_circuits.py",
    "tests/services/test_pulse_limits.py",
    "tests/services/test_schedule_snapshots.py",
    "tests/services/test_rfqontrol_executor.py",
    "tests/services/test_quantum_executor.py",
    "tests/services/test_tasks.py",
    "tests/api/test_gate_level_jobs.py",
]
_HEADER = 'OPENQASM 3.0;\ninclude "stdgates.inc";\n'
_CAL = _HEADER + 'defcalgrammar "openpulse";\nbit[1] c;\n'
# circuits of cases the tests leave out
_EXTRA = [
    _HEADER + "bit[1] c;\nx $0;\nc[0] = measure $0;",
    _HEADER + "bit[13] c;\nc[0] = measure $0;",
    _HEADER + "qubit[100000000000] q;\nx q[0];",
    _HEADER + "x $123456789012;",
    _HEADER + "bit[1] c;\nrz(1e400) $0;\nc[0] = measure $0;",
    _HEADER + "bit[1] c;\nrz(acos(2)) $0;\nc[0] = measure $0;",
    _HEADER + "bit[1] c;\nx $0;",
    _HEADER + "bit[1] c;\ndelay[1s] $0;\nc[0] = measure $0;",
    _HEADER + "bit[1] c;\n" + "x $0;\n" * 3000 + "c[0] = measure $0;",
    _HEADER + "bit[1] c;\nrz(" + "(" * 2000 + "1" + ")" * 2000 + ") $0;",
    _HEADER + "def f(qubit q) { f(q); }\nf($0);",
    "OPENQASM 3.0;\nx $0",
    "OPENQASM 2.0;\nqreg q[1];",
    "é",
    "",
    _CAL + "cal { set_frequency(q14_drive, -5.0); }",
    _CAL + "cal { set_frequency(q12_drive, 1e300); }\nc[0] = measure $0;",
    _CAL + "cal { play(q12_drive, constant(0.1, 100000dt)); }\nc[0] = measure $0;",
    _CAL + "cal { play(q12_drive, gaussian(0.1 + 0.2im, 41dt, 7dt)); }\n"
    "c[0] = measure $0;",
    _CAL + "cal { c[0] = capture_v1(q14_readout, 1us); }",
    _CAL + "cal { c[0] = capture_v1(q07_readout, 1us); }",
    _CAL + "cal { delay[1us] q99_drive; }\nc[0] = measure $0;",
    _CAL + "cal { delay[1us] q1_drive; }\nc[0] = measure $0;",
    _CAL + "cal { barrier q012_drive; }\nc[0] = measure $0;",
]


def main(folder: Path, corpus: str = "") -> None:
    folder.mkdir(parents=True, exist_ok=True)
    circuits = _get_test_circuits(folder)
    devices = _write_fixture_devices(folder)
    cases = [
        (device, circuit, shots)
        for device in devices
        for circuit in circuits
        for shots in (1000,)
    ]
    cases += [
        ("gate_level", circuit, shots)
        for circuit in circuits
        for shots in (1, 10**9, 2**32)
        if "defcalgrammar" in circuit["qasm"] and shots != 2**32
    ]
    cases += [("gate_level", circuits[0], 2**32)]
    if corpus:
        corpus_devices, corpus_cases = _write_corpus(folder, Path(corpus))
        devices.update(corpus_devices)
        cases += corpus_cases

    executors = {}
    for key, device in devices.items():
        executors[key] = _get_executor(folder, device)
        _add_device_results(device, executors[key])

    results = []
    for index, (key, circuit, shots) in enumerate(cases):
        if index % 500 == 0:
            print(f"{index} of {len(cases)}", file=sys.stderr, flush=True)
        results.append(
            {
                "device": key,
                "circuit": circuit,
                "shots": shots,
                "python": _run(executors[key], circuit, shots, folder),
            }
        )
    with open(folder / "cases.json", "w") as file:
        json.dump({"devices": devices, "cases": results}, file)


def _get_test_circuits(folder: Path) -> list:
    """The circuits the Python tests read or convert, those of the test jobs and the
    extra ones"""
    captured = folder / "captured.json"
    with tempfile.TemporaryDirectory() as temp:
        subprocess.run(
            [sys.executable, "-m", "pytest", "-q", "-p", "capture_circuits"]
            + ["-p", "no:cacheprovider", "--basetemp", f"{temp}/pytest", *_TESTS],
            cwd=_ROOT,
            env={
                **os.environ,
                "BCC_CAPTURE": str(captured),
                "PYTHONPATH": f"{_HERE}{os.pathsep}{_ROOT}",
            },
            stdout=sys.stderr,
            check=False,
        )
    circuits = json.loads(captured.read_text())
    for file in sorted(_FIXTURES.glob("*jobs_to_upload*.json")):
        jobs = json.loads(file.read_text())
        for job in jobs.values() if isinstance(jobs, dict) else jobs:
            params = job.get("params") if isinstance(job, dict) else None
            for circuit in params.get("circuits") or [] if isinstance(params, dict) else []:
                if isinstance(circuit, dict) and isinstance(circuit.get("qasm"), str):
                    circuits.append(
                        {
                            "name": circuit["name"],
                            "qasm": circuit["qasm"],
                            "num_clbits": circuit.get("num_clbits"),
                        }
                    )
    circuits += [
        {"name": f"extra {index} é²½_!", "qasm": qasm, "num_clbits": None}
        for index, qasm in enumerate(_EXTRA)
    ]
    return circuits


def _write_device(
    folder: Path, key: str, settings: dict, seed: dict, hardware: str
) -> dict:
    directory = folder / "devices" / key
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "backend.toml").write_text(toml.dumps(settings))
    (directory / "seed.toml").write_text(toml.dumps(seed))
    return {
        "backend": str(directory / "backend.toml"),
        "seed": str(directory / "seed.toml"),
        "hardware": hardware,
    }


def _write_fixture_devices(folder: Path) -> dict:
    """The devices of the tests, and some that refuse what theirs take"""
    hardware = str(_FIXTURES / "dummy-hardware-config.json")
    base = toml.load(_FIXTURES / "backend_config.toml")
    system = toml.load(_FIXTURES / "dummy_system.seed.toml")
    from tests.utils.circuits import get_gate_level_seed

    gate_level = json.loads(json.dumps(get_gate_level_seed()))
    sim = toml.load(_FIXTURES / "backend_config.simq2.toml")
    sim_seed = toml.load(_FIXTURES / "sim_2q.seed.toml")

    def changed(settings: dict, change) -> dict:
        settings = json.loads(json.dumps(settings))
        change(settings)
        return settings

    def set_tight_limits(settings: dict) -> None:
        settings["pulse_limits"] = {
            "max_amplitude": {"drive": 0.05, "readout": 0.1},
            "max_frequency_offset": 1234.5,
            "max_energy_per_shot": {"drive": 3e-12, "readout": 1e-9},
            "max_energy_per_job": {"drive": 1e-10, "readout": 1e-6},
            "max_pulse_duration": 1.23456789e-7,
            "max_samples_per_waveform": 41,
            "max_capture_duration": 1e-7,
        }

    ahead = changed(
        sim,
        lambda s: s["device_config"].update(
            phase_directions={"q12": "ahead", "q13": "ahead"}
        ),
    )
    slow = changed(base, lambda s: s["general_config"].update(dt=2e-9))
    unlimited = changed(base, lambda s: s.pop("pulse_limits"))
    uncalibrated = changed(
        base, lambda s: s["general_config"].update(simulator=False, max_clbits=3)
    )
    uncalibrated.pop("simulator", None)
    devices = {
        "gate_level": (base, gate_level),
        "system": (base, system),
        "tight": (changed(base, set_tight_limits), gate_level),
        "unlimited": (unlimited, gate_level),
        "slow": (slow, gate_level),
        "uncalibrated": (uncalibrated, {}),
        "sim": (sim, sim_seed),
        "ahead": (ahead, sim_seed),
    }
    return {
        key: _write_device(folder, key, settings, seed, hardware)
        for key, (settings, seed) in devices.items()
    }


def _write_corpus(folder: Path, corpus_file: Path):
    """The corpus's devices, as backend configs and calibrations like those its device
    configurations were made of, and its circuits and their defcal programs"""
    with lzma.open(corpus_file) as file:
        corpus = json.load(file)
    hardware = str(corpus_file.with_name("hardware.json"))
    base = toml.load(_FIXTURES / "backend_config.toml")
    devices = {}
    for index, device in enumerate(corpus["devices"]):
        key = f"corpus{index}"
        settings = json.loads(json.dumps(base))
        settings.pop("simulator", None)
        settings.pop("gates", None)
        names = device["program_rules"]["qubits"]
        settings["general_config"].update(
            name=device["name"], num_qubits=len(names), max_clbits=12, simulator=False
        )
        settings["device_config"].update(
            qubit_ids=names,
            coupling_dict={
                f"u{number}": name.split("_")
                for number, name in enumerate(device["edges"])
            },
            phase_directions={
                name: element["rz"]["phase_direction"]
                for name, element in device["elements"].items()
            },
        )
        devices[key] = _write_device(
            folder, key, settings, _get_corpus_seed(device), hardware
        )
    cases = []
    for case in corpus["cases"]:
        for field in ("circuit", "program"):
            circuit = {
                "name": f"{case['name']} {field}",
                "qasm": case[field],
                "num_clbits": None,
            }
            cases.append((f"corpus{case['device']}", circuit, 100))
    return devices, cases


def _get_corpus_seed(device: dict) -> dict:
    """A calibration whose pulses are near those of the corpus's device configuration"""
    frames = device["program_rules"]["frames"]
    qubits, resonators, couplers = [], [], []
    for name, element in device["elements"].items():
        qubit = {"id": name}
        if "rxy" in element:
            samples = [
                complex(*s) if isinstance(s, list) else complex(s)
                for s in element["rxy"]["samples"]
            ]
            qubit.update(
                frequency=element["clock_freqs"]["f01"],
                pi_pulse_amplitude=max(abs(s) for s in samples),
                pi_pulse_duration=len(samples) * 1e-9,
                pi_pulse_motzoi=-1.5e-9 / len(samples) / 1e-9,
            )
        qubits.append(qubit)
        if "measure" in element:
            measure = element["measure"]
            resonators.append(
                {
                    "id": name,
                    "frequency": element["clock_freqs"]["readout"],
                    "pulse_amplitude": measure["pulse_amp"],
                    "pulse_duration": measure["pulse_duration"],
                    "acq_delay": measure["acq_delay"],
                    "acq_integration_time": measure["integration_time"],
                }
            )
    for number, (name, edge) in enumerate(device["edges"].items()):
        parent, child = name.split("_")
        flux = edge["cz"]["flux_pulse"]
        samples = flux.get("samples") or []
        frame = frames.get(f"{name}_coupler") or {}
        couplers.append(
            {
                "id": number,
                "full_name": name,
                "control_qubit": parent,
                "target_qubit": child,
                "frequency": frame.get("frequency", 0.0),
                "cz_pulse_amplitude": max((abs(s) for s in samples), default=0.0),
                "cz_pulse_duration_before": flux["wait_time"],
                "cz_pulse_duration_rise": 0.0,
                "cz_pulse_duration_constant": len(samples) * 1e-9,
                "control_rz_lambda": math.radians(edge["cz"]["parent_phase_correction"]),
                "target_rz_lambda": math.radians(edge["cz"]["child_phase_correction"]),
            }
        )
    lda = {
        name: {"coef_0": 1.0, "coef_1": 1.0, "intercept": 0.0}
        for name in device["elements"]
    }
    return {
        "calibration_config": {
            "qubit": qubits,
            "readout_resonator": resonators,
            "coupler": couplers,
            "discriminators": {"lda": lda},
        }
    }


def _get_executor(folder: Path, device: dict) -> RfqontrolExecutor:
    """An executor that compiles for the device, without its instruments"""
    executor = object.__new__(RfqontrolExecutor)
    executor.backend_config = BackendConfig.from_toml(
        device["backend"], seed_file=device["seed"]
    )
    executor.hardware_config = _get_hardware_config(Path(device["hardware"]))
    executor._hardware_config = HardwareConfig.from_dict(executor.hardware_config)
    executor._apply_calibration()
    executor.data_dir = folder / "data"
    executor._twin = None
    executor.create_logger = lambda *args, **kwargs: _Silent()
    return executor


class _Silent:
    def __getattr__(self, name):
        return lambda *args, **kwargs: None


def _add_device_results(device: dict, executor: RfqontrolExecutor) -> None:
    """The frames and defcals the device publishes, and what the gate-level check
    finds of it"""
    frames, defcals = get_pulse_calibration(
        executor.backend_config, executor.hardware_config
    )
    device["frames"] = [frame.model_dump(mode="json") for frame in frames]
    device["defcals"] = [defcal.model_dump(mode="json") for defcal in defcals]
    device["findings"] = [
        [finding.is_error, finding.subject, finding.message]
        for finding in check_configs(executor.backend_config, executor.hardware_config)
    ]


def _run(executor, circuit: dict, shots: int, folder: Path) -> dict:
    from libs.quantum_executor.base.circuits import QasmCircuit

    written = QasmCircuit(**circuit)
    params = CircuitJobParams(circuits=[written], shots=shots)
    return {
        "read": _outcome(lambda: _read(written, executor.backend_config)),
        "upload": {
            str(is_allowed).lower(): _upload(executor, params, is_allowed)
            for is_allowed in (True, False)
        },
        "preprocess": _outcome(lambda: _preprocess(executor, params, folder)),
    }


def _outcome(task) -> dict:
    try:
        return {"ok": task()}
    except UnsupportedCircuitError as exp:
        return {
            "unsupported": [
                f"{exp}",
                getattr(exp, "line", None),
                getattr(exp, "column", None),
            ]
        }
    except Exception as exp:
        print(f"internal: {type(exp).__name__}: {exp}", file=sys.stderr)
        return {"internal": True}


def _read(circuit, backend_config) -> dict:
    read = read_circuit(circuit, backend_config)
    pulses = None
    if read.pulses is not None:
        pulses = {
            "operations": [
                {type(op).__name__: vars_of(op)} for op in read.pulses.operations
            ],
            "duration": read.pulses.duration,
        }
    return {
        "readout": read.readout.to_dict(),
        "labels": list(read.labels),
        "pulses": pulses,
        "needs": [
            {"kind": need.kind, "qubit_ids": list(need.qubit_ids)}
            for need in read.needs
        ],
        "frames": list(read.frames),
        "refusal": read.refusal,
    }


def vars_of(op) -> dict:
    from dataclasses import asdict

    return asdict(op)


def _upload(executor, params: CircuitJobParams, is_allowed: bool):
    """The status and detail of the upload check's response, or null if it is taken"""
    job = {"job_id": "job", "params": params.model_dump(mode="json")}
    upload_file = type("Upload", (), {"file": io.BytesIO(json.dumps(job).encode())})()
    options = type("Options", (), {"backend_config": executor.backend_config})()
    device = type("Device", (), {"executor_options": options})()
    credentials = type("Claims", (), {"is_pulse_allowed": is_allowed})()
    try:
        _check_circuits(device, upload_file, credentials)
    except InvalidCircuitError as exp:
        detail = {
            "message": f"{exp}",
            "circuit_index": exp.circuit_index,
            "line": exp.line,
            "column": exp.column,
        }
        return [422, detail]
    except UnauthorizedError as exp:
        return [403, f"{exp}"]
    except InvalidRequestError as exp:
        return [400, f"{exp}"]
    except Exception as exp:
        print(f"upload: {type(exp).__name__}: {exp}", file=sys.stderr)
        return [500, "Unexpected server error"]
    return None


def _preprocess(executor, params: CircuitJobParams, folder: Path) -> dict:
    experiments = []
    compile_circuits = executor.__class__.to_circuit_experiments

    def keep(circuits, native_config):
        experiments.extend(compile_circuits(executor, circuits, native_config))
        return experiments

    executor.to_circuit_experiments = keep
    try:
        duration, _ = preprocess_circuits(executor, params, "job", folder)
    finally:
        del executor.to_circuit_experiments
    return {
        "duration": duration,
        "experiments": [
            {
                "name": experiment.name,
                "duration": experiment.duration,
                "shot_duration": experiment.schedule.shot_duration,
                "readout": experiment.readout.to_dict(),
                "labels": list(experiment.schedule.labels),
                "instructions": {
                    name: instructions.to_dict()
                    for name, instructions in experiment.schedule.instructions.items()
                },
            }
            for experiment in experiments
        ],
    }


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), *sys.argv[2:])
