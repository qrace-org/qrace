# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Replays the corpus against the Python API and the Rust one, and reports what differs

Run from the repository root, with the Rust binary built:

    cargo build --release -p bcc
    uv run python -m tests.parity.run target/release/bcc

Each backend serves the devices system_test and sim_1q from a folder of its own, with the
test keys and a mock MSS, and is sent the corpus of corpus.py. Compared are each answer's
status, headers and body, the events sent to MSS, the paths MSS was connected on and the
rows left in the database, with ids and times masked. It prints each difference and exits
with 1 if there is any; `--save FILE` keeps both recordings.
"""

import argparse
import json
import sys
import tempfile
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any, Dict, List

from .corpus import run_all
from .harness import Backend

PYTHON_API = [sys.executable, "-m", "main", "serve"]


def record(command: List[str], base: datetime) -> Dict[str, Any]:
    """Records one backend's answers to the corpus

    Args:
        command: the command that serves the API
        base: the midnight that bookings are made after

    Returns:
        the recording
    """
    with tempfile.TemporaryDirectory(prefix="bcc-parity-") as folder:
        backend = Backend(command, Path(folder))
        try:
            return run_all(backend, base)
        finally:
            backend.stop()


def compare(python: Dict[str, Any], rust: Dict[str, Any]) -> List[str]:
    """Lists the differences between two recordings

    Args:
        python: the Python backend's
        rust: the Rust backend's

    Returns:
        a description of each difference
    """
    differences = []
    ours = {index: item for index, item in enumerate(rust["requests"])}
    for index, theirs in enumerate(python["requests"]):
        mine = ours.get(index)
        if mine != theirs:
            differences.append(
                f"{theirs['label']}\n  python: {_show(theirs)}\n  rust:   {_show(mine)}"
            )
    for name in ("events", "paths"):
        if python[name] != rust[name]:
            differences.append(_show_lists(name, python[name], rust[name]))
    for table, rows in python["rows"].items():
        if rows != rust["rows"][table]:
            differences.append(_show_lists(table, rows, rust["rows"][table]))
    return differences


def _show(item: Any) -> str:
    if item is None:
        return "nothing"
    return f"{item['status']} {item['headers']} {item['body'][:600]!r}"


def _show_lists(name: str, python: List[str], rust: List[str]) -> str:
    only_python = [item for item in python if item not in rust]
    only_rust = [item for item in rust if item not in python]
    return (
        f"{name}: {len(python)} from python, {len(rust)} from rust\n"
        f"  only python: {only_python[:5]}\n  only rust: {only_rust[:5]}"
    )


def main() -> int:
    """Records both backends and prints their differences

    Returns:
        the exit status: 0 if there is none
    """
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("bcc", help="the Rust bcc binary")
    parser.add_argument("--save", type=Path, help="write both recordings here")
    args = parser.parse_args()
    later = datetime.now(timezone.utc) + timedelta(days=30)
    base = later.replace(hour=0, minute=0, second=0, microsecond=0)
    python = record(PYTHON_API, base)
    rust = record([str(Path(args.bcc).resolve()), "serve"], base)
    if args.save:
        args.save.write_text(json.dumps({"python": python, "rust": rust}, indent=1))
    differences = compare(python, rust)
    print("\n".join(differences))
    print(f"{len(python['requests'])} requests, {len(differences)} differences")
    return 1 if differences else 0


if __name__ == "__main__":
    sys.exit(main())
