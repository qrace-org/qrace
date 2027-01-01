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

import copy
import json
import math
import signal
import threading

import pytest

from helpers import as_hardware, as_timed
from qrace.control import ErrorKind, ControlError
from qrace.control.qblox import (
    AcquisitionProtocol,
    AcquisitionResult,
    BinMode,
    Cluster,
    ClusterInstructions,
    Distribution,
    HardwareConfig,
    TimedSchedule,
    compile,
    join_bits,
)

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


def build(schedule, config):
    return compile(as_timed(schedule), as_hardware(config))


def test_a_schedule_compiles_to_instructions_by_cluster_slot_and_sequencer():
    compiled = build(SCHEDULE, HARDWARE_CONFIG)

    assert list(compiled.clusters) == ["cluster0"]
    modules = compiled.clusters["cluster0"].to_dict()["modules"]
    assert sorted(modules) == [QCM_SLOT, QRM_SLOT]
    control = modules[QCM_SLOT]["sequencers"][SEQUENCER]
    assert control["settings"]["port"] == "q0:mw"
    assert control["settings"]["modulation_freq"] == 5e7
    assert "play" in control["sequence"]["program"]
    readout = modules[QRM_SLOT]["sequencers"][SEQUENCER]
    assert "acquire" in readout["sequence"]["program"]
    assert readout["settings"]["integration_length_acq"] == 300
    assert readout["acq_hardware_mapping"][0]["acq_label"] == "m0"


def test_a_port_through_a_mixer_sets_its_local_oscillator():
    pulse = {"time": 0, "name": "SquarePulse", "amplitude": 0.3, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}
    schedule = {"name": "mixed", "clocks": {"q0.01": 5.1e9}, "operations": [pulse]}
    config = {
        "hardware_description": {
            "cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {"2": {"instrument_type": "QCM"}}},
            "lo0": {"instrument_type": "LocalOscillator", "power": 20},
            "iq0": {"instrument_type": "IQMixer"},
        },
        "hardware_options": {"modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}}},
        "connectivity": {
            "graph": [["cluster0.module2.complex_output_0", "iq0.if"], ["lo0.output", "iq0.lo"], ["iq0.rf", "q0:mw"]]
        },
    }

    compiled = build(schedule, config)

    assert sorted(compiled.clusters) == ["cluster0"]
    assert compiled.generic == {"lo0.frequency": 5.05e9, "lo0.power": 20.0}
    settings = compiled.clusters["cluster0"].to_dict()["modules"][QCM_SLOT]["sequencers"][SEQUENCER]["settings"]
    assert settings["modulation_freq"] == 5e7


def test_a_mixer_that_the_module_calibrates_is_compiled_into_the_settings():
    pulse = {"time": 0, "name": "SquarePulse", "amplitude": 0.3, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"}
    schedule = {"name": "calibrated", "clocks": {"q0.01": 5.1e9}, "operations": [pulse]}
    calibrations = {"auto_lo_cal": "on_lo_freq_change", "auto_sideband_cal": "on_interm_freq_change"}
    config = {
        "hardware_description": {
            "cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {"2": {"instrument_type": "QCM_RF"}}}
        },
        "hardware_options": {
            "modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 5e7}},
            "mixer_corrections": {"q0:mw-q0.01": calibrations},
        },
        "connectivity": {"graph": [["cluster0.module2.complex_output_1", "q0:mw"]]},
    }

    module = build(schedule, config).clusters["cluster0"].to_dict()["modules"][QCM_SLOT]

    assert module["settings"]["out0_lo_freq_cal_type_default"] == "off"
    assert module["settings"]["out1_lo_freq_cal_type_default"] == "on_lo_freq_change"
    assert module["sequencers"][SEQUENCER]["settings"]["auto_sideband_cal"] == "on_interm_freq_change"


def test_text_compiles_to_what_dicts_compile_to():
    from_dicts = build(SCHEDULE, HARDWARE_CONFIG)

    assert build(json.dumps(SCHEDULE), json.dumps(HARDWARE_CONFIG)) == from_dicts
    assert build(SCHEDULE, HARDWARE_CONFIG_YAML) == from_dicts


def test_compiled_instructions_are_prepared_started_and_acquired(address):
    instructions = build(SCHEDULE, HARDWARE_CONFIG).clusters["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)

        for slot in (QCM_SLOT, QRM_SLOT):
            assert cluster.get_sequencer_status(slot, SEQUENCER).state.value == "STOPPED"
        acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)

    assert list(acquisitions) == ["0"]
    assert len(acquisitions["0"].acquisition.bins.avg_cnt) == 1


def test_instructions_armed_wait_to_be_started(address):
    instructions = build(SCHEDULE, HARDWARE_CONFIG).clusters["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.arm(instructions)
        armed = cluster.get_sequencer_status(QRM_SLOT, SEQUENCER).state.value
        cluster.start_all_sequencers()
        cluster.wait_done(instructions, timeout=TIMEOUT)
        acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)

    assert armed == "ARMED"
    assert len(acquisitions["0"].acquisition.bins.avg_cnt) == 1


def test_a_run_is_stopped_while_it_is_waited_for(address):
    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        instructions = start_run_that_waits(cluster)
        stopper = threading.Timer(0.05, cluster.stop_run)
        stopper.start()
        with pytest.raises(ControlError) as raised:
            cluster.wait_done(instructions, timeout=TIMEOUT)
        stopper.join()

        assert raised.value.kind == ErrorKind.STOPPED
        assert cluster.get_sequencer_status(QCM_SLOT, SEQUENCER).state.value == "STOPPED"
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)


def test_an_interrupt_stops_a_run_and_is_raised(address):
    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        instructions = start_run_that_waits(cluster)
        # What Ctrl-C does: the signal reaches the main thread, which waits for the run.
        interrupt = threading.Timer(0.05, signal.raise_signal, [signal.SIGINT])
        interrupt.start()
        with pytest.raises(KeyboardInterrupt):
            cluster.wait_done(instructions, timeout=TIMEOUT)
        interrupt.join()

        assert cluster.get_sequencer_status(QCM_SLOT, SEQUENCER).state.value == "STOPPED"


def test_results_come_back_by_acquisition_label(address):
    instructions = build(SCHEDULE, HARDWARE_CONFIG).clusters["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)
        results = cluster.get_results(instructions)

    assert list(results) == ["m0"]
    result = results["m0"]
    assert result.protocol.value == "SSBIntegrationComplex"
    assert result.bin_mode.value == "average"
    assert result.repetitions == 1
    # Nothing is connected to the input: one point, of silence.
    (point,) = result.values
    assert isinstance(point, complex)
    assert point == 0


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
    instructions = build(schedule, HARDWARE_CONFIG).clusters["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)
        result = cluster.get_results(instructions)["state"]

    assert result.protocol.value == "ThresholdedIQIntegration"
    assert result.bin_mode.value == "append"
    assert result.repetitions == schedule["repetitions"]
    assert len(result.values) == schedule["repetitions"]
    assert all(isinstance(value, float) and value == 0.0 for value in result.values)


COUNT_SCHEDULE = {
    "name": "counts",
    "repetitions": 4,
    "clocks": {"q0.ro": 3e7},
    "operations": [
        {"time": 0, "name": "TriggerCount", "duration": 1e-6, "acq_label": "all", "port": "q0:opt", "clock": "q0.ro"},
        {
            "time": 2e-6,
            "name": "ThresholdedTriggerCount",
            "duration": 1e-6,
            "acq_label": "few",
            "threshold": 3,
            "feedback_trigger_condition": "less_than",
            "average_segment_repetitions": False,
            "port": "q0:opt",
            "clock": "q0.ro",
        },
        {
            "time": 0,
            "name": "TriggerCountDistribution",
            "duration": 1e-6,
            "acq_label": "spread",
            "port": "q1:opt",
            "clock": "digital",
        },
    ],
}
COUNT_CONFIG = {
    "hardware_description": {
        "cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {"4": {"instrument_type": "QRM"}}}
    },
    "hardware_options": {"sequencer_options": {"q0:opt-q0.ro": {"ttl_acq_threshold": 0.4}}},
    "connectivity": {
        "graph": [["cluster0.module4.real_input_1", "q0:opt"], ["cluster0.module4.real_input_0", "q1:opt"]]
    },
}


def test_counts_of_triggers_are_compiled_for_the_real_input_of_their_port():
    sequencers = build(COUNT_SCHEDULE, COUNT_CONFIG).clusters["cluster0"].to_dict()["modules"][QRM_SLOT]["sequencers"]

    counting, spreading = sequencers[0], sequencers[1]
    settings = counting["settings"]
    assert settings["ttl_acq_input_select"] == 1
    assert settings["ttl_acq_threshold"] == 0.4
    assert settings["ttl_acq_auto_bin_incr_en"] is False
    assert settings["integration_length_acq"] is None
    lines = [line.strip() for line in counting["sequence"]["program"].splitlines()]
    assert "acquire_ttl 0,R0,1,996 # Enable TTL acquisition of acq_label:all, store in bin:R0" in lines
    assert "acquire_ttl 0,R0,0,4 # Disable TTL acquisition of acq_label:all, store in bin:R0" in lines
    all_, few = counting["acq_hardware_mapping"]
    assert (all_["protocol"], all_["bin_mode"]) == ("TriggerCount", "average")
    assert "count_threshold" not in all_
    assert (few["protocol"], few["bin_mode"]) == ("ThresholdedTriggerCount", "append")
    assert few["count_threshold"] == {"threshold": 3, "condition": "less_than"}
    assert spreading["settings"]["ttl_acq_auto_bin_incr_en"] is True
    assert spreading["settings"]["ttl_acq_input_select"] == 0
    assert spreading["sequence"]["acquisitions"] == {"0": {"num_bins": 4096, "index": 0}}
    (spread,) = spreading["acq_hardware_mapping"]
    assert (spread["protocol"], spread["bin_mode"]) == ("TriggerCount", "distribution")


def test_counts_come_back_as_numbers_and_a_distribution_as_counts_and_occurrences(address):
    instructions = build(COUNT_SCHEDULE, COUNT_CONFIG).clusters["cluster0"]

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)
        results = cluster.get_results(instructions)
        ttl = cluster.get_sequencer_config(QRM_SLOT, SEQUENCER)["acq"][0]["ttl"]

    assert ttl == {"auto_bin_incr_en": False, "in": 1, "threshold": 0.4}
    assert sorted(results) == ["all", "few", "spread"]
    # The emulator counts no triggers.
    assert results["all"].protocol == AcquisitionProtocol.TRIGGER_COUNT
    assert results["all"].values == (0.0,)
    # Fewer than 3 in each of 4 repetitions.
    assert results["few"].repetitions == 4
    assert results["few"].values == (1.0, 1.0, 1.0, 1.0)
    assert results["spread"].bin_mode == BinMode.DISTRIBUTION
    assert results["spread"].values == Distribution(counts=(), occurrences=())
    # Only bits are joined, but results of every kind are read.
    with pytest.raises(ControlError, match="'all' is not a bit"):
        join_bits(results, "all")
    with pytest.raises(ControlError, match="'spread' is not a bit"):
        join_bits(results, "spread")


def test_a_marker_pulse_sets_the_marker_of_its_digital_output(address):
    schedule = {
        "name": "markers",
        "repetitions": 2,
        "operations": [
            {"time": 0, "name": "MarkerPulse", "duration": 1e-6, "port": "q0:switch"},
            {"time": 1e-6, "name": "MarkerPulse", "duration": 2e-8, "port": "q0:switch"},
        ],
    }
    config = copy.deepcopy(HARDWARE_CONFIG)
    config["connectivity"]["graph"] = [["cluster0.module2.digital_output_1", "q0:switch"]]
    instructions = build(schedule, config).clusters["cluster0"]

    sequencer = instructions.to_dict()["modules"][QCM_SLOT]["sequencers"][SEQUENCER]
    assert sequencer["settings"]["channel_name"] == "digital_output_1"
    assert sequencer["settings"]["nco_en"] is False
    lines = [line.split("#")[0].strip() for line in sequencer["sequence"]["program"].splitlines()]
    markers = [line for line in lines if line.startswith(("set_mrk", "upd_param"))]
    # The marker goes low as the schedule ends, which the start of the next repetition does.
    assert markers[2:] == [
        "upd_param 4",
        "set_mrk 2",
        "upd_param 1000",
        "set_mrk 0",
        "set_mrk 2",
        "upd_param 20",
        "set_mrk 0",
    ]
    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, timeout=TIMEOUT)
        # The marker is the program's: no output plays the sequencer.
        assert cluster.get_channel_map(QCM_SLOT, SEQUENCER) == ((), ())

    config["connectivity"]["graph"] = [["cluster0.module2.complex_output_0", "q0:switch"]]
    with pytest.raises(ControlError, match="a MarkerPulse is for a port on a digital output") as raised:
        build(schedule, config)
    assert raised.value.kind == ErrorKind.INVALID_INPUT


def start_run_that_waits(cluster):
    """Starts a run that goes on until the sequencer that it synchronizes with, which is not started."""
    instructions = build(SCHEDULE, HARDWARE_CONFIG).clusters["cluster0"]
    cluster.prepare(instructions)
    cluster.arm(instructions)
    cluster.start_sequencer(QCM_SLOT, SEQUENCER)
    return instructions


def get_bit(values, repetitions):
    return AcquisitionResult(
        protocol=AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION,
        bin_mode=BinMode.APPEND,
        repetitions=repetitions,
        values=values,
    )


def test_the_bits_of_a_register_are_one_number_for_each_repetition():
    results = {
        "c[0]": get_bit((1.0, 0.0, 1.0), 3),
        "c[2]": get_bit((0.0, 1.0, 1.0,), 3),
        "c[63]": get_bit((0.0, 0.0, 1.0,), 3),
        # Measured into twice in each repetition: the last is what the bit ends as.
        "twice": get_bit((0.0, 1.0, 1.0, 0.0, 1.0, 1.0,), 3),
        "d": get_bit((1.0, math.nan, 1.0,), 3),
        "iq": AcquisitionResult(
            protocol=AcquisitionProtocol.SSB_INTEGRATION_COMPLEX,
            bin_mode=BinMode.AVERAGE,
            repetitions=1,
            values=(0.5 + 0.25j,),
        ),
    }

    assert join_bits(results, "c") == [1, 4, 2**63 + 5]
    assert join_bits(results, "twice") == [1, 0, 1]
    for register, message in [
        ("d", "invalid input: 'd' is nan in repetition 1, not 0 or 1: was it acquired?"),
        (
            "iq",
            "invalid input: 'iq' is not a bit: it is measured with the protocol "
            "SSBIntegrationComplex, not with ThresholdedIQIntegration",
        ),
        (
            "e",
            "invalid input: the results have no bit of 'e': a bit is the result 'e' or "
            "'e[0]', 'e[1]' and so on",
        ),
    ]:
        with pytest.raises(ControlError) as raised:
            join_bits(results, register)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
        assert str(raised.value).lower() == message.lower()


def test_what_is_not_results_is_not_joined():
    with pytest.raises(TypeError, match="'results' must be a mapping, not list"):
        join_bits([], "c")
    with pytest.raises(TypeError):
        join_bits({}, 1)
    with pytest.raises(TypeError, match="'results'\\['c'\\] must be AcquisitionResult, not dict"):
        join_bits({"c": {"protocol": "ThresholdedIQIntegration"}}, "c")


@pytest.mark.parametrize(
    "change",
    [
        {"values": "10"},
        {"values": (1, "x")},
        {"repetitions": 1.5},
        {"repetitions": True},
        {"bin_mode": "sum"},
        {"protocol": 3},
        {"protocol": "ThresholdedIQIntegration"},
    ],
)
def test_results_of_the_wrong_types_never_exist(change):
    fields = {
        "protocol": AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION,
        "bin_mode": BinMode.APPEND,
        "repetitions": 1,
        "values": (1.0,),
    }

    with pytest.raises(TypeError):
        AcquisitionResult(**(fields | change))


def test_instructions_survive_being_saved_as_json(address):
    instructions = build(SCHEDULE, HARDWARE_CONFIG).clusters["cluster0"]
    saved = json.dumps(instructions.to_dict())

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        # Slots are text in JSON; both the text and what it loads to are accepted.
        cluster.prepare(ClusterInstructions.from_json(saved))
        cluster.prepare(ClusterInstructions.from_dict(json.loads(saved)))
        cluster.prepare(ClusterInstructions.from_dict(instructions.to_dict()))

        config_ok = cluster.get_sequencer_status(QRM_SLOT, SEQUENCER).status.value == "OKAY"
    assert config_ok


@pytest.mark.parametrize(
    ("change", "kind", "text"),
    [
        (lambda schedule: schedule.update(repetitions=0), ErrorKind.INVALID_INPUT, "repetitions"),
        (lambda schedule: schedule["operations"][0].update(port="q9:mw"), ErrorKind.INVALID_INPUT, "q9:mw"),
        (lambda schedule: schedule["operations"][0].update(amplitude=float("nan")), ErrorKind.INVALID_INPUT, "TimedSchedule"),
        (
            lambda schedule: schedule["operations"].append(
                {
                    "time": 1e-5,
                    "name": "NumericalPulse",
                    "samples": [0, 0.5, 0],
                    "t_samples": [0, 1e-8, 2e-8],
                    "interpolation": "cubic",
                    "port": "q0:mw",
                    "clock": "q0.01",
                }
            ),
            ErrorKind.INVALID_INPUT,
            "4 samples or more",
        ),
    ],
)
def test_a_schedule_that_cannot_be_compiled_raises_with_its_kind(change, kind, text):
    schedule = copy.deepcopy(SCHEDULE)
    change(schedule)

    with pytest.raises(ControlError) as raised:
        build(schedule, HARDWARE_CONFIG)

    assert raised.value.kind == kind
    assert text in str(raised.value)


def test_messages_name_things_as_the_files_do():
    schedule = copy.deepcopy(SCHEDULE)
    schedule["operations"][2]["port"] = "q0:mw"
    schedule["operations"][2]["clock"] = "q0.01"

    with pytest.raises(ControlError) as raised:
        build(schedule, HARDWARE_CONFIG)

    assert "a QCM has no inputs" in str(raised.value)


@pytest.mark.parametrize("value", [None, 3, ["a"], b"{}", "{}", SCHEDULE])
def test_what_is_not_a_timed_schedule_or_a_hardware_config_is_a_type_error(value):
    with pytest.raises(TypeError):
        compile(value, as_hardware(HARDWARE_CONFIG))
    with pytest.raises(TypeError):
        compile(as_timed(SCHEDULE), value)


def test_instructions_for_a_slot_without_a_module_are_invalid_input(address):
    data = build(SCHEDULE, HARDWARE_CONFIG).clusters["cluster0"].to_dict()
    data["modules"][QCM_SLOT + 1] = data["modules"].pop(QCM_SLOT)
    instructions = ClusterInstructions.from_dict(data)

    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        with pytest.raises(ControlError) as raised:
            cluster.prepare(instructions)

    assert raised.value.kind == ErrorKind.INVALID_INPUT
    assert "slot 3" in str(raised.value)


def test_what_are_not_instructions_are_never_made_and_never_run(address):
    with pytest.raises(ControlError, match="not a cluster's instructions") as raised:
        ClusterInstructions.from_dict({"modules": 3})
    assert raised.value.kind == ErrorKind.INVALID_INPUT
    with Cluster.connect(address, timeout=TIMEOUT) as cluster:
        for call in (cluster.prepare, cluster.start, cluster.wait_done, cluster.get_results):
            with pytest.raises(TypeError):
                call({"modules": 3})
