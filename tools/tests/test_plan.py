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
import re
from pathlib import Path

import pytest

from commands import name_image, write_matrix, write_pipeline, write_rust_commands
from crates import COMPONENTS, Crate
from plan import LANGUAGES, TESTED_WITH_CONTROL, WRAPPED, Plan, plan_everything, plan_tests
from tests.utils.repository import make_crates, write_files

ROOT = Path(__file__).resolve().parents[2]
WITH_CONTROL = ("qrace-control", *TESTED_WITH_CONTROL)


@pytest.mark.parametrize(
    ("path", "crates"),
    [
        ("qrace-control/crates/qasm/src/lib.rs", {"qasm", "control", "control-ffi", "tuner", "tuner-ffi", "jobs"}),
        ("qrace-control/crates/twin/src/lib.rs", {"twin", "tuner"}),
        ("qrace-tuner/crates/fit/Cargo.toml", {"fit", "tuner", "tuner-ffi", "jobs"}),
        ("qrace-backend/crates/users/src/lib.rs", {"users"}),
        ("qrace-backend/Cargo.lock", {"jobs", "users"}),
        ("CHANGELOG.md", set()),
    ],
)
def test_code_needs_the_tests_of_all_that_is_built_on_it(path, crates, tmp_path):
    write_files(tmp_path, {})
    assert plan_tests([path], make_crates(), tmp_path).crates == crates


def test_a_changed_test_program_runs_alone(tmp_path):
    write_files(tmp_path, {})
    plan = plan_tests(["qrace-control/crates/qasm/tests/parse.rs"], make_crates(), tmp_path)
    assert (plan.crates, plan.tests, plan.languages) == (set(), {"qasm": {"parse"}}, {})


@pytest.mark.parametrize(
    ("path", "reader", "text", "crates"),
    [
        # A program of tests that takes in the tests of another crate.
        (
            "qrace-backend/crates/jobs/tests/common/mod.rs",
            "qrace-backend/crates/users/tests/tokens.rs",
            '#[path = "../../jobs/tests/common/mod.rs"]',
            {"jobs"},
        ),
        (
            "qrace-control/tests/reference/bell.qasm",
            "qrace-control/crates/qasm/tests/parse.rs",
            'include_str!("../../../tests/reference/bell.qasm")',
            set(),
        ),
        # Only the folder is named, in parts.
        (
            "qrace-control/tests/reference/bell.qasm",
            "qrace-control/crates/qasm/tests/parse.rs",
            'root.join("tests").join("reference").read_dir()',
            set(),
        ),
    ],
)
def test_a_file_needs_the_tests_that_read_it(path, reader, text, crates, tmp_path):
    write_files(tmp_path, {path: "", reader: text})
    plan = plan_tests([path], make_crates(), tmp_path)
    crate = {"tokens.rs": "users", "parse.rs": "qasm"}[reader.split("/")[-1]]
    assert (plan.crates, plan.tests) == (crates, {crate: {reader.split("/")[-1][:-3]}})


@pytest.mark.parametrize("component", COMPONENTS)
def test_the_page_of_every_component_needs_the_documentations_checks(component, tmp_path):
    write_files(tmp_path, {f"{component}/README.md": "# A page", "docs/src/index.md": "# Another"})
    assert plan_tests([f"{component}/README.md"], make_crates(), tmp_path).is_docs_changed


def test_a_page_that_is_a_test_needs_its_crate(tmp_path):
    page = "qrace-tuner/docs/src/tutorial.md"
    source = '#[doc = include_str!("../../../docs/src/tutorial.md")]'
    write_files(tmp_path, {page: "", "qrace-tuner/crates/fit/src/lib.rs": source})
    plan = plan_tests([page], make_crates(), tmp_path)
    assert plan.is_docs_changed
    assert "fit" in plan.crates


def test_data_needs_the_languages_that_read_it_in_all_components(tmp_path):
    chip = "qrace-control/crates/twin/examples/data/chip.toml"
    write_files(
        tmp_path,
        {
            chip: "",
            "qrace-control/bindings/ruby/test/twin_test.rb": "File.join(ROOT, 'crates', 'twin', 'examples', 'data')",
            "qrace-sdk/bindings/scripts/test.sh": 'cp "$control_dir/crates/twin/examples/data/chip.toml" .',
        },
    )
    languages = plan_tests([chip], make_crates(), tmp_path).languages
    assert languages["qrace-control"] == {"ruby"}
    assert languages["qrace-sdk"] == set(LANGUAGES)


@pytest.mark.parametrize(
    "path",
    ["qrace-tuner/bindings/ruby/generated/tuner/layer.rb", "qrace-tuner/crates/interface/c/include/tuner.h"],
)
def test_the_layers_are_compared_when_they_or_their_functions_change(path, tmp_path):
    write_files(tmp_path, {})
    plan = plan_tests([path], make_crates(), tmp_path)
    assert "tuner-ffi" in plan.crates or plan.tests == {"tuner-ffi": {"bindings"}}


@pytest.mark.parametrize("paths", [[".gitlab/checks.yml"], [f"qrace-sdk/{number}.json" for number in range(101)]])
def test_the_kinds_of_jobs_and_a_large_change_need_every_job(paths, tmp_path):
    crates = make_crates()
    assert plan_tests(paths, crates, tmp_path) == plan_everything(crates)


def test_a_folder_that_all_have_is_only_named_in_its_own_crate(tmp_path):
    fixture = "qrace-control/crates/qasm/tests/fixtures/gap.json"
    code = 'root.join("tests/fixtures").join(name)'
    readers = ("qrace-control/crates/qasm/tests/parse.rs", "qrace-control/crates/rust/tests/run.rs")
    write_files(tmp_path, {fixture: "", **dict.fromkeys(readers, code)})
    assert plan_tests([fixture], make_crates(), tmp_path).crates == {"qasm"}


@pytest.mark.parametrize(
    ("path", "languages"),
    [
        ("qrace-tuner/crates/tuner/src/lib.rs", {"qrace-tuner": {"python"}}),
        ("qrace-tuner/crates/interface/c/src/lib.rs", {"qrace-tuner": set(LANGUAGES)}),
        ("qrace-tuner/bindings/scripts/build-library.sh", {"qrace-tuner": set(LANGUAGES)}),
        ("qrace-control/bindings/scripts/build-library.sh", {name: set(LANGUAGES) for name in WITH_CONTROL}),
        ("qrace-control/crates/qasm/src/lib.rs", {name: {"python"} for name in WITH_CONTROL}),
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
    write_files(tmp_path, {})
    assert plan_tests([path], make_crates(), tmp_path).languages == languages


def test_slow_programs_are_left_out_of_the_other_tests(monkeypatch):
    monkeypatch.setattr("commands.SLOW_TESTS", {"qasm": ("print",)})
    crates = make_crates()
    jobs = write_rust_commands(plan_everything(crates), crates)
    assert "cargo test --locked -p qasm --lib --test parse" in jobs["qrace-control"]


@pytest.mark.parametrize(
    ("path", "needed"),
    [
        ("tools/book/prepare.py", {"docs", "tools"}),
        ("docs/src/drawings/system.svg", {"docs", "tools"}),
        ("qrace-backend/docs/drawings/job.svg", {"docs", "tools"}),
        ("docs/src/tutorial.md", {"docs", "qrace installed"}),
        ("tools/installed/check.sh", {"tools", "qrace installed"}),
    ],
)
def test_what_the_documentation_is_made_of_needs_its_checks(path, needed, tmp_path):
    write_files(tmp_path, {})
    plan = plan_tests([path], make_crates(), tmp_path)
    assert json.loads(write_pipeline(plan, make_crates())).keys() - {"include"} == needed


@pytest.mark.parametrize("is_everything_asked_for", [False, True])
def test_what_takes_long_waits_unless_everything_is_asked_for(is_everything_asked_for, monkeypatch):
    monkeypatch.setattr("commands.LONG_JOBS", (("qrace-control long", "qasm", "cargo test -- --ignored"),))
    crates = make_crates()
    plan = plan_everything(crates)
    plan.is_everything_asked_for = is_everything_asked_for
    jobs = json.loads(write_pipeline(plan, crates))
    waiting = {name for name, job in jobs.items() if name != "include" and job.get("when") == "manual"}
    assert waiting == (set() if is_everything_asked_for else {"qrace-control long", *LANGUAGES} - {"python"})


@pytest.mark.parametrize("is_everything_asked_for", [False, True])
def test_github_runs_what_does_not_wait_in_gitlab(is_everything_asked_for, monkeypatch):
    monkeypatch.setattr("commands.LONG_JOBS", (("qrace-control long", "qasm", "cargo test -- --ignored"),))
    crates = make_crates()
    plan = plan_everything(crates)
    plan.is_everything_asked_for = is_everything_asked_for
    rows = json.loads(write_matrix(plan, crates))["include"]
    pipeline = json.loads(write_pipeline(plan, crates))
    started = {name for name, job in pipeline.items() if name != "include" and "when" not in job}
    assert {row["name"] for row in rows} == started
    assert all(row["commands"] == "\n".join(pipeline[row["name"]]["script"]) for row in rows)


def test_the_cloud_is_tested_on_postgres_too_and_nothing_else_is():
    crates = {
        "cloud": Crate("cloud", "qrace-cloud", "qrace-cloud/crates/cloud", True),
        "users": Crate("users", "qrace-backend", "qrace-backend/crates/users", True),
    }
    plan = Plan(set(crates))
    pipeline = json.loads(write_pipeline(plan, crates))
    rows = {row["name"]: row for row in json.loads(write_matrix(plan, crates))["include"]}

    assert pipeline["qrace-cloud"]["services"] == [rows["qrace-cloud"]["postgres"]]
    assert "services" not in pipeline["qrace-backend"]
    assert not rows["qrace-backend"]["postgres"]
    *_, on_sqlite, on_postgres = pipeline["qrace-cloud"]["script"]
    assert on_postgres.endswith(f"@postgres:5432 {on_sqlite}")
    assert not re.search(r"://[^/@ ]*:[^/@ ]*@", on_postgres), "GitHub drops a list of jobs that has a password in it"


def test_the_pipeline_starts_in_the_image_that_is_built_now():
    text = "".join((ROOT / name).read_text() for name in (".gitlab-ci.yml", ".gitlab/checks.yml"))
    assert set(re.findall(r"(?m)^ *image: (.+)$", text)) == {name_image("base")}


def test_a_language_that_changed_alone_waits_for_no_one(tmp_path):
    write_files(tmp_path, {})
    crates = make_crates()
    jobs = json.loads(write_pipeline(plan_tests(["qrace-sdk/bindings/ruby/lib/circuit.rb"], crates, tmp_path), crates))
    assert "when" not in jobs["ruby"]


def test_a_pipeline_is_never_empty(tmp_path):
    pipeline = json.loads(write_pipeline(plan_tests([], make_crates(), tmp_path), make_crates()))
    assert list(pipeline) == ["include", "nothing to test"]
