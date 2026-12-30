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

"""Tests of finding the last commit that a release tested."""

import pytest

import find_tested

PLANNED = {"name": "tests / plan", "conclusion": "success"}
PASSED = {"name": "tests / go", "conclusion": "success"}
FAILED = {"name": "tests / r", "conclusion": "failure"}
RUNNING = {"name": "tests / r", "conclusion": None}
FAILED_BUILD = {"name": "Build on macos-arm64 / build", "conclusion": "failure"}


@pytest.mark.parametrize(
    ("jobs", "expected"),
    [
        ([PLANNED, PASSED, FAILED_BUILD], True),
        ([PASSED, FAILED], False),
        ([PASSED, RUNNING], False),
        ([PLANNED], False),
    ],
)
def test_only_tests_that_all_passed_count(jobs, expected):
    assert find_tested.have_tests_passed(jobs) is expected


def test_the_newest_tested_commit_before_this_one_is_printed(monkeypatch, capsys):
    jobs = {"3": [FAILED], "2": [PASSED], "1": [PASSED]}
    runs = [{"id": "4", "head_sha": "elsewhere"}, *({"id": id, "head_sha": f"commit{id}"} for id in jobs)]

    def answer(path: str) -> dict:
        return {"workflow_runs": runs} if "workflows" in path else {"jobs": jobs[path.split("/")[5]]}

    monkeypatch.setattr(find_tested, "ask_github", answer)
    monkeypatch.setattr(find_tested, "is_ancestor", lambda commit: commit != "elsewhere")

    assert find_tested.main("qrace-org/qrace") == 0
    assert capsys.readouterr().out == "commit2\n"
