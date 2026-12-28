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

"""The examples of the repository run as their pages say."""

import subprocess
import sys
from pathlib import Path

MINIMAL_BACKEND = Path(__file__).parents[3] / "examples" / "minimal-backend"


def test_the_minimal_backend_runs_what_is_sent_to_it() -> None:
    """The check that every language's backend passes."""
    check, backend = MINIMAL_BACKEND / "check.py", MINIMAL_BACKEND / "python" / "backend.py"
    subprocess.run([sys.executable, check, sys.executable, backend], check=True)
