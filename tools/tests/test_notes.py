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

"""Tests of what a release's page says."""

import pytest

from notes import find_notes, introduce, link_to_repository, select_entries

CHANGELOG = """# Changelog

## [Unreleased]

- What comes next.

## [2027.2.0] - 2027-02-01

### Added

- What is new.

## [2027.1.0] - 2027-01-10

- The first release.
"""


@pytest.mark.parametrize(
    ("version", "notes"),
    [
        ("2027.2.0", "### Added\n\n- What is new."),
        ("2027.1.0", "- The first release."),
        ("2027.1.0-rc.1", "- The first release."),
        ("2027.3.0-rc.1", "- What comes next."),
        ("2027.3.0", ""),
    ],
)
def test_a_release_has_the_notes_of_its_version(version, notes):
    assert find_notes(CHANGELOG, version) == notes


def test_a_release_without_a_date_has_no_notes():
    changelog = CHANGELOG.replace("2027-01-10", "RELEASE-DATE")
    assert find_notes(changelog, "2027.1.0") == ""
    assert find_notes(changelog, "2027.1.0-rc.1") == "- The first release."


def test_the_links_of_a_release_lead_to_its_files():
    notes = "[A page](./docs/page.md) and [a site](https://example.com)."
    assert link_to_repository(notes, "v2027.1.0") == (
        "[A page](https://github.com/qrace-org/qrace/blob/v2027.1.0/docs/page.md) and [a site](https://example.com)."
    )


def test_a_language_s_repository_has_the_entries_that_are_about_it():
    notes = """### Added

- **qrace-sdk** draws in colours,
  in Python and elsewhere.
- **qrace-control** in C++, Java and R reads a program.
- **qrace-sdk** and **qrace-tuner** in Go: every call takes a context.
- Go: one module has all.

### Fixed

- **qrace-control** in R stops a ramp."""

    assert (
        select_entries(notes, "Go")
        == """### Added

- **qrace-sdk** draws in colours,
  in Python and elsewhere.
- **qrace-sdk** and **qrace-tuner** in Go: every call takes a context.
- Go: one module has all."""
    )


def test_the_command_is_not_in_the_notes_of_a_language():
    notes = "- **qrace-sdk**: `qrace tuner` calibrates.\n- **qrace-sdk** sends a job with a token of a `qrace-cloud`.\n"
    assert select_entries(notes, "Swift") == "- **qrace-sdk** sends a job with a token of a `qrace-cloud`."


def test_a_language_s_notes_start_with_how_its_package_is_fetched():
    assert "go get github.com/qrace-org/qrace-go@v0.2701.2\n" in introduce("go", "2027.1.2")
    assert 'exact: "2027.1.2")\n' in introduce("swift", "2027.1.2")
