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

"""Every component states one version, and is given the next with the others."""

import pytest
from utils.repository import write_files

from version import find_others, make_go_version, set_version

FILES = {
    "qrace-sdk/Cargo.toml": '[workspace.package]\nversion = "2027.1.0"',
    "qrace-control/package.json": '{"version": "2027.1.0"}',
    "qrace-tuner/go.md": "go get github.com/qrace-org/qrace-go@v0.2701.0",
    "CHANGELOG.md": "## 2026.12.0",
}


def test_another_version_is_found_with_its_place(tmp_path):
    write_files(tmp_path, {**FILES, "qrace-tuner/setup.py": 'name = "tuner"\nversion = "2026.12.0"'})

    assert find_others(tmp_path) == ["qrace-tuner/setup.py:2: 2026.12.0"]


def test_another_version_of_go_is_found(tmp_path):
    write_files(tmp_path, {**FILES, "qrace-tuner/go.md": "go get github.com/qrace-org/qrace-go@v0.2612.0"})

    assert find_others(tmp_path) == ["qrace-tuner/go.md:1: v0.2612.0"]


def test_all_get_the_next_version_but_the_changelog(tmp_path):
    write_files(tmp_path, FILES)

    set_version("2027.2.0-rc.1", tmp_path)

    assert find_others(tmp_path) == []
    assert '"2027.2.0-rc.1"' in (tmp_path / "qrace-control/package.json").read_text()
    assert (tmp_path / "qrace-tuner/go.md").read_text().endswith("@v0.2702.0-rc.1")
    assert (tmp_path / "CHANGELOG.md").read_text() == "## 2026.12.0"


@pytest.mark.parametrize(
    ("version", "go_version"),
    [
        ("2027.1.0", "v0.2701.0"),
        ("2027.1.1", "v0.2701.1"),
        ("2027.2.0", "v0.2702.0"),
        ("2028.1.0", "v0.2801.0"),
        ("2027.1.0-rc.5", "v0.2701.0-rc.5"),
    ],
)
def test_go_has_the_year_in_the_second_number(version, go_version):
    assert make_go_version(version) == go_version


def test_what_is_no_version_is_refused(tmp_path):
    with pytest.raises(SystemExit, match="is no version"):
        set_version("v2", tmp_path)
