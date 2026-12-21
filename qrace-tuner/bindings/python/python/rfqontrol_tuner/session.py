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
import math
import numbers
import os
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from rfqontrol_tuner import _native
from rfqontrol_tuner._native import TunerError
from rfqontrol_tuner.dataset import Dataset, to_dataset

if TYPE_CHECKING:
    from typing_extensions import Self

# The longest timeout, in milliseconds: the C ABI's is a 64-bit count.
MAX_TIMEOUT_MS = 2**64 - 1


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
        `timeout` is in seconds, 60 if left out. A value that cannot be used is a `TunerError` of kind
        "invalid_input".
        """
        config: dict[str, Any] = {
            "qubits": _get_names(qubits, "qubits"),
            "couplers": _get_names(couplers, "couplers"),
            "device_config": _get_text(device_config, "device_config"),
            "hardware_config": _get_value(hardware_config, "hardware_config"),
            "clusters": _get_texts_by_name(clusters, "clusters"),
        }
        if node_config is not None:
            config["node_config"] = _get_text(node_config, "node_config")
        if spi_config is not None:
            config["spi_config"] = _get_text(spi_config, "spi_config")
        if spi_port is not None:
            config["spi_port"] = _get_text(spi_port, "spi_port")
        if start is not None:
            config["start"] = _get_value(start, "start")
        if output is not None:
            if not isinstance(output, (str, os.PathLike)):
                raise _get_invalid_input(f"output is {output!r}, not a path")
            config["output"] = os.fspath(output)
        if timeout is not None:
            config["timeout_ms"] = _get_milliseconds(timeout)
        if depends_on is not None:
            if not isinstance(depends_on, Mapping):
                raise _get_invalid_input(f"depends_on is {depends_on!r}, not a mapping")
            config["depends_on"] = {
                _get_text(node, "a node of depends_on"): _get_names(nodes, f"depends_on[{node!r}]")
                for node, nodes in depends_on.items()
            }
        return cls(_native.Session.open(json.dumps(config)))

    def run_node(self, node: str) -> NodeRun:
        """Runs one node for every qubit, or every coupler, calibrated or not.

        An interrupt stops a coupler's node before its next current; a qubit's node runs to its end.
        """
        fits, dataset = self._native.run_node(_get_text(node, "node"))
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
        target = _get_text(target, "target")
        runs = self._run_with_progress(
            lambda report: self._native.tune(target, report), on_progress
        )
        return _to_runs(runs)

    def run_nodes(
        self, nodes: Sequence[str], on_progress: Callable[[Progress], None] | None = None
    ) -> list[NodeRun]:
        """Runs `nodes` in the order given, each for every qubit or coupler, calibrated or not.

        Whatever the nodes depend on: a qubit or coupler that fails one is not run for the nodes after
        it, nor a coupler whose qubit fails one. Gives each node's run, in the order they ran, a node
        named twice twice. `on_progress`, an exception it raises and an interrupt are as `tune`'s.
        """
        if isinstance(nodes, str):
            raise TypeError("nodes is a sequence of node names, not one name")
        names = [_get_text(node, "a node") for node in nodes]
        runs = self._run_with_progress(
            lambda report: self._native.run_nodes(names, report), on_progress
        )
        return [_to_run(node, fits, dataset) for node, fits, dataset in runs]

    def _run_with_progress(
        self,
        start: Callable[[Callable[[tuple[Any, ...]], None] | None], list[tuple[str, Any, Any]]],
        on_progress: Callable[[Progress], None] | None,
    ) -> list[tuple[str, Any, Any]]:
        def report(event: tuple[Any, ...]) -> None:
            assert on_progress is not None
            if event[0] == "started":
                _, node, elements = event
                on_progress(Progress("started", node, tuple(elements)))
            else:
                _, node, fits, dataset = event
                run = _to_run(node, fits, dataset)
                on_progress(Progress("finished", node, tuple(fits), run))

        try:
            return start(report if on_progress else None)
        except BaseException as error:
            raw = getattr(error, "_runs", None)
            if raw is not None:
                del error._runs
                error.runs = _to_runs(raw)
            raise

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
        """Closes the session and its connections, once a call in hand returns: `stop` ends a tune
        sooner. Closing it again does nothing."""
        self._native.close()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_arguments: object) -> None:
        self.close()


def analyse(node: str, dataset_path: str | os.PathLike[str], element: str) -> dict[str, Fit]:
    """Analyses a recorded dataset, the folder at `dataset_path`, for one element, with no instrument."""
    path = os.fspath(dataset_path)
    fits = _native.analyse(_get_text(node, "node"), path, _get_text(element, "element"))
    return _to_fits(fits)


def _get_invalid_input(message: str) -> TunerError:
    return _get_error("invalid_input", f"invalid input: {message}")


def _get_error(kind: str, message: str) -> TunerError:
    error = TunerError(message)
    error.kind = kind
    return error


def _get_text(value: Any, name: str) -> str:
    if not isinstance(value, str):
        raise _get_invalid_input(f"{name} is {value!r}, not text")
    return value


def _get_names(value: Any, name: str) -> list[str]:
    if isinstance(value, (str, bytes)) or not isinstance(value, Sequence):
        raise _get_invalid_input(f"{name} is {value!r}, not a list of names")
    return [_get_text(item, f"an item of {name}") for item in value]


def _get_texts_by_name(value: Any, name: str) -> dict[str, str]:
    if not isinstance(value, Mapping):
        raise _get_invalid_input(f"{name} is {value!r}, not a mapping")
    return {
        _get_text(key, f"a name of {name}"): _get_text(item, f"{name}[{key!r}]")
        for key, item in value.items()
    }


def _get_value(value: Any, name: str) -> Any:
    if isinstance(value, Mapping):
        return dict(value)
    if not isinstance(value, str):
        raise _get_invalid_input(f"{name} is {value!r}, not JSON text or a mapping")
    try:
        return json.loads(value)
    except json.JSONDecodeError as error:
        raise _get_invalid_input(f"{name} is not JSON: {error}") from None


def _get_milliseconds(seconds: Any) -> int:
    if isinstance(seconds, bool) or not isinstance(seconds, numbers.Real):
        raise _get_invalid_input(f"the timeout is {seconds!r}, not a number of seconds")
    if not math.isfinite(seconds) or not 0 < round(seconds * 1000) <= MAX_TIMEOUT_MS:
        raise _get_invalid_input(f"the timeout is {seconds} s, not from 1 ms")
    return round(seconds * 1000)


def _to_fits(fits: dict[str, tuple[float, float | None]]) -> dict[str, Fit]:
    return {name: Fit(value, error) for name, (value, error) in fits.items()}


def _to_run(node: str, fits: dict[str, tuple[Any, ...]], dataset: Any) -> NodeRun:
    calibrated = {}
    failures = {}
    for element, result in fits.items():
        if result[0] == "fits":
            calibrated[element] = _to_fits(result[1])
        else:
            _, kind, message = result
            failures[element] = _get_error(kind, message)
    return NodeRun(node, to_dataset(dataset), calibrated, failures)


def _to_runs(runs: list[tuple[str, Any, Any]]) -> dict[str, NodeRun]:
    return {node: _to_run(node, fits, dataset) for node, fits, dataset in runs}
