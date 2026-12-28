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

"""A cluster as a Python caller sees it, against the emulator."""

import math
import threading

import pytest

from rfqontrol import ErrorKind, RfqontrolError
from rfqontrol.qblox import (
    AcquisitionSpec,
    Cluster,
    Module,
    ModuleParameter,
    ScopePath,
    ScpiVersion,
    Sequence,
    SequencerState,
    SequencerStatuses,
    Waveform,
)

TIMEOUT = 5.0
QCM_SLOT = 2
QRM_SLOT = 4
EMPTY_SLOT = 7
SEQUENCER = 0
BIN_COUNT = 10
ACQUIRING_SEQUENCE = Sequence(
    program="""
              move    0, R0     # bin
              move    10, R1    # bins left
              move    0, R2     # weight
        shot: play    0, 0, 4
              acquire_weighed 0, R0, R2, R2, 100
              add     R0, 1, R0
              wait    1000
              loop    R1, @shot
              stop
    """,
    waveforms={"block": Waveform(data=(0.5,) * 4, index=0)},
    weights={"flat": Waveform(data=(1.0,) * 4, index=0)},
    acquisitions={
        "averaged": AcquisitionSpec(num_bins=BIN_COUNT, index=0),
        "single": AcquisitionSpec(num_bins=1, index=1),
    },
)


def test_connecting_identifies_the_cluster_and_its_modules(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        identity = cluster.get_identity()
        modules = cluster.get_modules()

    assert identity.manufacturer == "Qblox"
    assert identity.model == "Cluster MM"
    assert identity.scpi_version == ScpiVersion(major=1, minor=2)
    assert identity.firmware_version
    assert modules[QCM_SLOT] == Module(slot=QCM_SLOT, model="cluster_qcm", is_rf=False)
    assert modules[QRM_SLOT].model == "cluster_qrm"
    assert EMPTY_SLOT not in modules


def test_a_sequence_runs_and_its_acquisitions_come_back(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.upload_sequence(QRM_SLOT, SEQUENCER, ACQUIRING_SEQUENCE)
        cluster.arm_sequencer(QRM_SLOT, SEQUENCER)
        armed = cluster.get_sequencer_status(QRM_SLOT, SEQUENCER)
        cluster.start_sequencer(QRM_SLOT, SEQUENCER)
        stopped = cluster.wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        acquisitions = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)
        cluster.stop_sequencer(QRM_SLOT, SEQUENCER)
        cluster.check_error_queue()

    assert (armed.state, armed.status) == (SequencerState.ARMED, SequencerStatuses.OKAY)
    assert (stopped.state, stopped.status) == (SequencerState.STOPPED, SequencerStatuses.OKAY)
    assert stopped.err_flags == ()
    assert sorted(acquisitions) == ["averaged", "single"]
    bins = acquisitions["averaged"].acquisition.bins
    assert len(bins.integration.path0) == BIN_COUNT
    assert len(bins.integration.path1) == BIN_COUNT
    assert len(bins.threshold) == BIN_COUNT
    # Nothing is connected to the input: each bin holds one acquisition of silence.
    assert bins.avg_cnt == (1,) * BIN_COUNT
    assert bins.integration.path0[0] == 0.0
    # Nothing was acquired into the other, and an empty bin must not read as a measured zero.
    assert math.isnan(acquisitions["single"].acquisition.bins.integration.path0[0])
    assert acquisitions["single"].index == 1
    assert acquisitions["single"].acquisition.scope.path0 == ScopePath(
        data=(), is_out_of_range=False, avg_cnt=0
    )


def test_every_sequencer_is_started_and_stopped_and_a_scope_kept(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.upload_sequence(QRM_SLOT, SEQUENCER, ACQUIRING_SEQUENCE)
        cluster.arm_sequencer(QRM_SLOT, SEQUENCER)
        cluster.start_all_sequencers()
        cluster.wait_for_sequencer(QRM_SLOT, SEQUENCER, TIMEOUT)
        cluster.store_scope_acquisition(QRM_SLOT, SEQUENCER, "single")
        stored = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)
        cluster.delete_acquisition_data(QRM_SLOT, SEQUENCER)
        deleted = cluster.get_acquisitions(QRM_SLOT, SEQUENCER)
        cluster.arm_sequencer(QRM_SLOT, SEQUENCER)
        cluster.stop_all_sequencers()
        stopped = cluster.get_sequencer_status(QRM_SLOT, SEQUENCER)
        cluster.check_error_queue()

    assert len(stored["single"].acquisition.scope.path0.data) == 16384
    assert deleted["averaged"].acquisition.bins.avg_cnt == (0,) * BIN_COUNT
    assert stopped.state == SequencerState.STOPPED


def test_a_sequence_needs_only_a_program(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.upload_sequence(QCM_SLOT, SEQUENCER, Sequence(program="wait 100\nstop"))


def test_a_program_that_does_not_assemble_is_an_instrument_error(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        with pytest.raises(RfqontrolError, match="fly") as raised:
            cluster.upload_sequence(QCM_SLOT, SEQUENCER, Sequence(program="fly R0\nstop"))

        assert raised.value.kind == ErrorKind.INSTRUMENT
        cluster.check_error_queue()


@pytest.mark.parametrize(
    "fields",
    [
        pytest.param({}, id="no program"),
        pytest.param({"program": 3}, id="program is not text"),
        pytest.param({"program": "stop", "waveforms": {"a": {"data": "x"}}}, id="not a waveform"),
        pytest.param({"program": "stop", "bogus": 1}, id="no such attribute"),
    ],
)
def test_something_that_is_no_sequence_never_exists(fields):
    with pytest.raises(TypeError):
        Sequence(**fields)
    with pytest.raises(TypeError):
        Waveform(data=("x",))
    with pytest.raises(TypeError):
        Waveform(data=1.0)


@pytest.mark.parametrize(
    "make",
    [
        pytest.param(lambda: Sequence(program="stop\u00e9"), id="program is not ascii"),
        pytest.param(lambda: Waveform(data=(2.0,)), id="sample too large"),
        pytest.param(lambda: Waveform(data=(math.nan,)), id="sample is nan"),
        pytest.param(lambda: Waveform(data=(0.5,), index=-1), id="negative index"),
        pytest.param(lambda: AcquisitionSpec(num_bins=-1), id="negative bins"),
        pytest.param(
            lambda: Sequence(program="stop", acquisitions={'a"b': AcquisitionSpec(num_bins=1)}),
            id="bad name",
        ),
        pytest.param(
            lambda: Sequence(program="stop", weights={"": Waveform(data=(0.5,))}), id="no name"
        ),
        pytest.param(lambda: Sequence.from_dict({"program": "stop", "bogus": 1}), id="read, unknown"),
        pytest.param(
            lambda: Sequence.from_dict({"program": "stop", "waveforms": {"a": {"data": [2.0]}}}),
            id="read, sample too large",
        ),
        pytest.param(lambda: Sequence.from_json('{"program": 3}'), id="read, not text"),
    ],
)
def test_a_sequence_out_of_range_is_refused_where_it_is_made(make):
    with pytest.raises(RfqontrolError) as raised:
        make()

    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_a_sequence_file_is_read(tmp_path):
    path = tmp_path / "sequence.json"
    path.write_text(
        '{"program": "stop", "waveforms": {"a": {"data": [0.5, -0.5], "index": 0}},'
        ' "weights": {}, "acquisitions": {"m": {"num_bins": 2, "index": 0}}}'
    )

    sequence = Sequence.from_file(path)

    assert sequence == Sequence(
        program="stop",
        waveforms={"a": Waveform(data=[0.5, -0.5], index=0)},
        acquisitions={"m": AcquisitionSpec(num_bins=2, index=0)},
    )
    assert Sequence.from_dict(sequence.to_dict()) == sequence


def test_something_that_is_no_sequence_is_not_uploaded(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        for sequence in ({"program": "stop"}, "stop", None):
            with pytest.raises(TypeError):
                cluster.upload_sequence(QCM_SLOT, SEQUENCER, sequence)


def test_a_slot_without_a_module_is_invalid_input(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        with pytest.raises(RfqontrolError, match="slot 7") as raised:
            cluster.arm_sequencer(EMPTY_SLOT, SEQUENCER)

    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_acquiring_on_a_module_that_only_plays_is_invalid_input(address):
    with Cluster.connect(address, TIMEOUT) as cluster:
        with pytest.raises(RfqontrolError) as raised:
            cluster.get_acquisitions(QCM_SLOT, SEQUENCER)

    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_nothing_listening_is_a_connection_error():
    with pytest.raises(RfqontrolError) as raised:
        Cluster.connect("127.0.0.1:1", TIMEOUT)

    assert raised.value.kind == ErrorKind.CONNECTION
    assert str(raised.value).startswith("connection error: ")


def test_another_manufacturers_instrument_is_unsupported(start_emulator):
    address = start_emulator("--idn", "Acme,Cluster MM,1,swVersion=1.0.0")

    with pytest.raises(RfqontrolError, match="Acme") as raised:
        Cluster.connect(address, TIMEOUT)

    assert raised.value.kind == ErrorKind.UNSUPPORTED


@pytest.mark.parametrize("timeout", [-1.0, math.nan, math.inf])
def test_a_timeout_that_is_no_duration_is_invalid_input(address, timeout):
    with pytest.raises(RfqontrolError) as raised:
        Cluster.connect(address, timeout)

    assert raised.value.kind == ErrorKind.INVALID_INPUT


@pytest.mark.parametrize(("slot", "sequencer", "name"), [(-1, 0, "slot"), (2, -1, "sequencer")])
def test_a_negative_slot_or_sequencer_is_invalid_input(address, slot, sequencer, name):
    with Cluster.connect(address, TIMEOUT) as cluster:
        with pytest.raises(RfqontrolError, match=name) as raised:
            cluster.arm_sequencer(slot, sequencer)

    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_a_closed_cluster_refuses_calls(address):
    cluster = Cluster.connect(address, TIMEOUT)

    cluster.close()
    cluster.close()

    with pytest.raises(RfqontrolError, match="closed") as raised:
        cluster.get_identity()
    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_threads_may_share_a_cluster(address):
    failures: list[BaseException] = []

    def work(cluster: Cluster, sequencer: int) -> None:
        try:
            for _ in range(20):
                assert cluster.get_sequencer_status(QCM_SLOT, sequencer).state == SequencerState.IDLE
        except BaseException as error:  # noqa: BLE001 - reported by the test thread below
            failures.append(error)

    with Cluster.connect(address, TIMEOUT) as cluster:
        threads = [threading.Thread(target=work, args=(cluster, index % 6)) for index in range(8)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()

    assert failures == []


def test_a_sequencer_configuration_is_updated_in_part(address):
    with Cluster.connect(address) as cluster:
        before = cluster.get_sequencer_config(2, 0)

        cluster.update_sequencer_config(
            2, 0, {"/seq_proc/sync_en": True, "/awg/0/nco/freq_hz": 50e6}
        )

        after = cluster.get_sequencer_config(2, 0)
        assert after["seq_proc"]["sync_en"] is True
        assert after["awg"][0]["nco"]["freq_hz"] == 50e6
        assert after["awg"][0]["gain_path"] == before["awg"][0]["gain_path"]
        with pytest.raises(RfqontrolError, match="has no setting '/awg/0/nco/frequency'") as raised:
            cluster.update_sequencer_config(2, 0, {"/awg/0/nco/frequency": 1.0})
        assert raised.value.kind == ErrorKind.INVALID_INPUT
        with pytest.raises(TypeError, match="'changes' must be a mapping, not list"):
            cluster.update_sequencer_config(2, 0, [1, 2])


def test_channel_maps_are_set_and_read_back(address):
    with Cluster.connect(address) as cluster:
        cluster.set_channel_map(2, 0, ([0], [1]))
        assert cluster.get_channel_map(2, 0) == ((0,), (1,))
        # An empty map disconnects the sequencer.
        cluster.set_channel_map(2, 0, [[], []])
        assert cluster.get_channel_map(2, 0) == ((), ())

        cluster.set_acquisition_channel_map(4, 0, ([1], [0]))
        assert cluster.get_acquisition_channel_map(4, 0) == ((1,), (0,))

        with pytest.raises(RfqontrolError, match="'channel_map' has 1 values, and must have 2") as raised:
            cluster.set_channel_map(2, 0, [[0]])
        assert raised.value.kind == ErrorKind.INVALID_INPUT
        # A module that only plays has no inputs to connect.
        with pytest.raises(RfqontrolError) as raised:
            cluster.get_acquisition_channel_map(2, 0)
        assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_a_module_parameter_is_set_and_read_back(address):
    with Cluster.connect(address) as cluster:
        cluster.set_module_parameter(2, ModuleParameter.DAC_OFFSET, 1, 0.25)
        assert cluster.get_module_parameter(2, ModuleParameter.DAC_OFFSET, 1) == 0.25
        cluster.set_module_parameter(4, ModuleParameter.INPUT_GAIN, 0, 6)
        assert cluster.get_module_parameter(4, ModuleParameter.INPUT_GAIN, 0) == 6.0

        with pytest.raises(RfqontrolError) as raised:
            cluster.set_module_parameter(4, ModuleParameter.INPUT_GAIN, 0, 6.5)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
        with pytest.raises(TypeError):
            cluster.get_module_parameter(2, "dac_offset", 0)
        with pytest.raises(RfqontrolError, match="-1 is not a number of an output"):
            cluster.get_module_parameter(2, ModuleParameter.DAC_OFFSET, -1)


def test_a_scope_configuration_and_the_reference_source_are_set(address):
    with Cluster.connect(address) as cluster:
        config = cluster.get_scope_config(4)
        assert isinstance(config, dict) and config
        cluster.update_scope_config(4, {})
        assert cluster.get_scope_config(4) == config
        with pytest.raises(RfqontrolError) as raised:
            cluster.get_scope_config(2)
        assert raised.value.kind == ErrorKind.INVALID_INPUT

        cluster.set_reference_source(False)
        cluster.set_reference_source(True)


@pytest.mark.parametrize(
    "text",
    [
        '{"program": "stop", "program": "stop"}',
        '{"program": "stop", "waveforms": {"a": {"data": [0.1]}, "a": {"data": [0.9]}}}',
        '{"program": "stop", "weights": {"a": {"data": [0.1], "data": [0.9]}}}',
    ],
)
def test_a_name_given_twice_in_a_sequence_file_is_refused(text):
    with pytest.raises(RfqontrolError, match="is given twice") as raised:
        Sequence.from_json(text)

    assert raised.value.kind == ErrorKind.INVALID_INPUT
