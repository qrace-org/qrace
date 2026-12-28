# This code is part of alqontrol.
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

"""A stand-in for a server that knows quantum computers: `crates/remote/stand-in`."""

import subprocess
from collections.abc import Iterator
from contextlib import contextmanager

from utils.files import ROOT


@contextmanager
def start_stand_in() -> Iterator[str]:
    """Runs a stand-in as long as a `with` lasts, and gives its URL."""
    command = ["cargo", "run", "--quiet", "--release", "--locked", "--package", "alqontrol-stand-in"]
    with subprocess.Popen(command, cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as process:
        assert process.stdin is not None and process.stdout is not None
        yield process.stdout.readline().strip()
        # It stops when its input ends.
        process.stdin.close()
