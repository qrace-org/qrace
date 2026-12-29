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

"""The driver of `qblox-instruments` against the emulator.

Skipped where `qblox-instruments` is not installed: it is no dependency of qrace-control. The
emulator takes the ports 25002, 25004 and 25006 of the local machine, which have to be free.
"""

import inspect
from collections.abc import Callable, Iterator

import pytest

qblox_instruments = pytest.importorskip("qblox_instruments")

QCM_SLOT = 2
QRM_SLOT = 4
QTM_SLOT = 6
TIMEOUT_MINUTES = 1
SEQUENCE = {
    # Plays a block on the output that the cable takes to the input, and acquires it.
    "program": """
        play      0, 0, 4
        acquire   0, 0, 1000
        stop
    """,
    "waveforms": {"block": {"data": [0.5] * 1000, "index": 0}},
    "weights": {},
    "acquisitions": {"single": {"num_bins": 1, "index": 0}},
}


def get_sequence(program: str) -> dict:
    """A sequence of a program that plays and acquires nothing."""
    return {"program": program, "waveforms": {}, "weights": {}, "acquisitions": {}}


@pytest.fixture
def cluster(start_emulator: Callable[..., str]) -> Iterator["qblox_instruments.Cluster"]:
    """A driver connected to an emulated cluster with a cable from its QRM back to itself."""
    address = start_emulator(
        "--module-ports",
        *("--cable", f"{QRM_SLOT}.0={QRM_SLOT}.0"),
        *("--cable", f"{QRM_SLOT}.1={QRM_SLOT}.1"),
    )
    cluster = connect(address)
    yield cluster
    cluster.close()


def connect(address: str) -> "qblox_instruments.Cluster":
    """A driver connected to the emulated cluster at `address`."""
    host, port = address.rsplit(":", 1)
    # Newer versions of the driver take `ports`, and warn about `port`.
    parameters = inspect.signature(qblox_instruments.Cluster.__init__).parameters
    where = {"ports" if "ports" in parameters else "port": int(port)}
    return qblox_instruments.Cluster("emulated", host, **where)


@pytest.fixture
def timetag_cluster(
    start_emulator: Callable[..., str],
) -> Iterator["qblox_instruments.Cluster"]:
    """A driver connected to an emulated cluster of one QTM."""
    cluster = connect(start_emulator("--module-ports", "--module", f"{QTM_SLOT}=qtm"))
    yield cluster
    cluster.close()


def test_it_reads_the_identity_and_the_modules(cluster) -> None:
    assert cluster.get_idn()["manufacturer"] == "qblox"
    modules = cluster.get_connected_modules()
    assert sorted(modules) == [QCM_SLOT, QRM_SLOT]
    assert modules[QCM_SLOT].is_qcm_type and modules[QRM_SLOT].is_qrm_type


def test_it_sets_and_reads_a_sequencer_parameter(cluster) -> None:
    for slot in (QCM_SLOT, QRM_SLOT):
        sequencer = cluster.get_connected_modules()[slot].sequencer1
        sequencer.nco_freq(50e6)
        sequencer.gain_awg_path0(0.25)
        assert sequencer.nco_freq() == 50e6
        assert sequencer.gain_awg_path0() == 0.25
    assert cluster.get_num_system_error() == 0


def test_it_runs_a_sequence_and_reads_the_acquisition(cluster) -> None:
    module = cluster.get_connected_modules()[QRM_SLOT]
    sequencer = module.sequencer0
    sequencer.integration_length_acq(1000)
    # A sequencer of a QRM is connected already, and the driver refuses to connect it twice.
    module.disconnect_outputs()
    module.disconnect_inputs()
    sequencer.connect_sequencer("io0_1")
    sequencer.sync_en(False)
    sequencer.sequence(SEQUENCE)
    assert module.get_assembler_status()

    module.arm_sequencer(0)
    module.start_sequencer(0)
    status = module.get_sequencer_status(0, timeout=TIMEOUT_MINUTES)
    assert status.state.name == "STOPPED", status
    assert module.get_acquisition_status(0, timeout=TIMEOUT_MINUTES)

    acquisition = module.get_acquisitions(0)["single"]["acquisition"]
    path0 = acquisition["bins"]["integration"]["path0"][0]
    assert path0 == pytest.approx(500, rel=0.05)
    assert acquisition["bins"]["avg_cnt"] == [1]


def test_it_reads_back_the_waveforms_and_clears_the_flags(cluster) -> None:
    module = cluster.get_connected_modules()[QRM_SLOT]
    sequencer = module.sequencer0
    sequencer.sync_en(False)
    sequencer.sequence(SEQUENCE)
    waveform = module.get_waveforms(0)["block"]
    assert waveform["index"] == 0 and list(waveform["data"]) == [0.5] * 1000
    assert module.get_weights(0) == {}

    module.arm_sequencer(0)
    module.start_sequencer(0)
    assert sequencer.get_sequencer_status(timeout=TIMEOUT_MINUTES).info_flags
    sequencer.clear_sequencer_flags()
    status = sequencer.get_sequencer_status()
    assert status.state.name == "STOPPED" and not status.info_flags


def assert_no_errors(cluster) -> None:
    """The queue of the cluster's port and that of each module are empty."""
    assert cluster.get_num_system_error() == 0
    for slot in cluster.get_connected_modules():
        cluster._run_in_loop(cluster.check_slot_error_queue_async(slot))


def test_a_snapshot_leaves_no_errors(cluster) -> None:
    snapshot = cluster.snapshot(update=True)

    assert snapshot["parameters"]["led_brightness"]["value"] == "high"
    assert_no_errors(cluster)


def test_it_keeps_the_settings_it_does_not_play(cluster) -> None:
    assert cluster.led_brightness() == "high"
    cluster.led_brightness("low")
    cluster.ext_trigger_input_delay(78)
    cluster.ext_trigger_input_trigger_en(True)
    cluster.ext_trigger_input_trigger_address(3)
    qcm = cluster.get_connected_modules()[QCM_SLOT]
    qcm.out1_exp0_amplitude(0.5)
    qcm.out1_fir_config("bypassed")

    assert cluster.led_brightness() == "low"
    assert cluster.ext_trigger_input_delay() == 78
    assert cluster.ext_trigger_input_trigger_en()
    assert cluster.ext_trigger_input_trigger_address() == 3
    assert qcm.out1_exp0_amplitude() == 0.5
    assert qcm.out1_fir_config() == "bypassed"
    assert qcm.out0_exp0_amplitude() == 0.0
    assert_no_errors(cluster)


def test_a_snapshot_of_a_qtm_reads_every_parameter(
    timetag_cluster, caplog: pytest.LogCaptureFixture
) -> None:
    snapshot = timetag_cluster.snapshot(update=True)

    # The driver only logs a parameter it could not read.
    assert "Could not update parameter" not in caplog.text
    module = snapshot["submodules"][f"module{QTM_SLOT}"]["submodules"]
    assert module["io_channel7"]["parameters"]["mode"]["value"] == "input"
    assert module["quad1"]["parameters"]["timetag_oversampling"]["value"] == "disabled"
    assert_no_errors(timetag_cluster)


def test_it_keeps_the_settings_of_a_qtm(timetag_cluster) -> None:
    module = timetag_cluster.get_connected_modules()[QTM_SLOT]
    channel, quad = module.io_channel3, module.quad1
    settings = {
        channel.mode: "force_on",
        channel.analog_threshold: 0.5,
        channel.binned_acq_time_source: "last",
        channel.binned_acq_time_ref: "end",
        channel.binned_acq_count_source: "combined",
        channel.binned_acq_on_invalid_count: "discard",
        channel.binned_acq_threshold_source: "thresh1",
        channel.forward_trigger_en: True,
        channel.forward_trigger_mode: "rising",
        channel.forward_trigger_address: 5,
        channel.scope_trigger_mode: "external",
        channel.scope_mode: "timetags",
        channel.thresholded_acq_trigger_en: True,
        channel.thresholded_acq_trigger_address_high: 2,
        quad.timetag_oversampling: "x4",
        quad.input_fan_out: False,
        module.sequencer3.sync_en: True,
    }
    for parameter, value in settings.items():
        parameter(value)

    assert {parameter: parameter() for parameter in settings} == settings
    # Nothing drives the input, and no other channel or quad has changed.
    assert not channel.is_above_threshold()
    assert module.io_channel2.mode() == "input"
    assert module.quad0.input_fan_out()
    assert_no_errors(timetag_cluster)


def test_it_arms_and_starts_every_module_at_once(cluster) -> None:
    for module in cluster.get_connected_modules().values():
        module.sequencer0.sync_en(False)
        module.sequencer0.sequence(get_sequence("stop"))
    cluster.arm_sequencer()
    cluster.start_sequencer()
    for slot in (QCM_SLOT, QRM_SLOT):
        status = cluster.get_sequencer_status(slot, 0, timeout=TIMEOUT_MINUTES)
        assert status.state.name == "STOPPED", status
    cluster.stop_sequencer()


def test_a_refused_program_is_an_error_of_its_module(cluster) -> None:
    module = cluster.get_connected_modules()[QCM_SLOT]
    module.sequencer0.sequence(get_sequence("fly"))
    assert not module.get_assembler_status()
    assert "instruction 'fly' not found" in module.get_assembler_log()
    # The error waits in the queue of the module, which the driver reads as it arms.
    with pytest.raises(RuntimeError, match="Assembly failed"):
        module.arm_sequencer()
