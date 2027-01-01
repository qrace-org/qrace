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

"""Writes the versions of a language's package, and what changed in each, from the changelog of qrace."""

import re

from notes import find_notes, link_to_repository, select_entries
from repositories import Repository

RELEASE = re.compile(r"^## \[(\d+\.\d+\.\d+)\] - (\d{4}-\d{2}-\d{2})$", re.MULTILINE)


def write_versions(changelog: str, repository: Repository, version: str) -> str:
    """Writes a section for each version that was released, the newest first.

    Args:
        changelog: The text of qrace's changelog.
        repository: The repository that the sections are for.
        version: The version that is made. A candidate comes first, without a date.

    Returns:
        The sections under the names that the versions have in the repository, and then the addresses of their releases.
    """
    dates = dict(RELEASE.findall(changelog))
    versions = list(dates) if version in dates else [version, *dates]
    sections = [_write_section(changelog, repository, name, dates.get(name, "")) for name in versions]
    links = [_link_to_release(repository, name) for name in versions]
    return "\n\n".join([*sections, "\n".join(links)])


def _write_section(changelog: str, repository: Repository, version: str, date: str) -> str:
    entries = select_entries(find_notes(changelog, version), repository.language)
    heading = f"## [{repository.make_tag(version)}]" + (f" - {date}" if date else "")
    text = entries or f"No change for {repository.language}."
    return f"{heading}\n\n{link_to_repository(text, f'v{version}')}"


def _link_to_release(repository: Repository, version: str) -> str:
    tag = repository.make_tag(version)
    return f"[{tag}]: https://github.com/qrace-org/{repository.name}/releases/tag/{tag}"
