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

uv run --project tools tools/release/notes.py <tag>              for qrace
uv run --project tools tools/release/notes.py <tag> go|swift     for the repository of that language
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REPOSITORY = "https://github.com/qrace-org/qrace"
sys.path.insert(0, str(ROOT / "tools"))

from version import make_go_version, read_version

DOCUMENTATION = "https://qrace-org.github.io/qrace/latest/sdk/reference"
LANGUAGES = ("Python", "JavaScript", "TypeScript", "Java", "C#", "C++", "Go", "R", "Swift", "Dart", "Ruby", "Rust", "C")
# An entry is about some languages alone if it names them first: "**qrace-sdk** in Go and Swift" or "Go:".
NAME = "|".join(re.escape(name) for name in LANGUAGES)
OF_LANGUAGES = re.compile(
    rf"- (?:(?:\*\*[\w-]+\*\*(?:, | and )?)+:? in )?((?:{NAME})(?:(?:, | and )(?:{NAME}))*)(?=[ :])"
)
# What is said of the command `qrace`, which is in no package of Go or Swift.
OF_COMMAND = re.compile(r"`qrace \w+`|`qrace` command|command `qrace`")


def main(tag: str, language: str = "") -> int:
    """Prints the notes of a tag's release, or of its package for a language. Fails if there are none, or if the packages have another version."""
    version = tag.removeprefix("v")
    if version != read_version(ROOT):
        print(f"The tag is {tag}, and the packages have version {read_version(ROOT)}", file=sys.stderr)
        return 1
    notes = find_notes((ROOT / "CHANGELOG.md").read_text(), version)
    if not notes:
        print(f"CHANGELOG.md has no section [{version}] with a date", file=sys.stderr)
        return 1
    if language:
        notes = f"{introduce(language, version)}\n\n{select_entries(notes, language.capitalize())}"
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


def introduce(language: str, version: str) -> str:
    """Writes how the package of a version is fetched in Go or Swift, and where its documentation is."""
    if language == "go":
        tag = make_go_version(version)
        start = f"qrace {version} for Go, where its version is `{tag}`:"
        code = f"```shell\ngo get github.com/qrace-org/qrace-go@{tag}\n```"
    else:
        start = f"qrace {version} for Swift:"
        code = f'```swift\n.package(url: "https://github.com/qrace-org/qrace-swift", exact: "{version}")\n```'
    documentation = f"[Documentation]({DOCUMENTATION}/{language}.html)"
    release = f"[The release of qrace]({REPOSITORY}/releases/tag/v{version})"
    return f"{start}\n\n{code}\n\n{documentation} · {release}"


def select_entries(notes: str, language: str) -> str:
    """Leaves out the entries about other languages alone or about the command, and the headings with nothing left under them."""
    sections = []
    for section in re.split(r"^(?=### )", notes, flags=re.MULTILINE):
        # An entry goes on in lines that are indented.
        parts = re.split(r"^(?=\S)", section, flags=re.MULTILINE)
        kept = [part for part in parts if _is_for(part, language)]
        if any(part.startswith("- ") for part in kept) or not section.startswith("### "):
            sections.append("".join(kept).strip())
    return "\n\n".join(section for section in sections if section)


def link_to_repository(notes: str, tag: str) -> str:
    """Makes the links to files of the repository whole, since a release's page is not in it."""
    return notes.replace("](./", f"]({REPOSITORY}/blob/{tag}/")


def _is_for(entry: str, language: str) -> bool:
    if entry.startswith("- ") and OF_COMMAND.search(entry):
        return False
    named = OF_LANGUAGES.match(entry)
    return named is None or language in re.split(", | and ", named[1])


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
