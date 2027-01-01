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

"""What the tests share: an emulated cluster to talk to."""

import os
import subprocess
import sys
from collections.abc import Callable, Iterator
from pathlib import Path

import pytest

# Names a path to the qrace-instruments-emulator binary, overriding target/release in this repository.
EMULATOR_VARIABLE = "QRACE_INSTRUMENTS_EMULATOR"
REPOSITORY = Path(__file__).resolve().parents[3]
LISTENING_PREFIX = "Emulated Qblox cluster listening on "
SERIAL_PORT_PREFIX = "Emulated SPI rack on serial port "
SOCKET_PREFIX = "Emulated SPI rack on "
# A pseudo-terminal, which only Unix has, and a local TCP port.
RACK_TRANSPORTS = ["socket"] if sys.platform == "win32" else ["serial", "socket"]


@pytest.fixture
def start_emulator() -> Iterator[Callable[..., str]]:
    """Starts emulated clusters that stop when the test ends; each call returns an address."""
    processes: list[subprocess.Popen] = []

    def start(*arguments: str) -> str:
        path = os.environ.get(EMULATOR_VARIABLE) or REPOSITORY / "target/release/qrace-instruments-emulator"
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
    """Starts emulated SPI racks that stop when the test ends; each call returns a port.

    With `--tcp-port 0` among the arguments the port is a socket, `socket://127.0.0.1:<port>`.
    """
    processes: list[subprocess.Popen] = []

    def start(*arguments: str) -> str:
        path = os.environ.get(EMULATOR_VARIABLE) or REPOSITORY / "target/release/qrace-instruments-emulator"
        process = subprocess.Popen(
            [str(path), "spirack", *arguments], stdout=subprocess.PIPE, text=True
        )
        processes.append(process)
        line = process.stdout.readline()
        prefix = SOCKET_PREFIX if "--tcp-port" in arguments else SERIAL_PORT_PREFIX
        assert line.startswith(prefix), f"the emulator said {line!r}"
        return line.removeprefix(prefix).strip()

    yield start
    for process in processes:
        process.kill()
        process.wait()


@pytest.fixture(params=RACK_TRANSPORTS)
def port(request: pytest.FixtureRequest, start_rack: Callable[..., str]) -> str:
    """The port of an emulated SPI rack with an S4g at address 2 and a D5a at address 4.

    Each test that takes it runs on a serial port and on a socket.
    """
    return start_rack("--tcp-port", "0") if request.param == "socket" else start_rack()


@pytest.fixture
def address(start_emulator: Callable[..., str]) -> str:
    """The address of an emulated cluster with a QCM in slot 2 and a QRM in slot 4."""
    return start_emulator()
