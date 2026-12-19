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

import copy
import json
import math

import pytest

from rfqontrol import RfqontrolError
from rfqontrol.qblox import Cluster, compile

TIMEOUT = 5.0
QCM_SLOT = 2
QRM_SLOT = 4
SEQUENCER = 0
SCHEDULE = {
    "name": "readout",
    "repetitions": 4,
    "clocks": {"q0.01": 5e7, "q0.ro": 3e7},
    "operations": [
        {
            "time": 0,
            "name": "DRAGPulse",
            "amplitude": 0.5,
            "beta": 1e-10,
            "duration": 2e-8,
            "port": "q0:mw",
            "clock": "q0.01",
        },
        {
            "time": 2e-8,
            "name": "SquarePulse",
            "amplitude": 0.25,
            "duration": 3e-7,
            "port": "q0:res",
            "clock": "q0.ro",
        },
        {
            "time": 1.2e-7,
            "name": "IQIntegration",
            "duration": 3e-7,
            "acq_label": "m0",
            "port": "q0:res",
            "clock": "q0.ro",
        },
    ],
}
HARDWARE_CONFIG = {
    "hardware_description": {
        "cluster0": {
            "instrument_type": "Cluster",
            "ref": "internal",
            "modules": {"2": {"instrument_type": "QCM"}, "4": {"instrument_type": "QRM"}},
        }
    },
    "hardware_options": {"modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}}},
    "connectivity": {
        "graph": [
            ["cluster0.module2.complex_output_0", "q0:mw"],
            ["cluster0.module4.complex_output_0", "q0:res"],
            ["cluster0.module4.complex_input_0", "q0:res"],
        ]
    },
}
HARDWARE_CONFIG_YAML = """
hardware_description:
  cluster0:
    instrument_type: Cluster
    ref: internal
    modules:
      2: {instrument_type: QCM}
      4: {instrument_type: QRM}
hardware_options:
  modulation_frequencies:
    q0:mw-q0.01: {interm_freq: 5.0e+7}
connectivity:
  graph:
    - [cluster0.module2.complex_output_0, 'q0:mw']
    - [cluster0.module4.complex_output_0, 'q0:res']
    - [cluster0.module4.complex_input_0, 'q0:res']
"""


def test_a_schedule_compiles_to_instructions_by_cluster_slot_and_sequencer():
    compiled = compile(SCHEDULE, HARDWARE_CONFIG)

    assert list(compiled) == ["cluster0"]
    modules = compiled["cluster0"]["modules"]
    assert sorted(modules) == [QCM_SLOT, QRM_SLOT]
    control = modules[QCM_SLOT]["sequencers"][SEQUENCER]
    assert control["settings"]["port"] == "q0:mw"
    assert control["settings"]["modulation_freq"] == 5e7
    assert "play" in control["sequence"]["program"]
    readout = modules[QRM_SLOT]["sequencers"][SEQUENCER]
    assert "acquire" in readout["sequence"]["program"]
    assert readout["settings"]["integration_length_acq"] == 300
    assert readout["acq_hardware_mapping"][0]["acq_label"] == "m0"


def test_text_compiles_to_what_dicts_compile_to():
    from_dicts = compile(SCHEDULE, HARDWARE_CONFIG)

    assert compile(json.dumps(SCHEDULE), json.dumps(HARDWARE_CONFIG)) == from_dicts
    assert compile(SCHEDULE, HARDWARE_CONFIG_YAML) == from_dicts


def test_compiled_instructions_are_prepared_started_and_acquired(address):
    instructions = compile(SCHEDULE, HARDWARE_CONFIG)["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)

        for slot in (QCM_SLOT, QRM_SLOT):
            assert cluster.get_sequencer_status(slot, SEQUENCER)["state"] == "STOPPED"
        acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)

    assert list(acquisitions) == ["0"]
    assert len(acquisitions["0"]["acquisition"]["bins"]["avg_cnt"]) == 1


def test_results_come_back_by_acquisition_label(address):
    instructions = compile(SCHEDULE, HARDWARE_CONFIG)["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)
        results = cluster.get_results(instructions)

    assert list(results) == ["m0"]
    result = results["m0"]
    assert result["protocol"] == "SSBIntegrationComplex"
    assert result["bin_mode"] == "average"
    assert result["repetitions"] == 1
    # The emulator measures nothing: one point, without a value.
    (point,) = result["values"]
    assert isinstance(point, complex)
    assert math.isnan(point.real) and math.isnan(point.imag)


def test_appended_and_thresholded_results_have_a_value_per_repetition(address):
    schedule = copy.deepcopy(SCHEDULE)
    schedule["operations"][2] = {
        "time": 1.2e-7,
        "name": "ThresholdedIQIntegration",
        "duration": 3e-7,
        "acq_label": "state",
        "average_segment_repetitions": False,
        "port": "q0:res",
        "clock": "q0.ro",
    }
    instructions = compile(schedule, HARDWARE_CONFIG)["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)
        result = cluster.get_results(instructions)["state"]

    assert result["protocol"] == "ThresholdedIQIntegration"
    assert result["bin_mode"] == "append"
    assert result["repetitions"] == schedule["repetitions"]
    assert len(result["values"]) == schedule["repetitions"]
    assert all(isinstance(value, float) and math.isnan(value) for value in result["values"])


def test_instructions_survive_being_saved_as_json(address):
    saved = json.dumps(compile(SCHEDULE, HARDWARE_CONFIG)["cluster0"])

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        # Slots are text in JSON; both the text and what it loads to are accepted.
        cluster.prepare(saved)
        cluster.prepare(json.loads(saved))

        config_ok = cluster.get_sequencer_status(QRM_SLOT, SEQUENCER)["status"] == "OKAY"
    assert config_ok


@pytest.mark.parametrize(
    ("change", "kind", "text"),
    [
        (lambda schedule: schedule.update(repetitions=0), "invalid_input", "repetitions"),
        (lambda schedule: schedule["operations"][0].update(port="q9:mw"), "invalid_input", "q9:mw"),
        (lambda schedule: schedule["operations"][0].update(amplitude=float("nan")), "invalid_input", "schedule"),
        (
            lambda schedule: schedule["operations"].append(
                dict(schedule["operations"][0], time=1e-8)
            ),
            "unsupported",
            "q0:mw",
        ),
    ],
)
def test_a_schedule_that_cannot_be_compiled_raises_with_its_kind(change, kind, text):
    schedule = copy.deepcopy(SCHEDULE)
    change(schedule)

    with pytest.raises(RfqontrolError) as raised:
        compile(schedule, HARDWARE_CONFIG)

    assert raised.value.kind == kind
    assert text in str(raised.value)


def test_messages_name_things_as_the_files_do():
    schedule = copy.deepcopy(SCHEDULE)
    schedule["operations"][2]["port"] = "q0:mw"
    schedule["operations"][2]["clock"] = "q0.01"

    with pytest.raises(RfqontrolError) as raised:
        compile(schedule, HARDWARE_CONFIG)

    assert "a QCM has no inputs" in str(raised.value)


@pytest.mark.parametrize("value", [None, 3, ["a"], b"{}"])
def test_what_is_neither_a_dict_nor_text_is_invalid_input(value):
    with pytest.raises(RfqontrolError) as raised:
        compile(value, HARDWARE_CONFIG)

    assert raised.value.kind == "invalid_input"
    assert "'schedule'" in str(raised.value)


def test_instructions_for_a_slot_without_a_module_are_invalid_input(address):
    instructions = compile(SCHEDULE, HARDWARE_CONFIG)["cluster0"]
    instructions["modules"][QCM_SLOT + 1] = instructions["modules"].pop(QCM_SLOT)

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        with pytest.raises(RfqontrolError) as raised:
            cluster.prepare(instructions)

    assert raised.value.kind == "invalid_input"
    assert "slot 3" in str(raised.value)


def test_what_are_not_instructions_are_invalid_input(address):
    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        for call in (cluster.prepare, cluster.start, cluster.wait_done, cluster.get_results):
            with pytest.raises(RfqontrolError) as raised:
                call({"modules": 3})

            assert raised.value.kind == "invalid_input"
            assert "'instructions'" in str(raised.value)
