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

"""Tests of running on a QTM, which sets digital outputs and times triggers on digital inputs."""

import math

import pytest

from rfqontrol import ErrorKind, RfqontrolError
from helpers import as_hardware, as_timed
from rfqontrol.qblox import Cluster, ClusterInstructions, compile

TIMEOUT = 5.0
QRM_SLOT = 4
QTM_SLOT = 5
INPUT_CHANNEL = 4
MODULES = ("--module", "2=qcm", "--module", "4=qrm", "--module", "5=qtm")
HARDWARE = {
    "hardware_description": {
        "cluster0": {
            "instrument_type": "Cluster",
            "ref": "internal",
            "modules": {"5": {"instrument_type": "QTM"}},
        }
    },
    "hardware_options": {"digitization_thresholds": {"qe0:in-digital": {"analog_threshold": 0.5}}},
    "connectivity": {
        "graph": [
            ["cluster0.module5.digital_output_0", "qe0:switch"],
            ["cluster0.module5.digital_input_4", "qe0:in"],
            ["cluster0.module5.digital_input_6", "qe0:ref"],
        ]
    },
}


def get_schedule(*operations: dict) -> dict:
    return {"name": "timed", "repetitions": 2, "operations": list(operations)}


def build(schedule: dict, hardware: dict):
    return compile(as_timed(schedule), as_hardware(hardware))


def run(cluster: Cluster, instructions: ClusterInstructions):
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions, TIMEOUT)
    return cluster.get_results(instructions)


def test_a_schedule_for_a_qtm_is_compiled_for_its_channels():
    schedule = get_schedule(
        {"time": 0, "name": "MarkerPulse", "duration": 1e-7, "port": "qe0:switch"},
        {"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
         "time_source": "last", "time_ref": "end"},
    )

    module = build(schedule, HARDWARE).clusters["cluster0"].to_dict()["modules"][QTM_SLOT]

    assert module["instrument_type"] == "QTM"
    assert sorted(module["sequencers"]) == [0, INPUT_CHANNEL]
    assert "set_digital 1,1,0" in module["sequencers"][0]["sequence"]["program"]
    timetag = module["sequencers"][INPUT_CHANNEL]["settings"]["timetag"]
    assert timetag["analog_threshold"] == 0.5
    assert (timetag["time_source"], timetag["time_ref"]) == ("last", "end")


def test_times_and_counts_come_back(start_emulator):
    schedule = get_schedule(
        {"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival",
         "average_segment_repetitions": False},
        {"time": 0, "name": "TriggerCount", "duration": 1e-6, "port": "qe0:ref", "clock": "digital",
         "acq_label": "clicks"},
    )
    instructions = build(schedule, HARDWARE).clusters["cluster0"]

    with Cluster.connect(start_emulator(*MODULES), TIMEOUT) as cluster:
        results = run(cluster, instructions)
        config = cluster.get_io_channel_config(QTM_SLOT, INPUT_CHANNEL)

    # The emulator acquires nothing: a time for each repetition, without a value.
    assert results["arrival"].protocol.value == "Timetag"
    assert results["arrival"].repetitions == 2
    assert len(results["arrival"].values) == 2
    assert all(math.isnan(time) for time in results["arrival"].values)
    assert results["clicks"].protocol.value == "TriggerCount"
    assert len(results["clicks"].values) == 1
    assert config["out_mode"] == "disabled"
    assert config["in_threshold_primary"] == 0.5


def test_a_trace_of_times_is_a_list_for_each_window(start_emulator):
    schedule = get_schedule(
        {"time": 0, "name": "TimetagTrace", "duration": 1e-6, "port": "qe0:in", "acq_label": "trace"},
    )
    instructions = build(schedule, HARDWARE).clusters["cluster0"]

    with Cluster.connect(start_emulator(*MODULES), TIMEOUT) as cluster:
        results = run(cluster, instructions)
        config = cluster.get_io_channel_config(QTM_SLOT, INPUT_CHANNEL)

    assert results["trace"].protocol.value == "TimetagTrace"
    assert results["trace"].values == ((), ())
    assert config["scope_mode"] == "timetags-windowed"


def test_a_channel_of_a_qtm_is_read_and_updated(start_emulator):
    with Cluster.connect(start_emulator(*MODULES), TIMEOUT) as cluster:
        cluster.update_io_channel_config(QTM_SLOT, 0, {"out_mode": "high"})

        assert cluster.get_io_channel_config(QTM_SLOT, 0)["out_mode"] == "high"
        assert cluster.get_io_channel_config(QTM_SLOT, 1)["out_mode"] == "disabled"
        assert cluster.get_io_channel_scope_data(QTM_SLOT, 0) == []
        with pytest.raises(RfqontrolError, match="no setting 'no_such'") as raised:
            cluster.update_io_channel_config(QTM_SLOT, 0, {"no_such": 1})
        assert raised.value.kind == ErrorKind.INVALID_INPUT
        with pytest.raises(RfqontrolError, match="those of a QTM") as raised:
            cluster.get_io_channel_config(QRM_SLOT, 0)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
        with pytest.raises(RfqontrolError) as raised:
            cluster.get_io_channel_scope_data(QTM_SLOT, -1)
        assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_what_needs_a_qtm_is_refused_on_another_module():
    hardware = {
        "hardware_description": {
            "cluster0": {
                "instrument_type": "Cluster",
                "ref": "internal",
                "modules": {"4": {"instrument_type": "QRM"}},
            }
        },
        "hardware_options": {},
        "connectivity": {"graph": [["cluster0.module4.real_input_0", "qe0:in"]]},
    }
    schedule = get_schedule(
        {"time": 0, "name": "Timetag", "duration": 1e-6, "port": "qe0:in", "acq_label": "arrival"},
    )

    with pytest.raises(RfqontrolError, match="needs a QTM") as raised:
        build(schedule, hardware)

    assert raised.value.kind == ErrorKind.INVALID_INPUT
