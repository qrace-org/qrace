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

"""A library for Swift is packed with every system, and to the same file each time."""

import os
import zipfile

import pytest

from pack_bundle import SYSTEMS, main


@pytest.fixture(autouse=True)
def whole(monkeypatch):
    """Asks for whole packages, whatever whoever runs the tests has set."""
    monkeypatch.delenv("QRACE_IS_PARTIAL", raising=False)


def test_the_same_bundle_gives_the_same_file(tmp_path):
    first, second = tmp_path / "first.zip", tmp_path / "second.zip"
    main(_make_bundle(tmp_path / "one", SYSTEMS), str(first))
    bundle = _make_bundle(tmp_path / "two", reversed(SYSTEMS))
    os.utime(f"{bundle}/info.json", (1, 1_000_000_000))
    main(bundle, str(second))

    assert first.read_bytes() == second.read_bytes()
    names = zipfile.ZipFile(first).namelist()
    assert {"CQrace.artifactbundle/LICENSE", "CQrace.artifactbundle/linux-x86_64/libqrace.a"} < set(names)


def test_a_missing_system_is_refused_unless_the_package_is_partial(tmp_path, monkeypatch, capsys):
    bundle = _make_bundle(tmp_path, ["macos-arm64"])
    archive = tmp_path / "bundle.zip"

    with pytest.raises(SystemExit, match="not whole"):
        main(bundle, str(archive))
    assert "lacks the library for linux-x86_64" in capsys.readouterr().err
    assert not archive.exists()

    monkeypatch.setenv("QRACE_IS_PARTIAL", "1")
    assert main(bundle, str(archive)) == 0
    assert "lacks the library for linux-arm64" in capsys.readouterr().err


def _make_bundle(folder, systems):
    bundle = folder / "CQrace.artifactbundle"
    for system in systems:
        (bundle / system).mkdir(parents=True)
        (bundle / system / "libqrace.a").write_text(system)
    (bundle / "info.json").write_text("{}")
    return str(bundle)
