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

"""Tests of the check that the components stay apart."""

import pytest

from check_boundaries import GATHERER, check_boundaries
from tests.utils.repository import write_files


@pytest.mark.parametrize(
    ("name", "text"),
    [
        ("qrace-tuner/Cargo.toml", '[dependencies]\ncontrol = { path = "../qrace-control/crates/rust" }'),
        (GATHERER, '[dependencies]\nqrace-tuner = { path = "../../../../qrace-tuner/crates/tuner", optional = true }'),
        ("qrace-sdk/crates/circuit/src/lib.rs", 'include_str!("../examples/bell.qasm")'),
        ("qrace-sdk/Cargo.toml", '[workspace]\nmembers = ["crates/*"]\n[dependencies]\nqrace-control-qasm = "2027.1"'),
        ("qrace-tuner/bindings/go/go.go", 'import "github.com/qrace-org/qrace-go/control"'),
        ("qrace-tuner/bindings/java/test.sh", "packages/io/github/qrace-org/qrace-control/$version/x.jar"),
        ("qrace-sdk/bindings/swift/Package.swift", 'dependencies: [.package(path: "../qrace-control")],'),
        (
            "qrace-cloud/Cargo.toml",
            '[dev-dependencies]\nqrace-control-bindgen = { path = "../qrace-control/crates/tools/bindgen" }',
        ),
        ("qrace-sdk/docs/design.md", "See [the backend](../../qrace-backend/README.md)."),
    ],
)
def test_what_is_allowed_passes(name, text, tmp_path):
    write_files(tmp_path, {name: text})
    assert check_boundaries(tmp_path) == []


@pytest.mark.parametrize(
    ("name", "text", "problem"),
    [
        (
            "qrace-control/Cargo.toml",
            '[dev-dependencies]\ntuner = { path = "../qrace-tuner/crates/tuner" }',
            "qrace-control may not depend on qrace-tuner",
        ),
        (
            "qrace-sdk/crates/provider/Cargo.toml",
            '[workspace.dependencies.jobs]\npath = "../../../qrace-backend/crates/jobs"',
            "qrace-sdk may not depend on qrace-backend",
        ),
        (
            "qrace-sdk/crates/cli/Cargo.toml",
            '[dependencies]\ntuner = { path = "../../../qrace-tuner/crates/tuner" }',
            "qrace-sdk may not depend on qrace-tuner",
        ),
        ("qrace-tuner/Cargo.toml", '[dependencies]\nother = { path = "../../other" }', "outside the repository"),
        (
            "qrace-cloud/bindings/go/cloud.go",
            'import "github.com/qrace-org/qrace-go/control/qblox"',
            "qrace-cloud may not depend on qrace-control",
        ),
        (
            "qrace-tuner/bindings/go/go.go",
            'import qrace "github.com/qrace-org/qrace-go"',
            "qrace-tuner may not depend on qrace-sdk",
        ),
        (
            "qrace-tuner/tests/chip.rs",
            '\ninclude_str!("../../qrace-control/tests/chip.json")',
            "qrace-tuner/tests/chip.rs:2: names a path into qrace-control",
        ),
        (
            "qrace-sdk/Cargo.toml",
            '[[test]]\nname = "run"\npath = "../qrace-backend/tests/run.rs"',
            "takes ../qrace-backend/tests/run.rs for its own",
        ),
        ("qrace-control/Cargo.toml", '[workspace]\nmembers = ["../qrace-tuner/crates/*"]', "for its own"),
        ("qrace-sdk/Cargo.toml", '[dependencies]\njobs = { git = "https://example.org/jobs" }', "by git"),
        (
            "qrace-sdk/Cargo.toml",
            '[target."cfg(unix)".dependencies]\nqrace-backend-jobs = "2027.1"',
            "qrace-sdk may not depend on qrace-backend-jobs",
        ),
        ("qrace-sdk/Cargo.toml", '[package]\nbuild = "../qrace-control/build.rs"', "for its own"),
        (
            "qrace-sdk/Cargo.toml",
            '[dependencies]\njobs = { package = "qrace-backend", version = "2027.1" }',
            "qrace-sdk may not depend on qrace-backend",
        ),
        (
            "qrace-sdk/pyproject.toml",
            '[tool.uv.sources]\ntuner = [{ path = "../qrace-tuner" }]',
            "qrace-sdk may not depend on qrace-tuner",
        ),
        ("qrace-tuner/test.sh", 'cd "$root/qrace-control/bindings"', "qrace-tuner/test.sh:1: names a path"),
        ("qrace-tuner/test.sh", "cd ../qrace-control", "names a path"),
        ("qrace-tuner/test.sh", "ls /work/qrace/qrace-control/bindings", "names a path"),
        ("qrace-tuner/build.rs", 'root.join("qrace-control").join("chip.json")', "names a path"),
        ("qrace-tuner/test.py", 'CHIPS = ROOT / "qrace-control" / "tests"', "names a path"),
    ],
)
def test_what_crosses_is_named(name, text, problem, tmp_path):
    write_files(tmp_path, {name: text})
    problems = check_boundaries(tmp_path)
    assert len(problems) == 1
    assert problem in problems[0]


def test_a_link_into_another_component_is_named(tmp_path):
    write_files(tmp_path, {"qrace-control/chip.json": "{}", "qrace-tuner/README.md": ""})
    (tmp_path / "qrace-tuner/chip.json").symlink_to("../qrace-control/chip.json")
    assert check_boundaries(tmp_path) == [
        "qrace-tuner/chip.json: links to ../qrace-control/chip.json, outside its component"
    ]
