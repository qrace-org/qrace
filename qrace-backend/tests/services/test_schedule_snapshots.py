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
"""Tests that random circuits play on each qubit what they played before the refactor

The snapshots are of the schedules the backend at e9f2dea1 compiled with quantify-scheduler
from the PulseQobjs of the SDK of v2026.06.0. That backend
delayed each instruction by a grid interval per instruction before it on its channel, so
what is compared is what each qubit gets, and how long it idles, not exactly when.
"""

import json
from typing import Any, Dict, Generator

import pytest
import rfqontrol
import toml
from rfqontrol.operations import LoopStrategy

from libs.device_parameters import BackendConfig
from libs.quantum_executor.base.circuits import CircuitJobParams, QasmCircuit
from libs.quantum_executor.base.quantum_job.dtos import NativeQobjConfig
from libs.quantum_executor.rfqontrol.executor import RfqontrolExecutor
from tests.utils.env import (
    TEST_BACKEND_SETTINGS_FILE,
    TEST_HARDWARE_CONFIG_FILE,
    TEST_INSTRUMENTS_FILE,
)
from tests.utils.fixtures import get_fixture_path
from tests.utils.schedules import (
    get_differences,
    get_idle_time,
    get_qubit_events,
    get_times_of_flight,
    to_timeline,
)
from tests.utils.timeline import Timeline, get_timeline

_SEED_FILE = get_fixture_path("schedule_snapshots/device.seed.toml")
with open(get_fixture_path("schedule_snapshots/pre_refactor.json")) as _file:
    _SNAPSHOTS = json.load(_file)
_CIRCUITS = {circuit["name"]: circuit for circuit in _SNAPSHOTS["circuits"]}
# the samples a qubit may idle longer than it did before the refactor, in which it
# decoheres a hundredth of its shortest T2 at most
_IDLE_TOLERANCE = 330
# the samples to the nearest point of the clusters' 4 ns grid, at most
_GRID_HALF = 2


@pytest.fixture(scope="module")
def timelines(tmp_path_factory) -> Generator[Dict[str, Timeline], Any, None]:
    """What the executor compiles today of each snapshot's circuit plays, by
    its name"""
    backend_config = BackendConfig.from_toml(
        TEST_BACKEND_SETTINGS_FILE, seed_file=_SEED_FILE
    )
    executor = RfqontrolExecutor(
        TEST_HARDWARE_CONFIG_FILE,
        TEST_INSTRUMENTS_FILE,
        backend_config,
        data_dir=tmp_path_factory.mktemp("snapshots"),
    )
    try:
        yield {
            name: _get_timeline(executor, circuit)
            for name, circuit in _CIRCUITS.items()
        }
    finally:
        executor.close()


@pytest.mark.parametrize("name", sorted(_CIRCUITS))
def test_each_qubit_gets_what_it_got_before_the_refactor(name, timelines):
    """The same pulses and acquisitions, in the same order, each the same samples at the
    same frequency and frame phase; a reset, which waited 300 us then and does now,
    plays nothing either way"""
    expected = to_timeline(_CIRCUITS[name]["timeline"], _SNAPSHOTS["waveforms"])

    differences = get_differences(expected, timelines[name])

    assert differences == [], f"{_CIRCUITS[name]['qasm']}\n" + "\n".join(differences)


@pytest.mark.parametrize("name", sorted(_CIRCUITS))
def test_no_qubit_idles_longer_than_before_the_refactor(name, timelines):
    expected = get_qubit_events(
        to_timeline(_CIRCUITS[name]["timeline"], _SNAPSHOTS["waveforms"])
    )
    got = get_qubit_events(timelines[name])

    longer = {}
    for qubit, events in got.items():
        before, now = get_idle_time(expected.get(qubit, [])), get_idle_time(events)
        if now > before + _IDLE_TOLERANCE:
            longer[qubit] = (before, now)

    assert longer == {}, f"{_CIRCUITS[name]['qasm']}\nidle ns, then and now: {longer}"


def test_acquisitions_start_the_calibrated_delay_after_their_readout_pulses(timelines):
    """Before the refactor, they started 2 to 6 ns after it, by how many instructions their
    channel had before them"""
    seed = toml.load(_SEED_FILE)["calibration_config"]
    acq_delays = {
        resonator["id"]: resonator["acq_delay"] * 1e9
        for resonator in seed["readout_resonator"]
    }

    off_delay = {}
    for name, timeline in timelines.items():
        for qubit, events in get_qubit_events(timeline).items():
            times = get_times_of_flight(events)
            if any(abs(time - acq_delays[qubit]) > _GRID_HALF for time in times):
                off_delay[(name, qubit)] = times

    assert off_delay == {}


def _get_timeline(executor: RfqontrolExecutor, circuit: Dict[str, Any]) -> Timeline:
    """Gets what the program the executor compiles of the snapshot's circuit plays"""
    params = CircuitJobParams(
        circuits=[
            QasmCircuit(
                name=circuit["name"],
                qasm=circuit["qasm"],
                num_clbits=circuit["num_clbits"],
            )
        ],
        shots=circuit["shots"],
    )
    general = executor.backend_config.general_config
    native_config = NativeQobjConfig.from_circuit_job_params(
        params, n_qubits=general.num_qubits
    )
    (experiment,) = executor.to_circuit_experiments(params.circuits, native_config)
    schedule = rfqontrol.convert_to_schedule(
        experiment.schedule.qasm,
        time_step=general.dt,
        repetitions=native_config.shots,
        device=executor._device_config,
        loop_strategy=LoopStrategy.UNROLLED,
    )
    timed = rfqontrol.compile_to_device(schedule, executor._device_config)
    return get_timeline(timed)
