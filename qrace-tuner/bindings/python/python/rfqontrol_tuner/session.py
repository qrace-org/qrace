# This code is part of rfqontrol-tuner.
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

"""A calibration session: it runs nodes on a chip and keeps the device state."""

from __future__ import annotations

import json
import os
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from rfqontrol_tuner import _native
from rfqontrol_tuner._native import TunerError
from rfqontrol_tuner.dataset import Dataset, to_dataset

if TYPE_CHECKING:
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
    """A node of a tune starting (`event` is "started") for its elements, or ending ("finished")."""

    event: str
    node: str
    elements: tuple[str, ...]
    run: NodeRun | None = None


class Session:
    """A calibration session: the device state, and the clusters it opened. Open one with `open`."""

    def __init__(self, native: _native.Session) -> None:
        self._native = native

    @classmethod
    def open(
        cls,
        *,
        qubits: Sequence[str],
        device_config: str,
        hardware_config: str | Mapping[str, Any],
        clusters: Mapping[str, str],
        couplers: Sequence[str] = (),
        node_config: str | None = None,
        spi_config: str | None = None,
        spi_port: str | None = None,
        start: str | Mapping[str, Any] | None = None,
        output: str | os.PathLike[str] | None = None,
        timeout: float | None = None,
        depends_on: Mapping[str, Sequence[str]] | None = None,
    ) -> Session:
        """Checks the configurations, connects to each cluster, and opens a session.

        The arguments are the fields of the C ABI's session JSON. `device_config`, `node_config` and
        `spi_config` are the text of tergite-tuner's TOML files; `hardware_config` is qblox-scheduler's,
        as JSON text or its value; `start` is an earlier run's `results.json`, as text or its value;
        `timeout` is in seconds, 60 if left out.
        """
        config: dict[str, Any] = {
            "qubits": list(qubits),
            "couplers": list(couplers),
            "device_config": device_config,
            "hardware_config": _get_value(hardware_config),
            "clusters": dict(clusters),
        }
        if node_config is not None:
            config["node_config"] = node_config
        if spi_config is not None:
            config["spi_config"] = spi_config
        if spi_port is not None:
            config["spi_port"] = spi_port
        if start is not None:
            config["start"] = _get_value(start)
        if output is not None:
            config["output"] = os.fspath(output)
        if timeout is not None:
            config["timeout_ms"] = _get_milliseconds(timeout)
        if depends_on is not None:
            config["depends_on"] = {node: list(nodes) for node, nodes in depends_on.items()}
        return cls(_native.Session.open(json.dumps(config)))

    def run_node(self, node: str) -> NodeRun:
        """Runs one node for every qubit, or every coupler, calibrated or not."""
        return _to_run(node, json.loads(self._native.run_node(node)))

    def tune(
        self, target: str, on_progress: Callable[[Progress], None] | None = None
    ) -> dict[str, NodeRun]:
        """Runs `target` and the nodes it depends on, for each element not yet calibrated for them.

        Gives each node's run, in the order they ran. `on_progress`, if given, is called as each node
        starts and ends; an exception it raises stops the tune, and is raised here.
        """

        def report(text: str) -> None:
            event = json.loads(text)
            if event["event"] == "started":
                on_progress(Progress("started", event["node"], tuple(event["elements"])))
            else:
                run = _to_run(event["node"], event)
                on_progress(Progress("finished", run.node, tuple(event["fits"]), run))

        runs = json.loads(self._native.tune(target, report if on_progress else None))
        return {run["node"]: _to_run(run["node"], run) for run in runs}

    def stop(self) -> None:
        """Ends a tune before its next node, and a coupler node before its next current.

        It may be called from any thread, and from a progress callback; the tune then raises a
        `TunerError` of kind "stopped". While no tune runs, it does nothing.
        """
        self._native.stop()

    @property
    def results(self) -> dict[str, Any]:
        """The device state, as tergite-tuner's `results.json`."""
        return json.loads(self._native.get_results())

    @property
    def device_file(self) -> str:
        """The device file of the device as calibrated: OpenPulse a program includes as `device.inc`."""
        return self._native.get_device_file()

    def close(self) -> None:
        """Closes the session and its connections. Closing it again does nothing."""
        self._native.close()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_arguments: object) -> None:
        self.close()


def analyse(node: str, dataset_path: str | os.PathLike[str], element: str) -> dict[str, Fit]:
    """Analyses a recorded dataset, the folder at `dataset_path`, for one element, with no instrument."""
    return _to_fits(json.loads(_native.analyse(node, os.fspath(dataset_path), element)))


def _get_value(value: str | Mapping[str, Any]) -> Any:
    return json.loads(value) if isinstance(value, str) else value


def _get_milliseconds(seconds: float) -> int:
    milliseconds = round(seconds * 1000)
    if not milliseconds > 0:
        raise _get_error(
            "invalid_input", f"invalid input: the timeout is {seconds} s, not from 1 ms"
        )
    return milliseconds


def _get_error(kind: str, message: str) -> TunerError:
    error = TunerError(message)
    error.kind = kind
    return error


def _to_fits(fits: dict[str, Any]) -> dict[str, Fit]:
    return {name: Fit(fit["value"], fit["error"]) for name, fit in fits.items()}


def _to_run(node: str, run: dict[str, Any]) -> NodeRun:
    fits = {}
    failures = {}
    for element, result in run["fits"].items():
        if "fits" in result:
            fits[element] = _to_fits(result["fits"])
        else:
            failures[element] = _get_error(result["error"]["kind"], result["error"]["message"])
    return NodeRun(node, to_dataset(run["dataset"]), fits, failures)
