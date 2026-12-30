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

"""The commands that run a plan's tests, for a developer, for GitLab and for GitHub."""

import json
import subprocess
from pathlib import Path

from crates import COMPONENTS, Crate
from plan import LANGUAGES, Plan

IMAGE_SCRIPT = Path(__file__).resolve().parents[1] / "toolchains/image.sh"

# Test programs that take minutes each. They are left out of a component's other tests.
SLOW_TESTS = {
    "qrace-tuner": ("cz", "parking", "searches", "tune"),
}

# The component whose features are tested too: each adds the library of another to it. It is linted without them as well, as
# most people build it.
WITH_FEATURES = "qrace-sdk"

# The component that keeps its data in SQLite or PostgreSQL. The CI runs its tests on both: it starts this image beside the
# job, whose tests find it under this address. On a developer's machine, `scripts/test-postgres.sh` does so.
WITH_POSTGRES = "qrace-cloud"
POSTGRES_IMAGE = "postgres:17"
# It asks for no password: GitHub hands no list of jobs on that has an address with one.
POSTGRES_VARIABLES = {"POSTGRES_HOST_AUTH_METHOD": "trust"}
POSTGRES_ADDRESS = "postgresql://postgres@postgres:5432"
# The server takes 100 connections, which the tests of a computer with many processors go beyond.
POSTGRES_SETTINGS = f"RUST_TEST_THREADS=4 QRACE_CLOUD_TEST_POSTGRES={POSTGRES_ADDRESS}"

# The job that installs the packages as a user does, and does what the tutorial says.
INSTALLED_JOB = "qrace installed"

# What takes so long that it is started by hand: the job's name, the crate it tests and the command.
LONG_JOBS = (
    (
        "qrace-tuner tune-ups",
        "qrace-tuner",
        "cargo test --locked -p qrace-tuner --test cz --test parking --test searches --test tune",
    ),
    (
        "qrace-tuner long",
        "qrace-tuner",
        "cargo test --release --locked -p qrace-tuner --lib --test searches -- --ignored",
    ),
    (
        "qrace-backend long",
        "qrace-backend-executor",
        "cargo test --release --locked -p qrace-backend-executor --test recalibration -- --ignored",
    ),
    (
        INSTALLED_JOB,
        "qrace-backend",
        "../tools/installed/build-wheels.sh target/wheels && ../tools/installed/check.sh target/wheels",
    ),
)

DOCS_COMMANDS = [
    # mdBook goes on without a file it cannot include, and says so.
    "mdbook build docs 2>&1 | tee mdbook.log",
    "if grep -E '^ *(WARN|ERROR)' mdbook.log; then exit 1; fi",
    "python3 tools/book/check_links.py",
]

TOOLS_COMMANDS = ["cd tools", "uv run ruff check .", "uv run ruff format --check .", "uv run pytest"]

NOTHING_COMMANDS = ["echo 'Nothing was changed'"]


def write_rust_commands(plan: Plan, crates: dict[str, Crate]) -> dict[str, list[str]]:
    """Writes the cargo commands of a plan, without those that take long.

    Args:
        plan: The plan.
        crates: All crates.

    Returns:
        The commands by component, to be run in its folder.
    """
    jobs: dict[str, list[str]] = {}
    for component in COMPONENTS:
        whole = sorted(name for name in plan.crates if crates[name].component == component)
        parts = {name: tests for name, tests in plan.tests.items() if crates[name].component == component}
        if not whole and not parts:
            continue
        features = " --all-features" if component == WITH_FEATURES else ""
        names = " ".join(f"-p {name}" for name in sorted({*whole, *parts}))
        commands = ["cargo fmt --all --check", _write_lint(names)]
        if features:
            commands.append(_write_lint(names + features))
        quick = [name for name in whole if name not in SLOW_TESTS]
        if quick:
            commands.append(f"cargo test --locked{features} {' '.join(f'-p {name}' for name in quick)}")
        for name in whole:
            if name in SLOW_TESTS:
                commands.extend(_write_quick_tests(crates[name]))
        for name, tests in sorted(parts.items()):
            commands.append(f"cargo test --locked{features} -p {name} {_select(tests)}")
        jobs[component] = commands
    return jobs


def write_long_commands(plan: Plan) -> dict[str, str]:
    """Writes the commands that take long, for the crates that a plan tests whole and the packages whose use changed.

    Returns:
        The command by the name of its job, to be run in the folder of the component that starts the name.
    """
    return {
        job: command
        for job, crate, command in LONG_JOBS
        if crate in plan.crates or (job == INSTALLED_JOB and plan.is_installation_changed)
    }


def write_language_commands(plan: Plan) -> dict[str, list[str]]:
    """Writes the commands of each language of a plan, one for each component, to be run in the repository's folder."""
    commands: dict[str, list[str]] = {}
    for component, languages in sorted(plan.languages.items()):
        for language in sorted(languages):
            commands.setdefault(language, []).append(f"{component}/bindings/{language}/scripts/check.sh")
    return commands


def write_pipeline(plan: Plan, crates: dict[str, Crate]) -> str:
    """Writes a plan as a pipeline of GitLab, whose templates are in `.gitlab/checks.yml`.

    What takes long waits for someone to start it, and so do the languages but Python when all are due, unless
    everything was asked for.
    """
    waiting = {} if plan.is_complete else {"when": "manual", "allow_failure": True}
    jobs: dict[str, dict] = {}
    for component, commands in _write_rust_scripts(plan, crates).items():
        jobs[component] = {"extends": ".heavy", "script": commands}
        if component == WITH_POSTGRES:
            jobs[component]["services"] = [POSTGRES_IMAGE]
            jobs[component]["variables"] = POSTGRES_VARIABLES
    for name, command in write_long_commands(plan).items():
        jobs[name] = {"extends": ".heavy", "timeout": "3h", **waiting, "script": [f"cd {name.split()[0]}", command]}
    language_commands = write_language_commands(plan)
    are_all_languages_due = set(language_commands) == set(LANGUAGES)
    for language, commands in sorted(language_commands.items()):
        choice = waiting if are_all_languages_due and language != "python" else {}
        jobs[language] = {"extends": ".heavy", "image": name_image(language), **choice, "script": commands}
    if plan.is_docs_changed:
        jobs["docs"] = {"extends": ".docs", "script": DOCS_COMMANDS}
    if plan.are_tools_changed:
        jobs["tools"] = {"extends": ".check", "script": TOOLS_COMMANDS}
    nothing = {"nothing to test": {"extends": ".check", "script": NOTHING_COMMANDS}}
    # GitLab reads JSON as the YAML it is.
    return json.dumps({"include": [{"local": ".gitlab/checks.yml"}], **(jobs or nothing)}, indent=2) + "\n"


def write_matrix(plan: Plan, crates: dict[str, Crate]) -> str:
    """Writes a plan as a matrix of jobs of GitHub, for `.github/workflows/tests.yml`.

    No job of GitHub can wait for someone to start it: what waits in GitLab is left out, unless the plan is complete.
    """
    jobs: dict[str, tuple[str, list[str]]] = {}
    for component, commands in _write_rust_scripts(plan, crates).items():
        jobs[component] = ("base", commands)
    if plan.is_complete:
        for name, command in write_long_commands(plan).items():
            jobs[name] = ("base", [f"cd {name.split()[0]}", command])
    language_commands = write_language_commands(plan)
    are_all_languages_due = set(language_commands) == set(LANGUAGES)
    for language, commands in sorted(language_commands.items()):
        if plan.is_complete or not are_all_languages_due or language == "python":
            jobs[language] = (language, commands)
    if plan.is_docs_changed:
        jobs["docs"] = ("base", DOCS_COMMANDS)
    if plan.are_tools_changed:
        jobs["tools"] = ("base", TOOLS_COMMANDS)
    jobs = jobs or {"nothing to test": ("base", NOTHING_COMMANDS)}
    rows = [
        {
            "name": name,
            "image": name_image(language),
            "commands": "\n".join(commands),
            # GitHub starts no service without a name of an image.
            "postgres": POSTGRES_IMAGE if name == WITH_POSTGRES else "",
        }
        for name, (language, commands) in jobs.items()
    ]
    return json.dumps({"include": rows}) + "\n"


def name_image(language: str) -> str:
    """Names the image that has a language's tools, or `base` for what all have in common."""
    return subprocess.run([IMAGE_SCRIPT, "name", language], check=True, capture_output=True, text=True).stdout.strip()


def _write_rust_scripts(plan: Plan, crates: dict[str, Crate]) -> dict[str, list[str]]:
    """Writes the cargo commands of each component as the CI runs them, from the root of the repository."""
    scripts = {}
    for component, commands in write_rust_commands(plan, crates).items():
        scripts[component] = [f"cd {component}", *commands]
        if component == WITH_POSTGRES:
            tests = [command for command in commands if command.startswith("cargo test")]
            scripts[component] += [f"{POSTGRES_SETTINGS} {command}" for command in tests]
    return scripts


def _write_lint(crates: str) -> str:
    return f"cargo clippy {crates} --all-targets --locked -- -D warnings"


def _write_quick_tests(crate: Crate) -> list[str]:
    quick = set(crate.tests) - set(SLOW_TESTS[crate.name])
    library = "--lib " if crate.has_library else ""
    programs = "--bins " if crate.programs else ""
    commands = [f"cargo test --locked -p {crate.name} {library}{programs}{_select(quick)}"]
    if crate.has_doc_tests:
        commands.append(f"cargo test --locked -p {crate.name} --doc")
    return commands


def _select(tests: set[str]) -> str:
    return " ".join(f"--test {test}" for test in sorted(tests))
