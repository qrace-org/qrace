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

from check_boundaries import check_boundaries
from tests.utils.repository import write_files


@pytest.mark.parametrize(
    ("name", "text"),
    [
        ("qrace-tuner/Cargo.toml", '[dependencies]\ncontrol = { path = "../qrace-control/crates/rust" }'),
        ("qrace-sdk/crates/circuit/src/lib.rs", 'include_str!("../examples/bell.qasm")'),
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
        ("qrace-tuner/Cargo.toml", '[dependencies]\nother = { path = "../../other" }', "outside the repository"),
        (
            "qrace-tuner/tests/chip.rs",
            '\ninclude_str!("../../qrace-control/tests/chip.json")',
            "qrace-tuner/tests/chip.rs:2: names a path into qrace-control",
        ),
    ],
)
def test_what_crosses_is_named(name, text, problem, tmp_path):
    write_files(tmp_path, {name: text})
    problems = check_boundaries(tmp_path)
    assert len(problems) == 1
    assert problem in problems[0]
