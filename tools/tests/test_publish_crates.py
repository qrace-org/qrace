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

"""Which crates are published, and what is done when crates.io has had enough for now."""

import datetime
import io
import urllib.error
import urllib.request

import pytest

import publish_crates

# What crates.io answered on 2026-12-30.
REFUSAL = """\
error: failed to publish b v1.0.0 to registry at https://crates.io

Caused by:
  the remote server responded with an error (status 429 Too Many Requests): You have published too many new crates in a \
short period of time. Please try again after Wed, 30 Dec 2026 09:52:37 GMT and see https://crates.io/docs/rate-limits \
for more details.
"""
RETRY_TIME = datetime.datetime(2026, 12, 30, 9, 52, 37, tzinfo=datetime.UTC)
# Stands in for Cargo: "a" and "b" are to be published and "c" never is. crates.io takes one crate for each call.
CARGO = """\
#!/bin/sh
if [ "$1" = metadata ]; then
    echo '{"packages": [{"name": "a", "version": "1.0.0", "publish": null},
        {"name": "b", "version": "1.0.0", "publish": null}, {"name": "c", "version": "1.0.0", "publish": []}]}'
    exit
fi
echo "$@" >> "$FOLDER/calls"
for name in "$@"; do :; done
if [ -e "$FOLDER/fault" ]; then cat "$FOLDER/fault" >&2; exit 101; fi
if [ ! -e "$FOLDER/a" ]; then touch "$FOLDER/a"; [ "$name" = a ] || { cat "$FOLDER/refusal" >&2; exit 101; }; fi
touch "$FOLDER/$name"
"""


@pytest.fixture
def registry(tmp_path, monkeypatch):
    """A folder that has a file for each crate that is published, and what Cargo was called with in `calls`."""
    programs = tmp_path / "bin"
    programs.mkdir()
    (programs / "cargo").write_text(CARGO)
    (programs / "cargo").chmod(0o755)
    (tmp_path / "refusal").write_text(REFUSAL)
    monkeypatch.setenv("PATH", str(programs), prepend=":")
    monkeypatch.setenv("FOLDER", str(tmp_path))
    monkeypatch.setattr(publish_crates, "is_published", lambda name, _: (tmp_path / name).exists())
    return tmp_path


@pytest.fixture
def waits(monkeypatch):
    """The moments that were waited for, without waiting."""
    moments = []
    monkeypatch.setattr(publish_crates, "wait_until", moments.append)
    return moments


def test_it_waits_as_long_as_it_is_told_and_goes_on_with_what_is_left(registry, waits):
    assert publish_crates.publish_component(registry / "Cargo.toml") == 0

    assert waits == [RETRY_TIME + publish_crates.MARGIN]
    first, second = (registry / "calls").read_text().splitlines()
    assert first.endswith("--package a --package b")
    assert second.endswith("Cargo.toml --package b")


def test_what_is_published_is_left_out(registry, waits):
    (registry / "a").touch()
    (registry / "b").touch()

    assert publish_crates.publish_component(registry / "Cargo.toml") == 0

    assert not (registry / "calls").exists()


def test_any_other_fault_ends_it(registry, waits):
    (registry / "fault").write_text("error: no token found, please run `cargo login`\n")

    assert publish_crates.main(str(registry)) == 101

    assert waits == []
    assert len((registry / "calls").read_text().splitlines()) == 1


def test_a_wait_ends_at_its_moment(monkeypatch):
    sleeps = []
    monkeypatch.setattr(publish_crates.time, "sleep", sleeps.append)

    publish_crates.wait_until(datetime.datetime.now(datetime.UTC) - datetime.timedelta(seconds=1))

    assert sleeps == []


@pytest.mark.parametrize(("status", "is_there"), [(200, True), (404, False)])
def test_crates_io_is_asked_for_the_file_of_a_crate(monkeypatch, status, is_there):
    asked = []

    def answer(request, timeout):
        asked.append(request.full_url)
        if status != 200:
            raise urllib.error.HTTPError(request.full_url, status, "", {}, None)
        return io.BytesIO()

    monkeypatch.setattr(urllib.request, "urlopen", answer)

    assert publish_crates.is_published("a", "1.0.0-rc.1") is is_there
    assert asked == ["https://static.crates.io/crates/a/a-1.0.0-rc.1.crate"]


def test_only_the_components_asked_for_are_published(monkeypatch):
    published = []
    monkeypatch.setattr(
        publish_crates, "publish_component", lambda manifest: published.append(manifest.parent.name) or 0
    )
    assert publish_crates.main("checkout", "qrace-cloud") == 0
    assert published == ["qrace-cloud"]
    assert publish_crates.main("checkout") == 0
    assert published[1:] == list(publish_crates.COMPONENTS)
