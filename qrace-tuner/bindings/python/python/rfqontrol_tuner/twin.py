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

"""rfqontrol's twin: a chip behind an emulated cluster and SPI racks, to tune with no instrument."""

from __future__ import annotations

import json
from collections.abc import Mapping
from typing import TYPE_CHECKING, Any

from rfqontrol_tuner import _native
from rfqontrol_tuner._native import TunerError

if TYPE_CHECKING:
    from typing_extensions import Self


class Twin:
    """A running twin, whose instruments a session connects to as to real ones. Start one with `start`."""

    def __init__(self, native: _native.Twin) -> None:
        self._native = native

    @classmethod
    def start(
        cls,
        chip: str,
        wiring: str,
        *,
        format: str = "toml",
        cluster: str = "cluster",
        port: int = 0,
        seed: int | None = None,
        modules: Mapping[int, str] | None = None,
        idn: str | None = None,
    ) -> Twin:
        """Starts a twin on local ports, from the text of its chip and its wiring.

        `cluster` is the name the wiring gives the cluster; `port` the cluster's, 0 for a free one;
        `seed` what the noise starts from, in place of the chip's `noise_seed`; `modules` a module type
        ("qcm", "qcm-rf", "qrm", "qrm-rf" or "qtm") by slot; `idn` the answer to `*IDN?`.
        """
        for name, text in {
            "chip": chip,
            "wiring": wiring,
            "format": format,
            "cluster": cluster,
        }.items():
            if not isinstance(text, str):
                raise _get_invalid_input(f"{name} is {text!r}, not text")
        options: dict[str, Any] = {
            "format": format,
            "cluster": cluster,
            "port": _get_whole(port, "port"),
        }
        if seed is not None:
            options["seed"] = _get_whole(seed, "seed")
        if modules is not None:
            if not isinstance(modules, Mapping):
                raise _get_invalid_input(f"modules is {modules!r}, not a mapping")
            options["modules"] = {
                str(_get_whole(slot, "a slot")): kind for slot, kind in modules.items()
            }
        if idn is not None:
            options["idn"] = idn
        return cls(_native.Twin.start(chip, wiring, json.dumps(options)))

    @property
    def cluster_address(self) -> str:
        """The cluster's address, HOST:PORT, for a session's `clusters`."""
        return json.loads(self._native.get_addresses())["cluster"]

    @property
    def rack_addresses(self) -> dict[str, str]:
        """Each SPI rack's port by name, socket://HOST:PORT, for a session's `spi_port`."""
        return json.loads(self._native.get_addresses())["racks"]

    def stop(self) -> None:
        """Stops the twin: its instruments stop listening. Stopping it again does nothing."""
        self._native.stop()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_arguments: object) -> None:
        self.stop()


def _get_whole(value: Any, name: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        raise _get_invalid_input(f"{name} is {value!r}, not a whole number from 0")
    return value


def _get_invalid_input(message: str) -> TunerError:
    error = TunerError(f"invalid input: {message}")
    error.kind = "invalid_input"
    return error
