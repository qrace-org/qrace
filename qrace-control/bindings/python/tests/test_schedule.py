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

import json
import math
from pathlib import Path

import pytest
from qrace import control
from helpers import as_device, as_hardware, as_schedule, as_timed
from qrace.control import DeviceConfig, ErrorKind, ControlError, Schedule, compile_to_device
from qrace.control.qblox import Cluster, compile

TIMEOUT = 5.0
DATA = Path(__file__).resolve().parents[3] / "crates/interface/rust/examples/data"
REFERENCE_DEVICES = Path(__file__).resolve().parents[3] / "tests/reference/devices"
GATES = json.loads((DATA / "gates.json").read_text())
DEVICE_YAML = (DATA / "device_config.yaml").read_text()
HARDWARE = (DATA / "hardware_config.json").read_text()


def test_gates_compile_to_a_timed_schedule():
    timed = compile_to_device(as_schedule(GATES), as_device(DEVICE_YAML)).to_dict()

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


def test_a_loop_is_written_out_and_alap_ends_each_operation_at_the_next():
    schedule = {
        "operations": [
            {"name": "X", "qubit": "q0", "rel_time": -1e-8},
            {
                "name": "LoopOperation",
                "repetitions": 3,
                "body": {"name": "Schedule", "schedule": {"operations": [
                    {"name": "X90", "qubit": "q0"},
                    {"name": "IdlePulse", "duration": 2e-8},
                ]}},
            },
        ]
    }

    soon = compile_to_device(as_schedule(schedule), as_device(DEVICE_YAML)).to_dict()
    late = compile_to_device(as_schedule(schedule), as_device(DEVICE_YAML.replace("asap", "alap"))).to_dict()

    names = ["DRAGPulse"] + ["DRAGPulse", "IdlePulse"] * 3
    assert [operation["name"] for operation in soon["operations"]] == names
    assert [operation["name"] for operation in late["operations"]] == names
    # A pass is 40 ns. As late as possible, the X ends 10 ns before the loop starts; as soon as
    # possible it starts 10 ns before the start, and all is moved by that.
    assert [round(operation["time"] * 1e9) for operation in late["operations"]] == [
        0, 30, 50, 70, 90, 110, 130,
    ]
    assert [round(operation["time"] * 1e9) for operation in soon["operations"]] == [
        0, 20, 40, 60, 80, 100, 120,
    ]


def test_the_schedule_and_the_device_are_read_from_dicts_text_and_files(tmp_path):
    # A device file read with Python's json has nan where a value is not set.
    device_text = (REFERENCE_DEVICES / "one_qubit.json").read_text()
    device = json.loads(device_text)
    assert math.isnan(device["elements"]["q0"]["clock_freqs"]["f12"])
    gates = [{"name": "X", "qubit": "q0"}, {"name": "Measure", "qubits": ["q0"]}]
    schedule = {"operations": gates}
    (tmp_path / "schedule.json").write_text(json.dumps(schedule))

    timed = compile_to_device(Schedule.from_dict(schedule), DeviceConfig.from_dict(device))

    assert compile_to_device(Schedule.from_json(json.dumps(schedule)), DeviceConfig.from_json(device_text)) == timed
    assert compile_to_device(Schedule.from_file(tmp_path / "schedule.json"), DeviceConfig.from_file(REFERENCE_DEVICES / "one_qubit.json")) == timed
    assert Schedule.from_dict(Schedule.from_dict(schedule).to_dict()) == Schedule.from_dict(schedule)
    assert [operation["name"] for operation in timed.to_dict()["operations"]] == [
        "DRAGPulse",
        "ResetClockPhase",
        "SquarePulse",
        "IQIntegration",
    ]
    assert control.compile_to_device is compile_to_device


def test_gates_run_on_a_cluster(start_emulator):
    address = start_emulator("--module", "2=qcm-rf", "--module", "4=qrm-rf")
    timed = compile_to_device(as_schedule(GATES), as_device(DEVICE_YAML)).to_dict()

    instructions = compile(as_timed(timed), as_hardware(HARDWARE)).clusters["cluster0"]
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        results = cluster.get_results(instructions)

    assert list(results) == ["q0"]
    assert len(results["q0"].values) == 1


def test_a_qubit_is_reset_on_what_is_measured(start_emulator):
    address = start_emulator("--module", "2=qcm-rf", "--module", "4=qrm-rf")
    schedule = {
        "repetitions": 4,
        "operations": [
            {"name": "X90", "qubit": "q0"},
            {"name": "ConditionalReset", "qubit": "q0", "acq_label": "herald",
             "average_segment_repetitions": False},
            {"name": "Measure", "qubits": ["q0"], "acq_protocol": "ThresholdedIQIntegration",
             "feedback_trigger_label": "q0", "average_segment_repetitions": False},
            {"name": "ConditionalOperation", "feedback_trigger_label": "q0", "rel_time": 364e-9,
             "body": {"name": "Schedule", "schedule": {"operations": [
                 {"name": "Y", "qubit": "q0"}, {"name": "Z", "qubit": "q0"}]}}},
        ],
    }

    timed = compile_to_device(as_schedule(schedule), as_device(DEVICE_YAML)).to_dict()
    instructions = compile(as_timed(timed), as_hardware(HARDWARE)).clusters["cluster0"]
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        results = cluster.get_results(instructions)

    conditionals = [op for op in timed["operations"] if op["name"] == "ConditionalOperation"]
    assert [op["feedback_trigger_label"] for op in conditionals] == ["q0", "q0"]
    # The X of the reset, and 4 ns for the sequencer.
    assert round(conditionals[0]["duration"] * 1e9) == 24
    assert [op["name"] for op in conditionals[1]["operations"]] == ["DRAGPulse", "ShiftClockPhase"]
    modules = instructions.to_dict()["modules"]
    control = modules[2]["sequencers"][0]
    readout = modules[4]["sequencers"][0]
    program = control["sequence"]["program"]
    assert program.count("set_cond 1,1,0,4") == 2 and program.count("set_cond 0,0,0,0") == 2
    assert program.count("latch_rst") == 2 and "set_latch_en 1,4" in program
    assert list(control["settings"]["thresholded_acq_trigger_read_settings"]) == [1]
    assert readout["settings"]["thresholded_acq_trigger_write_address"] == 1
    assert list(results) == ["0", "herald"]
    assert len(results["herald"].values) == 4


def test_a_loop_the_cluster_runs_acquires_what_one_written_out_does(start_emulator):
    address = start_emulator("--module", "2=qcm-rf", "--module", "4=qrm-rf")

    def get_schedule(strategy):
        loop = {
            "name": "LoopOperation",
            "repetitions": 5,
            "body": {"name": "Schedule", "schedule": {"operations": [
                {"name": "X", "qubit": "q0"},
                {"name": "Rz", "qubit": "q0", "theta": 30},
                {"name": "Measure", "qubits": ["q0"], "acq_label": "shots",
                 "average_segment_repetitions": False},
                {"name": "Measure", "qubits": ["q0"], "acq_label": "mean"},
            ]}},
        }
        if strategy:
            loop["strategy"] = strategy
        return {"repetitions": 4, "operations": [loop, {"name": "Measure", "qubits": ["q0"]}]}

    results, programs, timed = {}, {}, {}
    for strategy in (None, "unrolled", "realtime"):
        timed[strategy] = compile_to_device(as_schedule(get_schedule(strategy)), as_device(DEVICE_YAML))
        instructions = compile(timed[strategy], as_hardware(HARDWARE)).clusters["cluster0"]
        programs[strategy] = instructions.to_dict()["modules"][2]["sequencers"][0]["sequence"]["program"]
        with Cluster.connect(address, TIMEOUT) as cluster:
            cluster.prepare(instructions)
            cluster.start(instructions)
            cluster.wait_done(instructions, TIMEOUT)
            results[strategy] = cluster.get_results(instructions)

    assert timed[None] == timed["unrolled"]
    timed = {strategy: value.to_dict() for strategy, value in timed.items()}
    loop = timed["realtime"]["operations"][0]
    assert (loop["name"], loop["repetitions"]) == ("LoopOperation", 5)
    assert len(timed["realtime"]["operations"]) < len(timed["unrolled"]["operations"]) / 4
    # The program has the pulse of the body once, and the results are of the same shape.
    plays = {
        strategy: sum(line.strip().startswith("play") for line in program.splitlines())
        for strategy, program in programs.items()
    }
    assert plays == {None: 5, "unrolled": 5, "realtime": 1}
    shapes = {
        strategy: {
            label: (result.bin_mode.value, result.repetitions, len(result.values))
            for label, result in strategy_results.items()
        }
        for strategy, strategy_results in results.items()
    }
    assert shapes["realtime"] == shapes["unrolled"]
    assert shapes["realtime"] == {
        "shots": ("append", 4, 20),
        "mean": ("average", 1, 5),
        "0": ("average", 1, 1),
    }


@pytest.mark.parametrize(
    ("schedule", "device", "kind", "text"),
    [
        ({"operations": [{"name": "X", "qubit": "q9"}]}, DEVICE_YAML, ErrorKind.INVALID_INPUT, "'q9'"),
        ({"operations": [{"name": "Xx", "qubit": "q0"}]}, DEVICE_YAML, ErrorKind.INVALID_INPUT, "'Xx'"),
        ({"operations": []}, DEVICE_YAML, ErrorKind.INVALID_INPUT, "no operations"),
        (
            {"operations": [{"name": "X", "qubit": "q0", "device_overrides": {"amp": 1}}]},
            DEVICE_YAML,
            ErrorKind.INVALID_INPUT,
            "'amp'",
        ),
        (
            {"operations": [{"name": "Measure", "qubits": ["q0"], "acq_protocol": "LongTimeTrace"}]},
            DEVICE_YAML,
            ErrorKind.UNSUPPORTED,
            "LongTimeTrace",
        ),
        (GATES, DEVICE_YAML.replace("amp180: 0.25", "amp180: .nan"), ErrorKind.INVALID_INPUT, "rxy.amp180"),
        (GATES, "elements: [", ErrorKind.INVALID_INPUT, "device configuration"),
        (GATES, DEVICE_YAML + "\0", ErrorKind.INVALID_INPUT, "'text' holds a zero byte"),
        (json.dumps(GATES) + "\0", DEVICE_YAML, ErrorKind.INVALID_INPUT, "'text' holds a zero byte"),
        (GATES, {"elements": {"q0": {"element_type": "BasicTransmonElement", "measure": 1}}},
         ErrorKind.INVALID_INPUT, "device configuration"),
        ({"operations": [{"name": "Rz", "theta": math.nan, "qubit": "q0"}]}, DEVICE_YAML,
         ErrorKind.INVALID_INPUT, "the Schedule cannot be written as JSON"),
    ],
)
def test_what_cannot_be_compiled_says_why(schedule, device, kind, text):
    with pytest.raises(ControlError) as raised:
        compile_to_device(as_schedule(schedule), as_device(device))

    assert raised.value.kind == kind
    assert text in str(raised.value)


@pytest.mark.parametrize("argument", [None, 3, 1.5, [], (), b"{}", True, "{}", {}])
def test_an_argument_of_the_wrong_type_is_a_type_error(argument):
    with pytest.raises(TypeError):
        compile_to_device(argument, as_device(DEVICE_YAML))
    with pytest.raises(TypeError):
        compile_to_device(as_schedule(GATES), argument)
    with pytest.raises(TypeError):
        compile(compile_to_device(as_schedule(GATES), as_device(DEVICE_YAML)), argument)


@pytest.mark.parametrize("argument", [None, 3, [], "{}", b"{}"])
def test_a_schedule_and_a_device_are_read_from_a_dict_only_by_from_dict(argument):
    with pytest.raises(TypeError, match="from_dict takes a dict"):
        Schedule.from_dict(argument)
    with pytest.raises(TypeError, match="from_dict takes a dict"):
        DeviceConfig.from_dict(argument)


def test_a_file_that_is_not_json_or_yaml_by_its_name_is_refused(tmp_path):
    path = tmp_path / "device.ini"
    path.write_text("[a]")
    with pytest.raises(ControlError, match="must end in .json, .yaml or .yml") as raised:
        DeviceConfig.from_file(path)
    assert raised.value.kind == ErrorKind.INVALID_INPUT
    with pytest.raises(ControlError, match="No such file") as raised:
        DeviceConfig.from_file(tmp_path / "missing.yaml")
    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_a_device_read_as_json_may_have_null_weights():
    device = json.loads((REFERENCE_DEVICES / "one_qubit.json").read_text())
    device["elements"]["q0"]["measure"]["acq_weights_a"] = None
    device["elements"]["q0"]["measure"]["acq_weights_b"] = None

    timed = compile_to_device(as_schedule({"operations": [{"name": "Measure", "qubits": ["q0"]}]}), as_device(device))

    assert timed.to_dict()["operations"][-1]["name"] == "IQIntegration"


def test_a_number_too_large_to_play_is_refused():
    gate = {"name": "X", "qubit": "q0", "device_overrides": {"amp180": 1.7e308}}

    with pytest.raises(ControlError, match="'amplitude' of operation 0 is not a finite number"):
        compile_to_device(as_schedule({"operations": [gate]}), as_device(DEVICE_YAML))
