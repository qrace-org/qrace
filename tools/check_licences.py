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

"""Checks that every source file says whose it is and under which licence.

uv run --project tools tools/check_licences.py
"""

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

SOURCES = [
    "rs",
    "py",
    "pyi",
    "sh",
    "c",
    "h",
    "hpp",
    "cpp",
    "js",
    "mjs",
    "ts",
    "mts",
    "cs",
    "java",
    "kts",
    "go",
    "swift",
    "rb",
    "gemspec",
    "dart",
    "R",
    "Rd",
]

HEADER = "This code is part of "


def main() -> int:
    """Prints the files without the licence's header, and fails if there are any."""
    missing = [name for name in _list_sources() if not _has_header(ROOT / name)]
    for name in missing:
        print(f"{name}: has no licence header")
    print(f"{len(missing)} files without a licence header")
    return 1 if missing else 0


def _list_sources() -> list[str]:
    patterns = [f"*.{ending}" for ending in SOURCES]
    command = ["git", "ls-files", "--cached", "--others", "--exclude-standard", *patterns]
    return subprocess.run(command, cwd=ROOT, check=True, capture_output=True, text=True).stdout.splitlines()


def _has_header(file: Path) -> bool:
    return not file.is_file() or HEADER in file.read_text(encoding="utf-8")[:1000]


if __name__ == "__main__":
    sys.exit(main())
