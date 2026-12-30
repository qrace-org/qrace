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

"""What is sent to Maven Central, and what its answers make of a release."""

import io
import json
import tarfile
import urllib.error
import urllib.request
import zipfile

import pytest

import maven_central

PACKAGE = "io/github/qrace-org/qrace/1.0/qrace-1.0"


@pytest.fixture
def archive(tmp_path):
    """A repository of one package, packed as a release has it."""
    path = tmp_path / "qrace-java-1.0.tar.gz"
    names = [f"{PACKAGE}.jar", f"{PACKAGE}.jar.sha1", f"{PACKAGE}.pom", f"{PACKAGE}.pom.md5"]
    names += ["io/github/qrace-org/qrace/maven-metadata.xml", "io/github/qrace-org/qrace/maven-metadata.xml.sha1"]
    with tarfile.open(path, "w:gz") as repository:
        for name in names:
            content = name.encode()
            member = tarfile.TarInfo(f"qrace-java-1.0/{name}")
            member.size = len(content)
            repository.addfile(member, io.BytesIO(content))
    return path


def test_a_bundle_has_the_packages_with_a_signature_for_each_file(archive):
    bundle = maven_central.make_bundle(archive, lambda content: b"signed " + content)

    with zipfile.ZipFile(io.BytesIO(bundle)) as files:
        assert sorted(files.namelist()) == [
            f"{PACKAGE}.jar",
            f"{PACKAGE}.jar.asc",
            f"{PACKAGE}.jar.sha1",
            f"{PACKAGE}.pom",
            f"{PACKAGE}.pom.asc",
            f"{PACKAGE}.pom.md5",
        ]
        assert files.read(f"{PACKAGE}.pom.asc") == f"signed {PACKAGE}.pom".encode()


@pytest.mark.parametrize(("last_state", "exit_code"), [("PUBLISHING", 0), ("PUBLISHED", 0), ("FAILED", 1)])
def test_a_release_waits_for_what_central_decides(monkeypatch, last_state, exit_code):
    states = iter(["PENDING", "VALIDATING", last_state])
    monkeypatch.setattr(maven_central, "SECONDS_BETWEEN_LOOKS", 0)
    monkeypatch.setattr(maven_central, "_post", lambda *_: json.dumps({"deploymentState": next(states)}).encode())

    assert maven_central.wait_until_published("an-id", "Bearer token") == exit_code


def test_a_release_goes_on_waiting_when_central_does_not_answer_once(monkeypatch):
    answers = iter([TimeoutError(), json.dumps({"deploymentState": "PUBLISHED"}).encode()])

    def answer(*_):
        reply = next(answers)
        if isinstance(reply, Exception):
            raise reply
        return reply

    monkeypatch.setattr(maven_central, "SECONDS_BETWEEN_LOOKS", 0)
    monkeypatch.setattr(maven_central, "_post", answer)

    assert maven_central.wait_until_published("an-id", "Bearer token") == 0


@pytest.mark.parametrize(("code", "is_published"), [(200, True), (404, False)])
def test_a_job_that_is_run_again_finds_what_is_published(monkeypatch, archive, code, is_published):
    def open_url(request, timeout):
        assert request.full_url == f"https://repo1.maven.org/maven2/{PACKAGE}.pom"
        if code != 200:
            raise urllib.error.HTTPError(request.full_url, code, "", None, None)
        return io.BytesIO()

    monkeypatch.setattr(urllib.request, "urlopen", open_url)

    assert maven_central.is_published(archive) == is_published
