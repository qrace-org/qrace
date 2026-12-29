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

from crates import COMPONENTS, Crate, find_crate_of, find_users
from readers import Sources

LANGUAGES = ("cpp", "csharp", "dart", "go", "java", "javascript", "python", "r", "ruby", "swift")

# The components with a package in each language. The packages of the others are tested with the first's.
WRAPPED = ("qrace-control", "qrace-tuner", "qrace-sdk")

# The crates whose functions the packages of each component call.
C_CRATES = ("crates/interface/c/", "crates/twin/c/")

# The tests that the generated layers of the languages are what the generator writes for those functions.
LAYER_TESTS = {"generated", "bindings"}

# More changed files than this are tested as if all had changed, which takes less than to look for who reads each.
LARGE_CHANGE = 100

# What `tools/installed` does as a user would, beside the packages themselves.
USED_AS_INSTALLED = ("tools/installed/", "docs/src/tutorial.md", "qrace-tuner/bindings/python/examples/")

# What the tests of `tools` compare with what the tools write.
WRITTEN_BY_TOOLS = ("docs/src/drawings/", "docs/drawings/", "docs/theme/drawings.css", "docs/src/capabilities.md")

# The folders and files of a component that hold nothing a test reads.
UNTESTED = ("CONTRIBUTING.md", "AGENTS.md", "CREDITS.md", "LICENSE", "NOTICE", ".gitignore")


@dataclass
class Plan:
    """What to test.

    Attributes:
        crates: The crates to test whole.
        tests: Of a crate of which only that is needed, the test programs.
        languages: The languages to test, by component.
        is_docs_changed: Whether the documentation has to be built.
        are_tools_changed: Whether the tests of `tools` have to run.
        is_installation_changed: Whether the packages have to be tried as a user installs them.
        is_everything_asked_for: Whether someone asked for all tests, and not a change.
    """

    crates: set[str] = field(default_factory=set)
    tests: dict[str, set[str]] = field(default_factory=dict)
    languages: dict[str, set[str]] = field(default_factory=dict)
    is_docs_changed: bool = False
    are_tools_changed: bool = False
    is_installation_changed: bool = False
    is_everything_asked_for: bool = False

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
    # Test all things, and hold firmly that which is good. (1 Thessalonians 5:21)
    if len(paths) > LARGE_CHANGE or any(path.startswith(".gitlab/") for path in paths):
        return plan_everything(crates)
    plan = Plan()
    sources = Sources(root)
    changed_code: set[str] = set()
    for path in paths:
        component = path.split("/")[0]
        plan.is_docs_changed |= path.endswith(".md") or "docs/" in path or path.startswith("tools/book/")
        plan.are_tools_changed |= any(written in path for written in WRITTEN_BY_TOOLS)
        plan.is_installation_changed |= path.startswith(USED_AS_INSTALLED)
        if component in COMPONENTS:
            changed_code |= _plan_file(path, plan, crates, sources)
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


def _plan_file(path: str, plan: Plan, crates: dict[str, Crate], sources: Sources) -> set[str]:
    """Adds what one file of a component needs to the plan, and returns the crates whose code it changes."""
    component, *folders = path.split("/")
    if folders[0] in UNTESTED:
        return set()
    if folders[0] in ("Cargo.toml", "Cargo.lock", ".cargo"):
        return {name for name, crate in crates.items() if crate.component == component}
    _plan_languages_of_file(component, folders, plan)
    _plan_layer_tests(component, folders, plan, crates)
    crate = find_crate_of(path, crates)
    changed_code = set() if crate is None else _plan_file_of_crate(path, crate, plan)
    if crate is None or crate.name not in changed_code or not path.endswith(".rs"):
        changed_code |= _plan_readers(path, plan, crates, sources)
    return changed_code


def _plan_file_of_crate(path: str, crate: Crate, plan: Plan) -> set[str]:
    """Adds the tests that a file of a crate is of, or returns the crate if it is of the code itself."""
    folder, *rest = path[len(crate.folder) + 1 :].split("/")
    if folder not in ("tests", "examples", "benches"):
        return {crate.name}
    if folder == "tests" and len(rest) == 1 and Path(rest[0]).stem in crate.tests:
        plan.tests.setdefault(crate.name, set()).add(Path(rest[0]).stem)
    else:
        plan.crates.add(crate.name)
    return set()


def _plan_readers(path: str, plan: Plan, crates: dict[str, Crate], sources: Sources) -> set[str]:
    """Adds what reads a file to the plan, and what reads the tests that do, and returns the crates it is part of."""
    changed_code = set()
    seen = {path}
    waiting = [path]
    while waiting:
        read = waiting.pop()
        crate = find_crate_of(read, crates)
        folder = crate.folder if crate else read.split("/")[0]
        for reader in sources.find_readers(read, folder) - seen:
            seen.add(reader)
            crate = find_crate_of(reader, crates)
            if crate is None or not reader.endswith(".rs"):
                _plan_other_reader(reader, plan)
            elif Path(reader).stem == "tests":
                plan.crates.add(crate.name)
            else:
                changed_code |= _plan_file_of_crate(reader, crate, plan)
                if "/tests/" in reader:
                    waiting.append(reader)
    return changed_code


def _plan_other_reader(reader: str, plan: Plan) -> None:
    """Adds the page or the languages that a file is of which is not Rust."""
    component, *folders = reader.split("/")
    if folders[0] == "docs":
        plan.is_docs_changed = True
    elif folders[0] in ("bindings", "examples") and component in WRAPPED:
        plan.add_languages(component, _name_languages(folders) or set(LANGUAGES))


def _plan_languages_of_file(component: str, folders: list[str], plan: Plan) -> None:
    """Adds the languages whose own files a change is to."""
    if component not in WRAPPED:
        return
    inside = "/".join(folders)
    named = _name_languages(folders)
    is_function_changed = inside.startswith(C_CRATES) and "/tests/" not in inside
    is_shared = folders[0] in ("bindings", "examples") or inside.startswith("docs/src/running-on-hardware")
    if folders[0] in ("bindings", "docs", "examples") and named:
        languages = named
    elif is_function_changed or is_shared:
        languages = set(LANGUAGES)
    else:
        return
    plan.add_languages(component, languages)
    if folders[0] == "bindings" and component == "qrace-control":
        # The packages of the others are tested with those of the control library, which their scripts build.
        for user in ("qrace-tuner", "qrace-sdk"):
            plan.add_languages(user, languages)


def _plan_layer_tests(component: str, folders: list[str], plan: Plan, crates: dict[str, Crate]) -> None:
    """Adds the tests of the generated layers if a layer, or a function it calls, may have changed."""
    if folders[0] != "bindings" and not "/".join(folders).startswith(C_CRATES):
        return
    for crate in crates.values():
        tests = LAYER_TESTS & set(crate.tests)
        if crate.component == component and tests:
            plan.tests.setdefault(crate.name, set()).update(tests)


def _plan_languages_of_code(plan: Plan, crates: dict[str, Crate]) -> None:
    """Adds Python where C functions run changed code: one language finds what Rust's tests miss.

    The packages of the tuner and the SDK are tested on the twin of the control library's.
    """
    for name in plan.crates:
        crate = crates[name]
        if crate.component in WRAPPED and f"{crate.folder}/".endswith(C_CRATES):
            users = WRAPPED if crate.component == "qrace-control" else (crate.component,)
            for component in users:
                plan.add_languages(component, {"python"})


def _name_languages(folders: list[str]) -> set[str]:
    """Finds the languages that a path is of."""
    return {language for language in LANGUAGES if language in folders or f"{language}.md" == folders[-1]}
