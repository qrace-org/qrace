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

"""Tests of which tests a change needs."""

import json

import pytest

from commands import write_pipeline, write_rust_commands
from plan import LANGUAGES, WRAPPED, plan_everything, plan_tests
from tests.utils.repository import make_crates, write_files


@pytest.mark.parametrize(
    ("path", "crates"),
    [
        ("qrace-control/crates/qasm/src/lib.rs", {"qasm", "control", "control-ffi", "tuner", "tuner-ffi", "jobs"}),
        ("qrace-control/crates/twin/src/lib.rs", {"twin", "tuner"}),
        ("qrace-tuner/crates/fit/Cargo.toml", {"fit", "tuner", "tuner-ffi", "jobs"}),
        ("qrace-backend/crates/users/src/lib.rs", {"users"}),
        ("qrace-backend/Cargo.lock", {"jobs", "users"}),
        ("qrace-control/CHANGELOG.md", set()),
    ],
)
def test_code_needs_the_tests_of_all_that_is_built_on_it(path, crates, tmp_path):
    assert plan_tests([path], make_crates(), tmp_path).crates == crates


def test_a_changed_test_program_runs_alone(tmp_path):
    plan = plan_tests(["qrace-control/crates/qasm/tests/parse.rs"], make_crates(), tmp_path)
    assert (plan.crates, plan.tests, plan.languages) == (set(), {"qasm": {"parse"}}, {})


def test_data_needs_the_crates_that_read_it(tmp_path):
    write_files(
        tmp_path,
        {
            "qrace-backend/crates/users/tests/tokens.rs": '#[path = "../../jobs/tests/common/mod.rs"]',
            "qrace-control/crates/rust/tests/run.rs": 'include_str!("../../../tests/reference/bell.qasm")',
        },
    )
    crates = make_crates()
    assert plan_tests(["qrace-backend/crates/jobs/tests/common/mod.rs"], crates, tmp_path).crates == {"jobs", "users"}
    assert plan_tests(["qrace-control/tests/reference/bell.qasm"], crates, tmp_path).crates == {"control"}


@pytest.mark.parametrize(
    ("path", "languages"),
    [
        ("qrace-tuner/crates/tuner/src/lib.rs", {"qrace-tuner": {"python"}}),
        ("qrace-tuner/crates/interface/c/src/lib.rs", {"qrace-tuner": set(LANGUAGES)}),
        ("qrace-tuner/bindings/scripts/build-library.sh", {"qrace-tuner": set(LANGUAGES)}),
        ("qrace-sdk/bindings/ruby/lib/circuit.rb", {"qrace-sdk": {"ruby"}}),
        ("qrace-sdk/docs/src/reference/go.md", {"qrace-sdk": {"go"}}),
        (
            "qrace-control/bindings/go/twin/twin.go",
            {"qrace-control": {"go"}, "qrace-tuner": {"go"}, "qrace-sdk": {"go"}},
        ),
        ("tools/toolchains/Dockerfile", {wrapped: set(LANGUAGES) for wrapped in WRAPPED}),
    ],
)
def test_languages_run_where_their_functions_or_files_change(path, languages, tmp_path):
    assert plan_tests([path], make_crates(), tmp_path).languages == languages


def test_slow_programs_get_jobs_of_their_own(monkeypatch, tmp_path):
    monkeypatch.setattr("commands.SLOW_TESTS", {"qasm": ("print",)})
    crates = make_crates()
    jobs = write_rust_commands(plan_everything(crates), crates)
    assert jobs["qrace-control print"] == ["cargo test --locked -p qasm --test print"]
    assert "cargo test --locked -p qasm --lib --test parse" in jobs["qrace-control"]


def test_a_pipeline_is_never_empty(tmp_path):
    pipeline = json.loads(write_pipeline(plan_tests([], make_crates(), tmp_path), make_crates()))
    assert list(pipeline) == ["include", "nothing to test"]
