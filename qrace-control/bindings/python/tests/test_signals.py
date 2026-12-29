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

"""Waits for an instrument in a process that is sent signals over and over, as by a profiler."""

import socket
import subprocess
import sys
import textwrap

import pytest

INTERRUPTED_CONNECT = textwrap.dedent("""
    import signal, sys
    from qrace.control import ControlError
    from qrace.control.qblox import Cluster
    from qrace.control.spirack import SpiRack

    does_system_restart = sys.argv[2] == "restarted"
    signal.signal(signal.SIGALRM, lambda *_: None)
    signal.siginterrupt(signal.SIGALRM, not does_system_restart)
    signal.setitimer(signal.ITIMER_REAL, 0.02, 0.02)
    try:
        instrument = SpiRack if sys.argv[1].startswith("socket://") else Cluster
        instrument.connect(sys.argv[1], timeout=0.2)
    except ControlError as error:
        print(error.kind)
""")


@pytest.mark.skipif(sys.platform == "win32", reason="Windows has no such signals")
@pytest.mark.parametrize("prefix", ["", "socket://"])
@pytest.mark.parametrize("waits", ["restarted", "ended"])
def test_a_wait_times_out_though_signals_interrupt_it(prefix: str, waits: str) -> None:
    with socket.create_server(("127.0.0.1", 0)) as silent:
        address = f"{prefix}127.0.0.1:{silent.getsockname()[1]}"
        # In a process of its own, as a wait that goes on for ever can be ended no other way.
        connecting = subprocess.run(
            [sys.executable, "-c", INTERRUPTED_CONNECT, address, waits],
            capture_output=True,
            text=True,
            timeout=10,
        )

    assert "timeout" in connecting.stdout.lower(), connecting.stderr
