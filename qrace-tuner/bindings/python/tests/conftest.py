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

"""What the tests share: the twin of the two-transmon test chip, and sessions of it."""

from __future__ import annotations

from collections.abc import Callable, Iterator
from pathlib import Path
from typing import Any

import pytest
from rfqontrol.qblox import HardwareConfig
from rfqontrol.twin import Chip, Twin, Wiring
from rfqontrol_tuner import DeviceConfig, NodeConfig, Session

REPOSITORY = Path(__file__).resolve().parents[3]
CHIP = REPOSITORY / "crates/rfqontrol-tuner/tests/chips/two_transmons"
DATA = REPOSITORY / "crates/rfqontrol-tuner/tests/data"
CLUSTER = "cluster0"


@pytest.fixture
def twin() -> Iterator[Twin]:
    """rfqontrol's twin of the two-transmon test chip, stopped when the test ends."""
    chip = Chip.from_file(CHIP / "chip.toml")
    wiring = Wiring.from_file(CHIP / "wiring.toml")
    with Twin.start(chip, wiring, cluster=CLUSTER) as started:
        yield started


@pytest.fixture
def open_session(twin: Twin) -> Iterator[Callable[..., Session]]:
    """Opens sessions of the twin's qubits, closed when the test ends; each argument overrides one."""
    sessions: list[Session] = []

    def open_one(**arguments: Any) -> Session:
        fields: dict[str, Any] = {
            "qubits": ["q06"],
            "device_config": DeviceConfig.from_file(CHIP / "device_config.toml"),
            "node_config": NodeConfig.from_file(CHIP / "node_config.toml"),
            "hardware_config": HardwareConfig.from_file(CHIP / "hardware.json"),
            "clusters": {CLUSTER: twin.cluster_address},
        }
        session = Session.open(**{**fields, **arguments})
        sessions.append(session)
        return session

    yield open_one
    for session in sessions:
        session.close()


def read(name: str) -> str:
    return (CHIP / name).read_text()
