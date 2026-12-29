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

"""A small repository of two components, for the tests to change."""

import subprocess
from pathlib import Path

from crates import Crate


def make_crates() -> dict[str, Crate]:
    """Makes the crates of a control library, a tuner on it and a backend on both."""
    crates = [
        Crate("qasm", "qrace-control", "qrace-control/crates/qasm", True, tests=["parse", "print"]),
        Crate("control", "qrace-control", "qrace-control/crates/rust", True, tests=["run"], uses={"qasm"}),
        Crate("control-ffi", "qrace-control", "qrace-control/crates/interface/c", True, uses={"control"}),
        Crate("twin", "qrace-control", "qrace-control/crates/twin", True),
        Crate("fit", "qrace-tuner", "qrace-tuner/crates/fit", True),
        Crate("tuner", "qrace-tuner", "qrace-tuner/crates/tuner", True, uses={"control", "fit"}, tested_with={"twin"}),
        Crate("tuner-ffi", "qrace-tuner", "qrace-tuner/crates/interface/c", True, tests=["bindings"], uses={"tuner"}),
        Crate("jobs", "qrace-backend", "qrace-backend/crates/jobs", True, uses={"tuner"}),
        Crate("users", "qrace-backend", "qrace-backend/crates/users", True, tests=["tokens"]),
    ]
    return {crate.name: crate for crate in crates}


def write_files(root: Path, files: dict[str, str]) -> None:
    """Writes files, by their path from the root, and has git know them."""
    subprocess.run(["git", "init", "--quiet"], cwd=root, check=True)
    for name, text in files.items():
        file = root / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text, encoding="utf-8")
