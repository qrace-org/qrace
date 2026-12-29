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

"""Tests of which libraries NOTICE names, and with which texts."""

import pytest

from write_notice import is_apache, list_linked, read_texts, write_notice


@pytest.fixture
def make_library(tmp_path):
    """Makes a library in a folder of its own, with the licence files given."""

    def make(name: str, licence: str | None, files: dict[str, str]) -> dict:
        folder = tmp_path / name
        for file, text in ({"Cargo.toml": ""} | files).items():
            (folder / file).parent.mkdir(parents=True, exist_ok=True)
            (folder / file).write_text(text)
        manifest = str(folder / "Cargo.toml")
        return {
            "name": name,
            "version": "1.0.0",
            "license": licence,
            "authors": ["Ada <a@b.c>"],
            "manifest_path": manifest,
        }

    return make


@pytest.mark.parametrize(
    ("licence", "expected"),
    [
        ("Apache-2.0", True),
        ("MIT OR Apache-2.0", True),
        ("MIT/Apache-2.0", True),
        ("Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT", True),
        ("MIT", False),
        ("Apache-2.0 AND ISC", False),
        ("(MIT OR Apache-2.0) AND Unicode-3.0", False),
        (None, False),
    ],
)
def test_only_a_choice_of_apache_alone_needs_no_text(licence, expected):
    assert is_apache(licence) is expected


def test_the_texts_of_a_library_are_those_that_its_licence_asks_for(make_library):
    both = {"LICENSE-MIT": "mit", "LICENSE-APACHE": "apache"}
    assert read_texts(make_library("a", "MIT OR Apache-2.0", both)) == []
    assert read_texts(make_library("b", "MIT", {"LICENSE": "mit"})) == ["mit"]
    assert read_texts(make_library("c", None, {"ext/hdf5/COPYING": "hdf5"})) == ["hdf5"]
    assert read_texts(make_library("d", "MIT OR Apache-2.0", both | {"src/LICENSE-UNICODE": "unicode"})) == ["unicode"]
    assert read_texts(make_library("e", "Apache-2.0", both | {"NOTICE": "notice"})) == ["notice"]


def test_a_source_file_is_no_licence(make_library):
    assert read_texts(make_library("a", "MIT", {"LICENSE": "mit", "src/license.rs": "code"})) == ["mit"]


def test_a_library_without_a_file_gets_the_text_of_mit(make_library):
    [text] = read_texts(make_library("a", "MIT", {}))
    assert text.startswith("Copyright (c) Ada\n\nPermission is hereby granted")
    with pytest.raises(ValueError, match="b has no licence text"):
        read_texts(make_library("b", "ISC", {}))


def test_libraries_with_the_same_text_share_it(make_library):
    libraries = [make_library(name, "MIT", {"LICENSE": "the same"}) for name in ("a", "b")]
    notice = write_notice(libraries)
    assert notice.count("the same") == 1
    assert "  a 1.0.0\n  b 1.0.0\n\nthe same" in notice


def test_what_only_helps_to_build_is_left_out():
    packages = [
        _describe("own", source=None),
        _describe("used"),
        _describe("macro", kind="proc-macro"),
        _describe("tests"),
    ]
    dependencies = [_depend("used"), _depend("macro"), _depend("tests", kind="dev")]
    nodes = [{"id": "own", "deps": dependencies}] + [{"id": name, "deps": []} for name in ("used", "macro", "tests")]
    metadata = {"packages": packages, "resolve": {"nodes": nodes}, "workspace_members": ["own"]}
    assert [package["id"] for package in list_linked(metadata)] == ["used"]


def _describe(name: str, source: str | None = "registry", kind: str = "lib") -> dict:
    return {"id": name, "source": source, "targets": [{"kind": [kind]}]}


def _depend(name: str, kind: str | None = None) -> dict:
    return {"pkg": name, "dep_kinds": [{"kind": kind}]}
