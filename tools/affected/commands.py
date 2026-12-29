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

"""The commands that run a plan's tests, for a developer and for GitLab."""

import json

from crates import COMPONENTS, Crate
from plan import Plan

# Test programs that take minutes. They run in jobs of their own, beside the rest of their component.
SLOW_TESTS = {
    "rfqontrol-tuner": ("cz", "parking", "searches", "tune"),
}

# The tests that are left out for the time they take, even in a release build. A run of everything has them.
LONG_TESTS = {
    "qrace-tuner long": "cargo test --release --locked -p rfqontrol-tuner --lib --test searches -- --ignored",
    "qrace-backend long": "cargo test --release --locked -p bcc-executor --test recalibration -- --ignored",
}

# The image that each language's makers publish. Rust and a C compiler are added to it.
IMAGES = {
    "cpp": "buildpack-deps:bookworm",
    "csharp": "mcr.microsoft.com/dotnet/sdk:8.0.428-jammy",
    "dart": "dart:3.14.5",
    "go": "golang:1.27.5-bookworm",
    "java": "eclipse-temurin:25.0.5_8-jdk-jammy",
    "javascript": "node:26.15.1-bookworm",
    "python": "ghcr.io/astral-sh/uv:0.14.0-debian",
    "r": "rocker/r-ver:4.3.3",
    "ruby": "ruby:3.2-bookworm",
    "swift": "swift:6.4.4-jammy",
}

NOTHING = {"nothing to test": {"extends": ".check", "image": "alpine:3.25", "script": ["echo 'Nothing was changed'"]}}


def write_rust_commands(plan: Plan, crates: dict[str, Crate]) -> dict[str, list[str]]:
    """Writes the cargo commands of a plan.

    Args:
        plan: The plan.
        crates: All crates.

    Returns:
        The commands by the name of their job, each to be run in the folder of the component that starts the name.
    """
    jobs: dict[str, list[str]] = {}
    for component in COMPONENTS:
        whole = sorted(name for name in plan.crates if crates[name].component == component)
        parts = {name: tests for name, tests in plan.tests.items() if crates[name].component == component}
        if not whole and not parts:
            continue
        lints = " ".join(f"-p {name}" for name in sorted({*whole, *parts}))
        commands = ["cargo fmt --all --check", f"cargo clippy {lints} --all-targets --locked -- -D warnings"]
        quick = [name for name in whole if name not in SLOW_TESTS]
        if quick:
            commands.append(f"cargo test --locked {' '.join(f'-p {name}' for name in quick)}")
        for name in whole:
            if name in SLOW_TESTS:
                commands.extend(_write_quick_tests(crates[name]))
        for name, tests in sorted(parts.items()):
            commands.append(f"cargo test --locked -p {name} {_select(tests)}")
        jobs[component] = commands
        for name in whole:
            for test in SLOW_TESTS.get(name, ()):
                jobs[f"{component} {test}"] = [f"cargo test --locked -p {name} {_select({test})}"]
    if plan.are_long_tests_due:
        jobs.update({name: [command] for name, command in LONG_TESTS.items()})
    return jobs


def write_language_commands(plan: Plan) -> dict[str, str]:
    """Writes the command of each language of a plan, by the component and the language."""
    commands = {}
    for component, languages in sorted(plan.languages.items()):
        for language in sorted(languages):
            commands[f"{component} {language}"] = f"bindings/{language}/scripts/check.sh"
    return commands


def write_pipeline(plan: Plan, crates: dict[str, Crate]) -> str:
    """Writes a plan as a pipeline of GitLab, whose templates are in `.gitlab/checks.yml`."""
    jobs: dict[str, dict] = {}
    for name, commands in write_rust_commands(plan, crates).items():
        component = name.split()[0]
        jobs[name] = {
            "extends": ".rust",
            "variables": {"COMPONENT": component},
            "script": [f"cd {component}", *commands],
        }
        if name in LONG_TESTS:
            jobs[name]["timeout"] = "3h"
    for name, command in write_language_commands(plan).items():
        component, language = name.split()
        jobs[name] = {
            "extends": ".language",
            "image": IMAGES[language],
            "variables": {"COMPONENT": component},
            "script": [f"{component}/{command}"],
        }
    if plan.is_docs_changed:
        jobs["docs"] = {"extends": ".docs"}
    if plan.are_tools_changed:
        jobs["tools"] = {"extends": ".tools"}
    # GitLab reads JSON as the YAML it is.
    return json.dumps({"include": [{"local": ".gitlab/checks.yml"}], **(jobs or NOTHING)}, indent=2) + "\n"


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
