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
"""Tests that a circuit compiled as written, by the device's rfqontrol configuration,
plays what the program of it plays"""

import json

import numpy as np
import pytest
import toml

pytest.importorskip("rfqontrol")

import rfqontrol  # noqa: E402
from rfqontrol import DeviceConfig, SchedulingStrategy  # noqa: E402

from libs.device_parameters import BackendConfig  # noqa: E402
from libs.quantum_executor.base.circuits import QasmCircuit  # noqa: E402
from libs.quantum_executor.base.qasm import to_native_circuit  # noqa: E402
from libs.quantum_executor.rfqontrol.configuration import (  # noqa: E402
    get_device_config,
)
from libs.quantum_executor.rfqontrol.device import (  # noqa: E402
    TIMEGRID,
    get_ahead_qubits,
    get_device,
    get_frame_frequencies,
)
from libs.quantum_executor.rfqontrol.executor import (  # noqa: E402
    _get_hardware_config,
)
from libs.quantum_executor.rfqontrol.program import get_program  # noqa: E402
from tests.utils.circuits import get_gate_level_seed, get_qasm  # noqa: E402
from tests.utils.env import (  # noqa: E402
    TEST_BACKEND_SETTINGS_FILE,
    TEST_HARDWARE_CONFIG_FILE,
)

_NS = 1e-9
_CIRCUITS = {
    "one-qubit-gates": "x $0;\nh $1;\nrz(0.3) $2;\nsx $2;\nU(0.1, 0.2, 0.3) $0;",
    "two-qubit-gates": "cz $0, $1;\ncx $1, $0;\nswap $0, $1;\nx $2;",
    "waits": "delay[30ns] $0;\nreset $1;\nbarrier $0, $1;\nx $2;\ndelay[6ns];",
    "runs": "x $0;\nc[0] = measure $0;\nc[1] = measure $1;\nc[0] = measure $2;",
    "three-qubit-gate": "qubit[3] q;\nx q;\nbarrier q;\ncz q[0], q[1];",
    "cal": (
        'defcalgrammar "openpulse";\n'
        "cal {\n"
        "    play(q12_drive, gaussian(0.2, 40ns, 10ns));\n"
        "    shift_frequency(q12_drive, -1e6);\n"
        "    set_phase(q13_drive, 0.5);\n"
        "    play(q12_readout, constant(0.2, 1us));\n"
        "    c[0] = capture_v1(q12_readout, 801ns);\n"
        "}\n"
        "x $0;\nx $2;"
    ),
    "defcal": (
        'defcalgrammar "openpulse";\n'
        "defcal x $1 { play(q13_drive, constant(0.1, 16ns)); }\n"
        "x $1;\ncz $0, $1;\nc[1] = measure $1;"
    ),
}


@pytest.fixture(scope="module")
def backend_config(tmp_path_factory) -> BackendConfig:
    """The test backend config of three qubits, with the gate-level seed"""
    seed_file = tmp_path_factory.mktemp("configuration") / "seed.toml"
    seed_file.write_text(toml.dumps(get_gate_level_seed()))
    return BackendConfig.from_toml(TEST_BACKEND_SETTINGS_FILE, seed_file=str(seed_file))


@pytest.mark.parametrize("phase_direction", ["behind", "ahead"])
@pytest.mark.parametrize("body", _CIRCUITS.values(), ids=_CIRCUITS.keys())
def test_a_circuit_as_written_plays_what_its_program_plays(
    backend_config, body, phase_direction
):
    qubit_ids = backend_config.device_config.qubit_numbers
    device_config = backend_config.device_config.model_copy(
        update={"phase_directions": {f"q{q:02d}": phase_direction for q in qubit_ids}}
    )
    config = backend_config.model_copy(update={"device_config": device_config})
    hardware_config = _get_hardware_config(TEST_HARDWARE_CONFIG_FILE)
    qasm = get_qasm(body + "\nc[2] = measure $0;", num_clbits=3)
    native = to_native_circuit(QasmCircuit(name="t", qasm=qasm), dt=_NS)
    device = get_device(config)
    program = get_program(
        native,
        device,
        qubit_ids,
        get_ahead_qubits(device, config, hardware_config),
        get_frame_frequencies(config),
        _NS,
    )
    rules = get_device_config(config, hardware_config)

    by_program = rfqontrol.compile_to_device(
        rfqontrol.convert_to_schedule(program.text, time_step=_NS),
        DeviceConfig(scheduling_strategy=SchedulingStrategy.ALAP),
    )
    schedule = rfqontrol.convert_to_schedule(qasm, time_step=_NS, device=rules)
    as_written = rfqontrol.compile_to_device(schedule, rules)

    operations, samples = _get_played(as_written)
    expected_operations, expected_samples = _get_played(by_program)
    assert operations == expected_operations
    # to the last bits, which the program's text and the configuration's numbers may differ in
    for got, expected in zip(samples, expected_samples):
        np.testing.assert_allclose(got, expected, rtol=0, atol=1e-12)
    # program rules have no delay at a shot's end, which the program leaves a grid interval
    assert as_written.duration + TIMEGRID == pytest.approx(
        by_program.duration, abs=1e-12
    )
    assert list(schedule.acquisitions) == list(program.labels)


def _get_played(timed: rfqontrol.qblox.TimedSchedule) -> tuple:
    """Gets what a timed schedule does and when, but its waits and empty phase shifts: its
    operations without their samples, and their samples, sorted alike"""
    played = []
    for operation in timed.operations:
        values = operation.to_dict()
        if values["name"] == "IdlePulse":
            continue
        if values["name"] == "ShiftClockPhase":
            values["phase_shift"] = round(values["phase_shift"] % 360.0, 7) % 360.0
            if values["phase_shift"] == 0.0:
                continue
        values["time"] = round(values["time"] * 1e9, 3)
        samples = np.asarray(values.pop("samples", []), dtype=float)
        played.append((json.dumps(_round(values)), samples))
    played.sort(key=lambda entry: entry[0])
    return [entry[0] for entry in played], [entry[1] for entry in played]


def _round(value):
    """A value as it is compared, without the last bits of its floats"""
    if isinstance(value, float):
        return round(value, 9) + 0.0
    if isinstance(value, list):
        return [_round(item) for item in value]
    if isinstance(value, dict):
        return {key: _round(item) for key, item in value.items()}
    return value
