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

"""Checks that every component states the same version, or gives them all another one.

uv run --project tools tools/version.py [new version]
"""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# The version of qrace is the one that this manifest states.
MANIFEST = "qrace-sdk/Cargo.toml"

VERSION = re.compile(r"(?<!\d)20\d\d\.\d{1,2}\.\d+(?:-rc\.\d+)?\b")

# What make_go_version makes of one.
GO_VERSION = re.compile(r"\bv0\.\d{4}\.\d+(?:-rc\.\d+)?\b")

# Changelogs tell of other versions, locks of other programs', and what was recorded keeps what it had.
IGNORED = re.compile(r"CHANGELOG\.md$|(^|/)fixtures/|^tools/|\.lock$|NOTICE$")


def main(arguments: list[str]) -> int:
    """Sets the version that is given, and prints the lines that state another than qrace's."""
    if arguments:
        set_version(arguments[0], ROOT)
    others = find_others(ROOT)
    print("\n".join(others + [f"{len(others)} lines with another version than {read_version(ROOT)}"]))
    return 1 if others else 0


def read_version(root: Path) -> str:
    """Reads the version of qrace."""
    return tomllib.loads((root / MANIFEST).read_text())["workspace"]["package"]["version"]


def make_go_version(version: str) -> str:
    """Makes the version that the Go module has: v0.2701.0 for 2027.1.0.

    Go wants the first number of a version in the path of a module, from 2 on, so every import would change each January.
    """
    release, dash, candidate = version.partition("-")
    year, number, fix = release.split(".")
    return f"v0.{year[2:]}{number:0>2}.{fix}{dash}{candidate}"


def set_version(version: str, root: Path) -> None:
    """Writes a version wherever the one before it stands, but for the locks, which their tools write."""
    if not VERSION.fullmatch(version):
        raise SystemExit(f"{version} is no version: write it as 2027.1.0 or 2027.1.0-rc.1")
    before = read_version(root)
    go_before, go_version = make_go_version(before), make_go_version(version)
    for file, text in _read_files(root):
        after = VERSION.sub(lambda found: version if found[0] == before else found[0], text)
        after = GO_VERSION.sub(lambda found: go_version if found[0] == go_before else found[0], after)
        if after != text:
            file.write_text(after)


def find_others(root: Path) -> list[str]:
    """Finds the lines that state another version than that of qrace."""
    version = read_version(root)
    own = (version, make_go_version(version))
    return [
        f"{file.relative_to(root)}:{number}: {found}"
        for file, text in _read_files(root)
        for number, line in enumerate(text.splitlines(), start=1)
        for found in VERSION.findall(line) + GO_VERSION.findall(line)
        if found not in own
    ]


def _read_files(root: Path) -> list[tuple[Path, str]]:
    listed = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard"],
        cwd=root,
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    files = [root / name for name in listed.splitlines() if not IGNORED.search(name)]
    texts = []
    for file in files:
        if file.is_file() and not file.is_symlink():
            try:
                texts.append((file, file.read_text()))
            except UnicodeDecodeError:
                continue
    return texts


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
