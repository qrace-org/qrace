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

"""A calibration session: it runs nodes on a chip and keeps the device state."""

from __future__ import annotations

import os
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from qrace.tuner import _native
from qrace.tuner._native import (
    DeviceConfig,
    DeviceState,
    ErrorKind,
    Event,
    Limits,
    NodeConfig,
    SpiConfig,
    TunerError,
)
from qrace.tuner.dataset import Dataset, to_dataset

if TYPE_CHECKING:
    from qrace.control.qblox import HardwareConfig
    from typing_extensions import Self


@dataclass(frozen=True)
class Fit:
    """A value a node found, with its standard error if the fit gives one."""

    value: float
    error: float | None


@dataclass(frozen=True, eq=False)
class NodeRun:
    """A node's run: what it measured, each calibrated element's fits, and why each other one is not."""

    node: str
    dataset: Dataset
    fits: dict[str, dict[str, Fit]]
    failures: dict[str, TunerError]


@dataclass(frozen=True, eq=False)
class Progress:
    """A node of a tune starting (`Event.STARTED`) for its elements, or ending (`Event.FINISHED`)."""

    event: Event
    node: str
    elements: tuple[str, ...]
    run: NodeRun | None = None


class Session:
    """A calibration session: the device state, and the clusters it opened. Open one with `open`."""

    def __init__(self, native: _native.Session) -> None:
        """Wraps a session of the native module, as `open` does."""
        self._native = native

    @classmethod
    def open(
        cls,
        *,
        qubits: Sequence[str],
        device_config: DeviceConfig,
        hardware_config: HardwareConfig,
        clusters: Mapping[str, str],
        couplers: Sequence[str] = (),
        node_config: NodeConfig | None = None,
        spi_config: SpiConfig | None = None,
        spi_port: str | None = None,
        start: DeviceState | None = None,
        output: str | os.PathLike[str] | None = None,
        timeout: float | None = None,
        depends_on: Mapping[str, Sequence[str]] | None = None,
        limits: Limits | None = None,
    ) -> Session:
        """Checks the configuration, connects to each cluster, and opens a session.

        `hardware_config` is qrace-control's `qrace.control.qblox.HardwareConfig`; `clusters` each cluster's
        address by the name the hardware configuration gives it. `spi_config` and `spi_port`, the SPI
        rack's serial port or `socket://HOST:PORT`, are given together, for couplers. `start` is an
        earlier session's device state; `output` the run's folder; `timeout`, in seconds, how long a
        cluster may take to answer, 60 if left out; `depends_on` the nodes each named node runs
        after, in place of the graph's; `limits` how far the session may go: without them
        nothing is held back.

        Each is checked in Rust: a value of the wrong type is a `TypeError`, and one that cannot be
        used a `TunerError` of kind `ErrorKind.INVALID_INPUT`.
        """
        return cls(
            _native.Session.open(
                qubits=qubits,
                device_config=device_config,
                hardware_config=hardware_config,
                clusters=clusters,
                couplers=couplers,
                node_config=node_config,
                spi_config=spi_config,
                spi_port=spi_port,
                start=start,
                output=output,
                timeout=timeout,
                depends_on=depends_on,
                limits=limits,
            )
        )

    def run_node(self, node: str) -> NodeRun:
        """Runs one node for every qubit, or every coupler, calibrated or not.

        An interrupt stops a coupler's node before its next current; a qubit's node runs to its end.
        """
        fits, dataset = self._native.run_node(node)
        return _to_run(node, fits, dataset)

    def tune(
        self, target: str, on_progress: Callable[[Progress], None] | None = None
    ) -> dict[str, NodeRun]:
        """Runs `target` and the nodes it depends on, for each element not yet calibrated for them.

        Gives each node's run, in the order they ran. `on_progress`, if given, is called as each node
        starts and ends. An exception it raises, or an interrupt, stops the tune after the node in hand,
        and is raised here. The exception a tune raises has `runs`, those of the nodes that ended
        before it.
        """
        runs = self._run_with_progress(self._native.tune, target, on_progress)
        return _to_runs(runs)

    def run_nodes(
        self, nodes: Sequence[str], on_progress: Callable[[Progress], None] | None = None
    ) -> list[NodeRun]:
        """Runs `nodes` in the order given, each for every qubit or coupler, calibrated or not.

        Whatever the nodes depend on: a qubit or coupler that fails one is not run for the nodes after
        it, nor a coupler whose qubit fails one. Gives each node's run, in the order they ran, a node
        named twice twice. `on_progress`, an exception it raises and an interrupt are as `tune`'s.
        """
        runs = self._run_with_progress(self._native.run_nodes, nodes, on_progress)
        return [_to_run(node, fits, dataset) for node, fits, dataset in runs]

    def stop(self) -> None:
        """Ends a tune before its next node, and a coupler node before its next current.

        It may be called from any thread, and from a progress callback; the tune then raises a
        `TunerError` of kind `ErrorKind.STOPPED`. While no tune runs, it does nothing.
        """
        self._native.stop()

    @property
    def device_state(self) -> DeviceState:
        """The device state: what a later session may `start` from, and `results.json` holds."""
        return self._native.get_device_state()

    @property
    def device_file(self) -> str:
        """The device file of the device as calibrated: OpenPulse a program includes as `device.inc`."""
        return self._native.get_device_file()

    def close(self) -> None:
        """Closes the session and its connections, once a call in hand returns: `stop` ends a tune
        sooner. Closing it again does nothing."""
        self._native.close()

    def __enter__(self) -> Self:
        """Gives the session itself, for a `with` block."""
        return self

    def __exit__(self, *_arguments: object) -> None:
        """Closes the session as its `with` block ends."""
        self.close()

    def _run_with_progress(
        self,
        start: Callable[..., list[tuple[str, Any, Any]]],
        wanted: str | Sequence[str],
        on_progress: Callable[[Progress], None] | None,
    ) -> list[tuple[str, Any, Any]]:
        """Calls `start`, the native `tune` or `run_nodes`, with what is wanted of it.

        Tells `on_progress` of each node, and gives the runs as the native module does. An
        exception raised on the way gets `runs`, those of the nodes that ended before it.
        """

        def report(event: tuple[Any, ...]) -> None:
            """Tells `on_progress` of an event of the native module."""
            assert on_progress is not None
            on_progress(_to_progress(event))

        try:
            return start(wanted, report if on_progress else None)
        except BaseException as error:
            _set_runs(error)
            raise


def analyse(node: str, dataset_path: str | os.PathLike[str], element: str) -> dict[str, Fit]:
    """Analyses a recorded dataset, the folder at `dataset_path`, for one element, with no instrument."""
    return _to_fits(_native.analyse(node, dataset_path, element))


def _set_runs(error: BaseException) -> None:
    """Gives an exception of a tune its `runs`, in place of what the native module put on it."""
    native_runs = getattr(error, "_runs", None)
    if native_runs is not None:
        del error._runs
        error.runs = _to_runs(native_runs)


def _to_progress(event: tuple[Any, ...]) -> Progress:
    """The `Progress` of a node starting or ending, from an event of the native module."""
    if event[0] is Event.STARTED:
        _, node, elements = event
        return Progress(Event.STARTED, node, tuple(elements))
    _, node, fits, dataset = event
    run = _to_run(node, fits, dataset)
    return Progress(Event.FINISHED, node, tuple(fits), run)


def _to_runs(runs: list[tuple[str, Any, Any]]) -> dict[str, NodeRun]:
    """Each node's run, by the node's name."""
    return {node: _to_run(node, fits, dataset) for node, fits, dataset in runs}


def _to_run(node: str, fits: dict[str, tuple[Any, ...]], dataset: Any) -> NodeRun:
    """The run of a node, from what the native module gives of it."""
    calibrated = {}
    failures = {}
    for element, result in fits.items():
        if result[0] == "fits":
            calibrated[element] = _to_fits(result[1])
        else:
            _, kind, message = result
            failures[element] = _get_error(kind, message)
    return NodeRun(node, to_dataset(dataset), calibrated, failures)


def _to_fits(fits: dict[str, tuple[float, float | None]]) -> dict[str, Fit]:
    """The fits of an element, by name."""
    return {name: Fit(value, error) for name, (value, error) in fits.items()}


def _get_error(kind: ErrorKind, message: str) -> TunerError:
    """A `TunerError` of a kind, to hold as why an element is not calibrated."""
    error = TunerError(message)
    error.kind = kind
    return error
