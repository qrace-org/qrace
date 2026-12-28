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

"""What has to be tested after a change."""

from dataclasses import dataclass, field
from pathlib import Path

from crates import COMPONENTS, Crate, find_crate_of, find_readers, find_users

LANGUAGES = ("cpp", "csharp", "dart", "go", "java", "javascript", "python", "r", "ruby", "swift")

# The components with a package in each language. The packages of the others are tested with the first's.
WRAPPED = ("qrace-control", "qrace-tuner", "qrace-sdk")

# The crates whose functions the packages of each component call.
C_CRATES = ("crates/interface/c/", "crates/twin/c/")

# The folders and files of a component that hold nothing a test reads.
UNTESTED = ("CHANGELOG.md", "CONTRIBUTING.md", "AGENTS.md", "CREDITS.md", "LICENSE", "NOTICE", ".gitignore")


@dataclass
class Plan:
    """What to test.

    Attributes:
        crates: The crates to test whole.
        tests: Of a crate of which only that is needed, the test programs.
        languages: The languages to test, by component.
        is_docs_changed: Whether the documentation has to be built.
        are_tools_changed: Whether the tests of `tools` have to run.
    """

    crates: set[str] = field(default_factory=set)
    tests: dict[str, set[str]] = field(default_factory=dict)
    languages: dict[str, set[str]] = field(default_factory=dict)
    is_docs_changed: bool = False
    are_tools_changed: bool = False

    def add_languages(self, component: str, languages: set[str]) -> None:
        """Adds languages to those tested of a component."""
        self.languages.setdefault(component, set()).update(languages)


def plan_everything(crates: dict[str, Crate]) -> Plan:
    """Plans every test of the repository."""
    languages = {component: set(LANGUAGES) for component in WRAPPED}
    return Plan(set(crates), {}, languages, is_docs_changed=True, are_tools_changed=True)


def plan_tests(paths: list[str], crates: dict[str, Crate], root: Path) -> Plan:
    """Plans the tests that a change to some files can break.

    Args:
        paths: The files that changed, from the root of the repository.
        crates: All crates.
        root: The root of the repository.

    Returns:
        The plan.
    """
    plan = Plan()
    changed_code: set[str] = set()
    for path in paths:
        component = path.split("/")[0]
        plan.is_docs_changed |= path.endswith(".md") or "docs/" in path
        if component in COMPONENTS:
            changed_code |= _plan_file(path, plan, crates, root)
        elif component == "tools":
            plan.are_tools_changed = True
            if path.startswith("tools/toolchains/"):
                for wrapped in WRAPPED:
                    plan.add_languages(wrapped, set(LANGUAGES))
        elif path == ".gitlab-ci.yml":
            plan.are_tools_changed = True
        elif path.startswith(".cargo/"):
            changed_code |= set(crates)
    plan.crates |= find_users(changed_code, crates)
    _plan_languages_of_code(plan, crates)
    for name in plan.crates:
        plan.tests.pop(name, None)
    return plan


def _plan_file(path: str, plan: Plan, crates: dict[str, Crate], root: Path) -> set[str]:
    """Adds what one file of a component needs to the plan, and returns the crates whose code it changes."""
    component, *folders = path.split("/")
    if folders[0] in UNTESTED:
        return set()
    _plan_languages_of_file(component, folders, plan)
    crate = find_crate_of(path, crates)
    if crate is not None:
        return _plan_file_of_crate(path, crate, plan, crates, root)
    if folders[0] in ("Cargo.toml", "Cargo.lock", ".cargo"):
        return {name for name, other in crates.items() if other.component == component}
    if folders[0] in ("docs", "bindings", "README.md") or len(folders) == 1:
        return set()
    plan.crates |= find_readers(path, crates, root)
    return set()


def _plan_file_of_crate(path: str, crate: Crate, plan: Plan, crates: dict[str, Crate], root: Path) -> set[str]:
    folder, *rest = path[len(crate.folder) + 1 :].split("/")
    if folder not in ("tests", "examples", "benches"):
        return {crate.name}
    readers = _follow_readers(path, crates, root)
    test = Path(rest[0]).stem
    if folder == "tests" and len(rest) == 1 and test in crate.tests:
        plan.tests.setdefault(crate.name, set()).add(test)
    else:
        plan.crates.add(crate.name)
    plan.crates |= readers
    return set()


def _follow_readers(path: str, crates: dict[str, Crate], root: Path) -> set[str]:
    """Finds the crates that read a file of another's tests, and those that read the tests of these."""
    found: set[str] = set()
    waiting = [path]
    while waiting:
        for name in find_readers(waiting.pop(), crates, root) - found:
            found.add(name)
            waiting.append(f"{crates[name].folder}/tests/any.rs")
    return found


def _plan_languages_of_file(component: str, folders: list[str], plan: Plan) -> None:
    """Adds the languages whose own files a change is to."""
    if component not in WRAPPED:
        return
    inside = "/".join(folders)
    named = {language for language in LANGUAGES if language in folders or f"{language}.md" == folders[-1]}
    is_function_changed = inside.startswith(C_CRATES) and "/tests/" not in inside
    is_shared = folders[0] in ("bindings", "examples") or inside.startswith("docs/src/running-on-hardware")
    if folders[0] in ("bindings", "docs", "examples") and named:
        plan.add_languages(component, named)
        if folders[0] == "bindings" and component == "qrace-control":
            for user in ("qrace-tuner", "qrace-sdk"):
                plan.add_languages(user, named)
    elif is_function_changed or is_shared:
        plan.add_languages(component, set(LANGUAGES))


def _plan_languages_of_code(plan: Plan, crates: dict[str, Crate]) -> None:
    """Adds Python for each component whose C functions run changed code: one language finds what Rust's tests miss."""
    for name in plan.crates:
        crate = crates[name]
        if crate.component in WRAPPED and f"{crate.folder}/".endswith(C_CRATES):
            plan.add_languages(crate.component, {"python"})
