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

"""Prints what the changelog says of a release, for the release's page on GitHub.

uv run --project tools tools/release/notes.py <tag>
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REPOSITORY = "https://github.com/qrace-org/qrace"
sys.path.insert(0, str(ROOT / "tools"))

from version import read_version


def main(tag: str) -> int:
    """Prints the notes of a tag's release. Fails if there are none, or if the packages have another version."""
    version = tag.removeprefix("v")
    if version != read_version(ROOT):
        print(f"The tag is {tag}, and the packages have version {read_version(ROOT)}", file=sys.stderr)
        return 1
    notes = find_notes((ROOT / "CHANGELOG.md").read_text(), version)
    if not notes:
        print(f"CHANGELOG.md has no section [{version}] with a date", file=sys.stderr)
        return 1
    print(link_to_repository(notes, tag))
    return 0


def find_notes(changelog: str, version: str) -> str:
    """Finds the section of a version, which has a date once it is released.

    A candidate has the section of the version it is a candidate for, with a date or not yet.

    Args:
        changelog: The text of the changelog.
        version: The version, as 2027.1.0 or 2027.1.0-rc.1.

    Returns:
        The text under the section's heading, or an empty one if there is no such section.
    """
    release, _, candidate = version.partition("-")
    names = [release, "Unreleased"] if candidate else [release]
    date = "" if candidate else r" - \d{4}-\d{2}-\d{2}"
    for name in names:
        section = re.search(
            rf"^## \[{re.escape(name)}\]{date}.*?\n(.*?)(?=^## \[|\Z)", changelog, re.MULTILINE | re.DOTALL
        )
        if section:
            return section[1].strip()
    return ""


def link_to_repository(notes: str, tag: str) -> str:
    """Makes the links to files of the repository whole, since a release's page is not in it."""
    return notes.replace("](./", f"]({REPOSITORY}/blob/{tag}/")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
