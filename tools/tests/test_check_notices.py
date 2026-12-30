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

"""Tests of the check of what a release's packages have beside their code."""

import io
import tarfile
import zipfile

import pytest

from check_notices import check_package

NOTICE = b"whose code this is"
COMPLETE = {"qrace/LICENSE": b"licence", "qrace/NOTICE": NOTICE}


def make_zip(files: dict[str, bytes]) -> bytes:
    """Packs files as a wheel, a jar and a package of .NET are."""
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w") as archive:
        for name, content in files.items():
            archive.writestr(name, content)
    return buffer.getvalue()


def make_tar(files: dict[str, bytes]) -> bytes:
    """Packs files as the other packages are."""
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w:gz") as archive:
        for name, content in files.items():
            member = tarfile.TarInfo(name)
            member.size = len(content)
            archive.addfile(member, io.BytesIO(content))
    return buffer.getvalue()


@pytest.mark.parametrize(
    ("name", "pack"),
    [
        ("qrace.whl", make_zip),
        ("Qrace.nupkg", make_zip),
        ("CQrace.artifactbundle.zip", make_zip),
        ("qrace.tar.gz", make_tar),
        ("qrace.tgz", make_tar),
        ("qrace.gem", lambda files: make_tar({"metadata.gz": b"", "data.tar.gz": make_tar(files)})),
        ("qrace-java.tar.gz", lambda files: make_tar({"io/qrace.pom": b"", "io/qrace.jar": make_zip(files)})),
    ],
)
def test_each_kind_of_package_is_looked_into(name, pack):
    assert check_package(name, pack(COMPLETE), NOTICE) == []
    assert len(check_package(name, pack({"qrace/code": b""}), NOTICE)) == 2


def test_an_old_notice_does_not_count():
    package = make_zip(COMPLETE | {"qrace/NOTICE": b"an old one"})
    assert check_package("qrace.whl", package, NOTICE) == ["qrace.whl: has no NOTICE, or another one"]


def test_every_jar_needs_them():
    package = make_tar({"a.jar": make_zip(COMPLETE), "b.jar": make_zip({"LICENSE": b"licence"})})
    problems = check_package("qrace-java.tar.gz", package, NOTICE)
    assert problems == ["qrace-java.tar.gz: b.jar: has no NOTICE, or another one"]
