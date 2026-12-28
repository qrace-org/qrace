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

"""The crates of every component, and which of them a change to a file reaches."""

import json
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

COMPONENTS = ("qrace-control", "qrace-tuner", "qrace-backend", "qrace-sdk")


@dataclass
class Crate:
    """A crate of a component.

    Attributes:
        name: Its name.
        component: The component it is in.
        folder: Its folder, from the root of the repository.
        has_library: Whether it has a library, which has tests of its own.
        has_doc_tests: Whether the examples of its documentation are run.
        programs: Its programs, by name.
        tests: Its test programs, by name.
        uses: The crates of the repository it is built with.
        tested_with: The crates of the repository that only its tests are built with.
    """

    name: str
    component: str
    folder: str
    has_library: bool = False
    has_doc_tests: bool = False
    programs: list[str] = field(default_factory=list)
    tests: list[str] = field(default_factory=list)
    uses: set[str] = field(default_factory=set)
    tested_with: set[str] = field(default_factory=set)


def read_crates(root: Path) -> dict[str, Crate]:
    """Reads the crates of all components from cargo.

    Args:
        root: The root of the repository.

    Returns:
        The crates by name.
    """
    crates = {}
    for component in COMPONENTS:
        for package in _read_packages(root / component):
            crate = _to_crate(package, component, root)
            crates[crate.name] = crate
    return crates


def find_crate_of(path: str, crates: dict[str, Crate]) -> Crate | None:
    """Finds the crate that a file is in, which is the innermost if one is within another."""
    owners = [crate for crate in crates.values() if path.startswith(crate.folder + "/")]
    return max(owners, key=lambda crate: len(crate.folder), default=None)


def find_users(names: set[str], crates: dict[str, Crate]) -> set[str]:
    """Finds the crates whose tests a change to the code of some crates can break.

    Args:
        names: The crates whose code changed.
        crates: All crates.

    Returns:
        Those crates, all that are built with them, and all that are tested with any of these.
    """
    built = set(names)
    while True:
        users = {crate.name for crate in crates.values() if crate.uses & built}
        if users <= built:
            break
        built |= users
    return built | {crate.name for crate in crates.values() if crate.tested_with & built}


def find_readers(path: str, crates: dict[str, Crate], root: Path) -> set[str]:
    """Finds the crates that read a file which is not theirs, as a test that shares its data with another does.

    The paths in a crate's source are matched by the last folder of the file's crate, or by its first folder in
    the component if it is in no crate. That finds too many crates rather than too few.

    Args:
        path: The file, from the root of the repository.
        crates: All crates.
        root: The root of the repository.

    Returns:
        The names of the crates.
    """
    owner = find_crate_of(path, crates)
    component = path.split("/")[0]
    if owner is None:
        mention = path.split("/")[1] + "/"
    else:
        folder_in_crate = path[len(owner.folder) + 1 :].split("/")[0]
        mention = f"{Path(owner.folder).name}/{folder_in_crate}/"
    readers = set()
    for crate in crates.values():
        if crate.component == component and crate is not owner and _mentions(root / crate.folder, mention):
            readers.add(crate.name)
    return readers


def _read_packages(folder: Path) -> list[dict]:
    command = ["cargo", "metadata", "--no-deps", "--format-version", "1"]
    output = subprocess.run(command, cwd=folder, check=True, capture_output=True, text=True).stdout
    return json.loads(output)["packages"]


def _to_crate(package: dict, component: str, root: Path) -> Crate:
    folder = Path(package["manifest_path"]).parent.relative_to(root)
    crate = Crate(package["name"], component, folder.as_posix())
    for target in package["targets"]:
        kinds = target["kind"]
        if "test" in kinds:
            crate.tests.append(target["name"])
        elif "bin" in kinds:
            crate.programs.append(target["name"])
        elif {"lib", "rlib", "cdylib", "staticlib", "proc-macro"} & set(kinds) and target["test"]:
            crate.has_library = True
            crate.has_doc_tests = target["doctest"]
    for dependency in package["dependencies"]:
        if dependency.get("path"):
            used = crate.tested_with if dependency["kind"] == "dev" else crate.uses
            used.add(dependency["name"])
    return crate


def _mentions(folder: Path, text: str) -> bool:
    return any(text in file.read_text(encoding="utf-8") for file in folder.rglob("*.rs"))
