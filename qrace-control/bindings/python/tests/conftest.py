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

"""What the tests share: an emulated cluster to talk to."""

import os
import subprocess
from collections.abc import Callable, Iterator
from pathlib import Path

import pytest

# Names a path to the rfqontrol-emulator binary, overriding target/release in this repository.
EMULATOR_VARIABLE = "RFQONTROL_EMULATOR"
REPOSITORY = Path(__file__).resolve().parents[3]
LISTENING_PREFIX = "Emulated Qblox cluster listening on "
SERIAL_PORT_PREFIX = "Emulated SPI rack on serial port "


@pytest.fixture
def start_emulator() -> Iterator[Callable[..., str]]:
    """Starts emulated clusters that stop when the test ends; each call returns an address."""
    processes: list[subprocess.Popen] = []

    def start(*arguments: str) -> str:
        path = os.environ.get(EMULATOR_VARIABLE) or REPOSITORY / "target/release/rfqontrol-emulator"
        process = subprocess.Popen(
            [str(path), "qblox", "--port", "0", *arguments], stdout=subprocess.PIPE, text=True
        )
        processes.append(process)
        line = process.stdout.readline()
        assert line.startswith(LISTENING_PREFIX), f"the emulator said {line!r}"
        return line.removeprefix(LISTENING_PREFIX).strip()

    yield start
    for process in processes:
        process.kill()
        process.wait()


@pytest.fixture
def start_rack() -> Iterator[Callable[..., str]]:
    """Starts emulated SPI racks that stop when the test ends; each call returns a serial port."""
    processes: list[subprocess.Popen] = []

    def start(*arguments: str) -> str:
        path = os.environ.get(EMULATOR_VARIABLE) or REPOSITORY / "target/release/rfqontrol-emulator"
        process = subprocess.Popen(
            [str(path), "spirack", *arguments], stdout=subprocess.PIPE, text=True
        )
        processes.append(process)
        line = process.stdout.readline()
        assert line.startswith(SERIAL_PORT_PREFIX), f"the emulator said {line!r}"
        return line.removeprefix(SERIAL_PORT_PREFIX).strip()

    yield start
    for process in processes:
        process.kill()
        process.wait()


@pytest.fixture
def port(start_rack: Callable[..., str]) -> str:
    """The serial port of an emulated SPI rack with an S4g at address 2 and a D5a at address 4."""
    return start_rack()


@pytest.fixture
def address(start_emulator: Callable[..., str]) -> str:
    """The address of an emulated cluster with a QCM in slot 2 and a QRM in slot 4."""
    return start_emulator()
