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

import json
import math
from pathlib import Path

import pytest
import rfqontrol
from rfqontrol import RfqontrolError, compile_to_device
from rfqontrol.qblox import Cluster, compile

TIMEOUT = 5.0
DATA = Path(__file__).resolve().parents[3] / "crates/rfqontrol/examples/data"
REFERENCE_DEVICES = Path(__file__).resolve().parents[3] / "tests/reference/devices"
GATES = json.loads((DATA / "gates.json").read_text())
DEVICE_YAML = (DATA / "device_config.yaml").read_text()
HARDWARE = (DATA / "hardware_config.json").read_text()


def test_gates_compile_to_a_timed_schedule():
    timed = compile_to_device(GATES, DEVICE_YAML)

    assert timed["name"] == "superpose and read out q0"
    assert timed["repetitions"] == 1024
    assert timed["clocks"] == {"q0.01": 5.1e9, "q0.ro": 7.2e9}
    names = [operation["name"] for operation in timed["operations"]]
    assert names == [
        "IdlePulse",
        "ShiftClockPhase",
        "DRAGPulse",
        "ShiftClockPhase",
        "DRAGPulse",
        "ResetClockPhase",
        "SquarePulse",
        "IQIntegration",
    ]
    hadamard = timed["operations"][2]
    assert hadamard["time"] == 2e-4
    assert hadamard["amplitude"] == 0.125
    assert hadamard["phase"] == 90
    assert timed["operations"][7]["acq_label"] == "q0"


def test_the_schedule_and_the_device_are_dicts_or_text():
    # A device file read with Python's json has nan where a value is not set.
    device_text = (REFERENCE_DEVICES / "one_qubit.json").read_text()
    device = json.loads(device_text)
    assert math.isnan(device["elements"]["q0"]["clock_freqs"]["f12"])
    gates = [{"name": "X", "qubit": "q0"}, {"name": "Measure", "qubits": ["q0"]}]
    schedule = {"operations": gates}

    timed = compile_to_device(schedule, device)

    assert compile_to_device(json.dumps(schedule), device_text) == timed
    assert [operation["name"] for operation in timed["operations"]] == [
        "DRAGPulse",
        "ResetClockPhase",
        "SquarePulse",
        "IQIntegration",
    ]
    assert rfqontrol.compile_to_device is compile_to_device


def test_gates_run_on_a_cluster(start_emulator):
    address = start_emulator("--module", "2=qcm-rf", "--module", "4=qrm-rf")
    timed = compile_to_device(GATES, DEVICE_YAML)

    instructions = compile(timed, HARDWARE)["cluster0"]
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        results = cluster.get_results(instructions)

    assert list(results) == ["q0"]
    assert len(results["q0"]["values"]) == 1


@pytest.mark.parametrize(
    ("schedule", "device", "kind", "text"),
    [
        ({"operations": [{"name": "X", "qubit": "q9"}]}, DEVICE_YAML, "invalid_input", "'q9'"),
        ({"operations": [{"name": "Xx", "qubit": "q0"}]}, DEVICE_YAML, "invalid_input", "'Xx'"),
        ({"operations": []}, DEVICE_YAML, "invalid_input", "no operations"),
        (
            {"operations": [{"name": "X", "qubit": "q0", "device_overrides": {"amp": 1}}]},
            DEVICE_YAML,
            "invalid_input",
            "'amp'",
        ),
        (GATES, DEVICE_YAML.replace("asap", "alap"), "unsupported", "alap"),
        (GATES, DEVICE_YAML.replace("amp180: 0.25", "amp180: .nan"), "invalid_input", "rxy.amp180"),
        (GATES, "elements: [", "invalid_input", "device configuration"),
        (GATES, 3, "invalid_input", "'device_config' is a int"),
        ([], DEVICE_YAML, "invalid_input", "'schedule' is a list"),
        ({"operations": [{"name": "Rz", "theta": math.nan, "qubit": "q0"}]}, DEVICE_YAML,
         "invalid_input", "'schedule' cannot be written as JSON"),
    ],
)
def test_what_cannot_be_compiled_says_why(schedule, device, kind, text):
    with pytest.raises(RfqontrolError) as raised:
        compile_to_device(schedule, device)

    assert raised.value.kind == kind
    assert text in str(raised.value)
