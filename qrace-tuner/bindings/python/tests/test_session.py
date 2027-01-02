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

"""A session on the twin of the two-transmon test chip."""

from __future__ import annotations

import signal
import threading
import time
from collections.abc import Callable

import numpy as np
import pytest
import tomllib
from qrace.tuner import (
    DeviceConfig,
    DeviceState,
    ErrorKind,
    Event,
    Fit,
    Limits,
    NodeRun,
    Progress,
    Session,
    SpiConfig,
    Status,
    TunerError,
)
from utils.files import CHIP, read


def test_a_qubit_is_tuned_and_each_node_is_told_as_it_starts_and_ends(
    open_session: Callable[..., Session],
) -> None:
    session = open_session()
    events: list[Progress] = []

    runs = session.tune("rabi_oscillations", events.append)

    assert list(runs) == ["resonator_spectroscopy", "qubit_01_spectroscopy", "rabi_oscillations"]
    assert [(event.event, event.node) for event in events] == [
        (event, node) for node in runs for event in (Event.STARTED, Event.FINISHED)
    ]
    assert all(event.elements == ("q06",) for event in events)
    assert events[-1].run.fits == runs["rabi_oscillations"].fits
    frequency = runs["qubit_01_spectroscopy"].fits["q06"]["frequency"]
    assert isinstance(frequency, Fit) and 3e9 < frequency.value < 7e9
    state = session.device_state
    assert isinstance(state, DeviceState)
    assert state.transmons["q06"]["clock_freqs"]["f01"] == pytest.approx(frequency.value)
    assert state.statuses["q06"]["rabi_oscillations"] is Status.CALIBRATED
    assert state.to_dict()["cs"]["q06"]["rabi_oscillations"] == "calibrated"
    assert "defcal" in session.device_file


def test_a_tuned_node_is_not_run_again(open_session: Callable[..., Session]) -> None:
    session = open_session()
    session.tune("resonator_spectroscopy")

    assert list(session.tune("resonator_spectroscopy")) == []


def test_nodes_given_run_in_their_order_calibrated_or_not(
    open_session: Callable[..., Session],
) -> None:
    session = open_session()
    session.tune("resonator_spectroscopy")
    events: list[Progress] = []

    runs = session.run_nodes(
        ["resonator_spectroscopy", "qubit_01_spectroscopy", "resonator_spectroscopy"], events.append
    )

    nodes = [run.node for run in runs]
    assert nodes == ["resonator_spectroscopy", "qubit_01_spectroscopy", "resonator_spectroscopy"]
    assert [(event.event, event.node) for event in events] == [
        (event, node) for node in nodes for event in (Event.STARTED, Event.FINISHED)
    ]
    assert session.device_state.statuses["q06"]["qubit_01_spectroscopy"] is Status.CALIBRATED


def test_nodes_that_cannot_be_run_are_refused(open_session: Callable[..., Session]) -> None:
    session = open_session()

    with pytest.raises(TypeError):
        session.run_nodes("resonator_spectroscopy")
    with pytest.raises(TunerError) as raised:
        session.run_nodes(["resonator_spectroscopy", "no_such_node"])
    assert raised.value.kind is ErrorKind.INVALID_INPUT
    assert session.device_state.statuses.get("q06", {}) == {}


def test_a_run_gives_its_dataset_as_arrays_over_its_axes(
    open_session: Callable[..., Session],
) -> None:
    run = open_session().run_node("resonator_spectroscopy")

    variable = run.dataset["yq06"]
    assert variable.values.dtype == np.complex128
    assert variable.values.shape == tuple(
        len(run.dataset.axes[axis].values) for axis in variable.axes
    )
    assert variable.values.shape[0] > 1
    assert run.dataset.axes[variable.axes[0]].values.dtype == np.float64
    assert run.failures == {}


def test_an_element_that_is_not_calibrated_gives_why(open_session: Callable[..., Session]) -> None:
    device = read("device_config.toml").replace(
        "q06 = { VNA_frequency = 6.5006e9 }", "q06 = { VNA_frequency = 6.52e9 }"
    )
    session = open_session(qubits=["q06", "q07"], device_config=DeviceConfig.from_toml(device))

    run = session.run_node("resonator_spectroscopy")

    assert list(run.fits) == ["q07"]
    assert run.failures["q06"].kind is ErrorKind.ANALYSIS_FAILED
    assert str(run.failures["q06"])


def test_an_exception_of_the_progress_callback_stops_the_tune_and_is_raised(
    open_session: Callable[..., Session],
) -> None:
    session = open_session()
    nodes: list[str] = []

    def fail(event: Progress) -> None:
        nodes.append(event.node)
        raise KeyError("stop here")

    with pytest.raises(KeyError, match="stop here"):
        session.tune("rabi_oscillations", fail)
    assert nodes == ["resonator_spectroscopy"]


def test_a_stopped_tune_s_error_has_the_runs_of_the_nodes_that_ended(
    open_session: Callable[..., Session],
) -> None:
    session = open_session()

    with pytest.raises(TunerError) as raised:
        session.tune("rabi_oscillations", lambda event: session.stop())

    assert raised.value.kind is ErrorKind.STOPPED
    assert list(raised.value.runs) == ["resonator_spectroscopy"]
    assert raised.value.runs["resonator_spectroscopy"].dataset["yq06"].values.size > 1


def test_an_interrupt_stops_a_tune_and_a_node_runs_to_its_end(
    open_session: Callable[..., Session],
) -> None:
    session = open_session()

    def interrupt(event: Progress) -> None:
        if event.event is Event.STARTED and event.node == "resonator_spectroscopy":
            signal.raise_signal(signal.SIGINT)
            # The thread that waits on the tune takes the interrupt while this one sleeps.
            time.sleep(0.2)

    with pytest.raises(KeyboardInterrupt) as raised:
        session.tune("rabi_oscillations", interrupt)

    assert list(raised.value.runs) == ["resonator_spectroscopy"]
    timer = threading.Timer(0.1, signal.raise_signal, (signal.SIGINT,))
    timer.start()
    with pytest.raises(KeyboardInterrupt):
        session.run_node("qubit_01_spectroscopy")
    timer.join()
    assert session.device_state.statuses["q06"]["qubit_01_spectroscopy"] is Status.CALIBRATED


def test_a_stop_from_the_progress_callback_ends_the_tune_after_its_node(
    open_session: Callable[..., Session],
) -> None:
    session = open_session()
    finished: list[str] = []

    def stop(event: Progress) -> None:
        if event.event is Event.FINISHED:
            finished.append(event.node)
            session.stop()

    with pytest.raises(TunerError) as raised:
        session.tune("rabi_oscillations", stop)
    assert raised.value.kind is ErrorKind.STOPPED
    assert finished == ["resonator_spectroscopy"]
    assert "readout" in session.device_state.transmons["q06"]["clock_freqs"]
    assert "qubit_01_spectroscopy" not in session.device_state.statuses["q06"]


def test_a_call_to_the_session_from_its_progress_callback_is_refused(
    open_session: Callable[..., Session],
) -> None:
    session = open_session()

    def call_again(_event: Progress) -> None:
        session.device_state  # noqa: B018

    with pytest.raises(TunerError) as raised:
        session.tune("resonator_spectroscopy", call_again)
    assert raised.value.kind is ErrorKind.INVALID_INPUT
    assert "progress called back" in str(raised.value)


def test_a_stop_from_another_thread_ends_a_tune(open_session: Callable[..., Session]) -> None:
    session = open_session()
    started = threading.Event()

    def report(event: Progress) -> None:
        started.set()

    stopper = threading.Thread(target=lambda: started.wait() and session.stop())
    stopper.start()
    with pytest.raises(TunerError) as raised:
        session.tune("rabi_oscillations", report)
    stopper.join()
    assert raised.value.kind is ErrorKind.STOPPED


@pytest.mark.parametrize(
    "arguments",
    [
        {"qubits": "q06"},
        {"qubits": None},
        {"qubits": [6]},
        {"couplers": None},
        {"clusters": None},
        {"clusters": {"cluster0": 5}},
        {"device_config": None},
        {"device_config": read("device_config.toml")},
        {"node_config": {}},
        {"limits": {}},
        {"hardware_config": read("hardware.json")},
        {"hardware_config": {}},
        {"hardware_config": 5},
        {"start": "{}"},
        {"start": {}},
        {"spi_config": read("spi_config.toml")},
        {"spi_port": 5},
        {"output": 5},
        {"timeout": "1"},
        {"depends_on": 5},
        {"depends_on": {"t1": "rabi_oscillations"}},
        {"no_such_argument": 1},
    ],
)
def test_an_argument_of_the_wrong_type_is_a_type_error(
    open_session: Callable[..., Session], arguments: dict
) -> None:
    with pytest.raises(TypeError):
        open_session(**arguments)


@pytest.mark.parametrize(
    "arguments",
    [
        {"qubits": ["q99"]},
        {"qubits": []},
        {"clusters": {}},
        {"output": ""},
        {"timeout": 0},
        {"timeout": -1},
        {"timeout": float("nan")},
        {"timeout": float("inf")},
        {"timeout": 1e300},
        {"spi_port": "socket://127.0.0.1:1"},
        {"depends_on": {"no_such_node": ["t1"]}},
    ],
)
def test_a_configuration_that_cannot_be_used_is_invalid_input(
    open_session: Callable[..., Session], arguments: dict
) -> None:
    with pytest.raises(TunerError) as raised:
        open_session(**arguments)
    assert raised.value.kind is ErrorKind.INVALID_INPUT, raised.value


def test_a_session_starts_from_an_earlier_one_s_device_state(
    open_session: Callable[..., Session],
) -> None:
    first = open_session()
    first.tune("resonator_spectroscopy")
    state = first.device_state

    second = open_session(start=DeviceState.from_json(state.to_json()))

    assert second.device_state == state
    assert list(second.tune("resonator_spectroscopy")) == []


def test_an_output_that_cannot_be_written_is_refused_when_the_session_opens(
    open_session: Callable[..., Session], tmp_path
) -> None:
    (tmp_path / "file").write_text("")

    with pytest.raises(TunerError) as raised:
        open_session(output=tmp_path / "file" / "run")
    assert raised.value.kind is ErrorKind.IO


def test_a_closed_session_refuses_calls(open_session: Callable[..., Session]) -> None:
    session = open_session()
    session.close()
    session.close()

    with pytest.raises(TunerError, match="closed") as raised:
        session.run_node("resonator_spectroscopy")
    assert raised.value.kind is ErrorKind.INVALID_INPUT


def test_a_session_closes_at_the_end_of_a_with_block(open_session: Callable[..., Session]) -> None:
    with open_session() as session:
        pass

    with pytest.raises(TunerError, match="closed"):
        session.device_file  # noqa: B018


def test_a_coupler_s_crossings_are_found(open_session: Callable[..., Session], twin) -> None:
    session = open_session(
        qubits=["q06", "q07"],
        couplers=["q06_q07"],
        spi_config=SpiConfig.from_file(CHIP / "spi_config.toml"),
        spi_port=twin.rack_addresses["spi"],
    )
    nodes: list[str] = []

    runs = session.tune("resonator_spectroscopy_vs_current", lambda event: nodes.append(event.node))

    assert list(runs) == ["resonator_spectroscopy", "resonator_spectroscopy_vs_current"]
    run = runs["resonator_spectroscopy_vs_current"]
    assert list(run.fits) == ["q06_q07"]
    assert run.fits["q06_q07"]["control_resonator_crossing_points[]"].value >= 1
    coupler = session.device_state.couplers["q06_q07"]
    assert coupler["control_resonator_crossing_points"]
    assert coupler["target_resonator_crossing_points"]
    variable = run.dataset["yq06_q07_q06"]
    assert variable.axes[0] == "dc_currentsq06_q07_q06"
    assert variable.values.shape[0] == len(run.dataset.axes[variable.axes[0]].values)
    assert nodes.count("resonator_spectroscopy_vs_current") == 2


def test_a_program_and_a_current_beyond_a_limit_fail_before_they_are_played_or_set(
    open_session: Callable[..., Session], twin
) -> None:
    def run_limited(limit: str, lower: str, node: str) -> NodeRun:
        """Runs a node on the chip's limits, with one of them replaced by a lower one."""
        with open_session(
            qubits=["q06", "q07"],
            couplers=["q06_q07"],
            spi_config=SpiConfig.from_file(CHIP / "spi_config.toml"),
            spi_port=twin.rack_addresses["spi"],
            limits=Limits.from_toml(read("limits.toml").replace(limit, lower)),
        ) as session:
            return session.run_node(node)

    within = run_limited("readout = 1.0", "readout = 1.0", "resonator_spectroscopy")
    with pytest.raises(TunerError, match="max_amplitude") as program:
        run_limited("readout = 1.0", "readout = 0.01", "resonator_spectroscopy")
    with pytest.raises(TunerError, match="max_current") as current:
        run_limited("max_current = 3e-3", "max_current = 1e-6", "resonator_spectroscopy_vs_current")

    assert not within.failures
    assert program.value.kind is ErrorKind.INVALID_INPUT
    assert current.value.kind is ErrorKind.INVALID_INPUT


def test_a_cz_is_tuned_and_the_seed_file_of_the_backend_holds_it(
    open_session: Callable[..., Session], twin
) -> None:
    session = open_session(
        qubits=["q06", "q07"],
        couplers=["q06_q07"],
        spi_config=SpiConfig.from_file(CHIP / "spi_config.toml"),
        spi_port=twin.rack_addresses["spi"],
    )

    runs = session.tune("cz_local_phases")

    assert list(runs)[-1] == "cz_local_phases"
    state = session.device_state
    assert state.statuses["q06_q07"]["cz_local_phases"] is Status.CALIBRATED
    assert "defcal cz" in session.device_file
    (coupler,) = tomllib.loads(state.to_calibration_seed())["calibration_config"]["coupler"]
    assert coupler["full_name"] == "q06_q07"
    assert coupler["cz_pulse_duration_constant"] == state.couplers["q06_q07"]["cz_pulse_duration"]
