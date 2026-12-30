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

"""Prints the last commit before this one whose tests all passed in a release, so that only what changed since is tested.

uv run --project tools tools/release/find_tested.py <owner>/<repository>

It asks GitHub with `gh`, and prints nothing if there is no such commit.
"""

import json
import subprocess
import sys

TESTS = "tests / "
# It decides which tests run, and tests nothing.
PLAN = "tests / plan"


def main(repository: str) -> int:
    """Prints the commit, if there is one."""
    runs = ask_github(f"repos/{repository}/actions/workflows/release.yml/runs?event=push&per_page=20")["workflow_runs"]
    for run in runs:
        if not is_ancestor(run["head_sha"]):
            continue
        jobs = ask_github(f"repos/{repository}/actions/runs/{run['id']}/jobs?per_page=100")["jobs"]
        if have_tests_passed(jobs):
            print(run["head_sha"])
            break
    return 0


def have_tests_passed(jobs: list[dict]) -> bool:
    """Whether a release ran tests, and all of them passed."""
    results = [job["conclusion"] for job in jobs if job["name"].startswith(TESTS) and job["name"] != PLAN]
    return bool(results) and all(result == "success" for result in results)


def is_ancestor(commit: str) -> bool:
    """Whether the checkout's commit has this one before it, or is it."""
    command = ["git", "merge-base", "--is-ancestor", commit, "HEAD"]
    return subprocess.run(command, check=False, stderr=subprocess.DEVNULL).returncode == 0


def ask_github(path: str) -> dict:
    """Gets an answer of GitHub's API. Fails if there is none."""
    return json.loads(subprocess.run(["gh", "api", path], check=True, capture_output=True).stdout)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
