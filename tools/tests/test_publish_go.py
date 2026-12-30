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

"""The Go module's repository holds what the archive of a release holds, under the tag that Go looks for."""

import subprocess
import tarfile

import pytest

from publish_go import LIBRARIES, MODULE, SYSTEMS, main

WHOLE = ["go.mod", *(f"{library}_{system}" for library in LIBRARIES for system in SYSTEMS)]


@pytest.fixture(autouse=True)
def author(monkeypatch):
    """Gives git someone to name in a commit, and none of the settings of who runs the tests."""
    monkeypatch.setenv("GIT_CONFIG_GLOBAL", "/dev/null")
    for name in ("GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "GIT_COMMITTER_NAME", "GIT_COMMITTER_EMAIL"):
        monkeypatch.setenv(name, "ada@example.com")


@pytest.fixture
def clone(tmp_path):
    """Makes a clone that holds the release 2027.1.0."""
    clone = str(tmp_path / "clone")
    subprocess.run(["git", "init", "--quiet", clone], check=True)
    assert main(_pack(tmp_path, "2027.1.0", [*WHOLE, "old.go"]), clone) == 0
    return clone


def test_a_release_takes_the_place_of_the_one_before(tmp_path, clone, capsys):
    assert main(_pack(tmp_path, "2027.2.0", [*WHOLE, "new.go"]), clone) == 0

    assert set(_git(clone, "ls-files").split()) == {*WHOLE, "new.go"}
    assert _git(clone, "tag").split() == ["v0.2701.0", "v0.2702.0"]
    assert _git(clone, "log", "-1", "--format=%s") == "qrace 2027.2.0 as v0.2702.0\n"
    assert "push --atomic origin HEAD v0.2702.0" in capsys.readouterr().out


def test_a_release_that_is_there_is_left_alone(tmp_path, clone):
    assert main(_pack(tmp_path, "2027.1.0", WHOLE), clone) == 0

    _check_unchanged(clone)


@pytest.mark.parametrize(
    ("names", "missing"),
    [
        (
            [name for name in WHOLE if "linux_amd64" not in name],
            "tuner/internal/native/libqrace_tuner_ffi_linux_amd64.so",
        ),
        ([name for name in WHOLE if name.startswith(("go.mod", "internal"))], "cloud"),
    ],
)
def test_an_archive_that_is_not_whole_is_refused(names, missing, tmp_path, clone, capsys):
    with pytest.raises(SystemExit, match="not whole"):
        main(_pack(tmp_path, "2027.2.0", names), clone)

    assert f"{missing} is missing" in capsys.readouterr().err
    _check_unchanged(clone)


def test_a_partial_archive_may_lack_libraries_but_no_component(tmp_path, clone, capsys):
    linux = [name for name in WHOLE if "darwin" not in name]
    assert main(_pack(tmp_path, "2027.2.0", linux), clone, "--partial") == 0
    assert "internal/native/libqrace_ffi_darwin_arm64.dylib is missing" in capsys.readouterr().err

    with pytest.raises(SystemExit, match="not whole"):
        main(_pack(tmp_path, "2027.3.0", ["go.mod"]), clone, "--partial")


def test_a_damaged_archive_leaves_the_clone_as_it_was(tmp_path, clone):
    archive = tmp_path / "qrace-go-2027.2.0.tar.gz"
    _pack(tmp_path, "2027.2.0", WHOLE)
    archive.write_bytes(archive.read_bytes()[:-100])

    with pytest.raises(SystemExit, match="cannot be unpacked"):
        main(str(archive), clone)

    _check_unchanged(clone)


def test_a_file_without_a_version_in_its_name_is_refused(tmp_path, clone):
    with pytest.raises(SystemExit, match="is not named"):
        main(_pack(tmp_path, "2027.2.0 (1)", WHOLE), clone)

    _check_unchanged(clone)


def test_a_file_that_is_not_committed_is_not_lost(tmp_path, clone):
    (tmp_path / "clone/notes.txt").write_text("mine")

    with pytest.raises(SystemExit, match="not committed"):
        main(_pack(tmp_path, "2027.2.0", WHOLE), clone)

    assert (tmp_path / "clone/notes.txt").read_text() == "mine"


def test_the_repository_of_something_else_is_refused(tmp_path, clone):
    (tmp_path / "clone/go.mod").write_text(f"{MODULE}/control\n")
    _git(clone, "commit", "--quiet", "--all", "--message", "Hold another module")
    with pytest.raises(SystemExit, match="something else"):
        main(_pack(tmp_path, "2027.2.0", WHOLE), clone)

    with pytest.raises(SystemExit, match="no clone"):
        main(_pack(tmp_path, "2027.2.0", WHOLE), str(tmp_path))


def _pack(folder, version, names):
    archive = folder / f"qrace-go-{version}.tar.gz"
    with tarfile.open(archive, "w:gz") as packed:
        for name in names:
            (folder / "file").write_text(f"{MODULE}\n" if name == "go.mod" else name)
            packed.add(folder / "file", f"qrace-go/{name}")
    return str(archive)


def _check_unchanged(clone):
    assert set(_git(clone, "ls-files").split()) == {*WHOLE, "old.go"}
    assert _git(clone, "status", "--porcelain") == ""
    assert _git(clone, "tag").split() == ["v0.2701.0"]


def _git(clone, *arguments):
    return subprocess.run(["git", "-C", clone, *arguments], check=True, capture_output=True, text=True).stdout
