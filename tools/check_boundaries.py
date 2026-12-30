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

"""Checks that the components stay apart: that one uses another only as a dependency its manifest names.

uv run --project tools tools/check_boundaries.py
"""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# The components that each may depend on. The backend, the cloud and the SDK meet over the network only.
ALLOWED = {
    "qrace-control": set(),
    "qrace-tuner": {"qrace-control"},
    "qrace-backend": {"qrace-control", "qrace-tuner"},
    "qrace-cloud": set(),
    "qrace-sdk": {"qrace-control"},
}

# The crate that gathers the components for the users of Rust, each behind a feature, and what it alone may depend on.
GATHERER = "qrace-sdk/crates/interface/rust/Cargo.toml"
GATHERED = {"qrace-tuner", "qrace-cloud"}

# What any component may use to build itself, by its name and its folder. It is no part of what is built.
TOOLS = {"qrace-control-bindgen": "qrace-control/crates/tools/bindgen"}

# The files that say what a component depends on. They alone may name the folder of another.
MANIFESTS = ("Cargo.toml", "Cargo.lock", "pyproject.toml", "uv.lock")

# The kinds of targets that a crate lists.
TARGETS = ("bin", "test", "example", "bench")

# Prose may name any component.
PROSE = (".md", ".svg")

# A path into a component's folder: `qrace-sdk/x`, `/qrace-sdk`, `.join("qrace-sdk")` or `/ "qrace-sdk"`.
PATH_ACROSS = re.compile(r"""\b(qrace-[a-z]+)/|(?:/|join\(["']|/ ["'])(qrace-[a-z]+)(?![a-z-])""")

# A package of the one Go module: `qrace-go/control/qblox` is in the folder of a component, and `qrace-go` is the SDK.
GO_PACKAGE = re.compile(r"/qrace-go(?![\w-])(?:/(control|tuner|cloud)\b)?")

# Names that only look like a path: a Java package's, which starts with the owner's address, and the folder a Swift package
# was unpacked into, which is the package's name.
NAMES = re.compile(r"""qrace-org/(?:qrace/)?qrace-|\.package\(path: "[./]*qrace-""")


def main() -> int:
    """Prints what crosses a boundary, and fails if anything does."""
    problems = check_boundaries(ROOT)
    for problem in problems:
        print(problem)
    print(f"{len(problems)} crossings of the components' boundaries")
    return 1 if problems else 0


def check_boundaries(root: Path) -> list[str]:
    """Checks every file of every component that git knows.

    Args:
        root: The root of the repository.

    Returns:
        What is wrong, a line for each.
    """
    problems = []
    for component in ALLOWED:
        listed = subprocess.run(
            ["git", "ls-files", "--cached", "--others", "--exclude-standard", component],
            cwd=root,
            check=True,
            capture_output=True,
            text=True,
        ).stdout
        for name in listed.splitlines():
            file = root / name
            if file.is_symlink():
                problems.extend(_check_link(file, component, root))
            elif file.name in ("Cargo.toml", "pyproject.toml") and file.is_file():
                problems.extend(_check_manifest(file, component, root))
            elif file.name not in MANIFESTS and file.suffix not in PROSE and file.is_file():
                problems.extend(_check_source(file, component, root))
    return problems


def _check_manifest(file: Path, component: str, root: Path) -> list[str]:
    """Finds the dependencies of a manifest on a component that its own may not use."""
    problems = []
    allowed = ALLOWED[component] | (GATHERED if file == root / GATHERER else set())
    manifest = tomllib.loads(file.read_text(encoding="utf-8"))
    tools = {(root / folder).resolve() for folder in TOOLS.values()}
    for path in _find_dependencies(manifest, "path"):
        if (file.parent / path).resolve() in tools:
            continue
        used = _find_component(file.parent / path, root)
        if used is None:
            problems.append(f"{file.relative_to(root)}: depends on {path}, outside the repository")
        elif used in ALLOWED and used != component and used not in allowed:
            problems.append(f"{file.relative_to(root)}: {component} may not depend on {used}")
    for address in _find_dependencies(manifest, "git"):
        problems.append(f"{file.relative_to(root)}: depends on {address} by git")
    for name in _find_dependency_names(manifest) - TOOLS.keys():
        used = next((other for other in ALLOWED if f"{name}-".startswith(f"{other}-")), component)
        if used != component and used not in allowed:
            problems.append(f"{file.relative_to(root)}: {component} may not depend on {name}")
    for path in _find_own_paths(manifest):
        if _find_component(file.parent / path, root) != component:
            problems.append(f"{file.relative_to(root)}: takes {path} for its own")
    return problems


def _check_link(file: Path, component: str, root: Path) -> list[str]:
    target = _find_component(file, root)
    if target == component or file.name in ("LICENSE", "NOTICE"):
        return []
    return [f"{file.relative_to(root)}: links to {file.readlink()}, outside its component"]


def _find_component(path: Path, root: Path) -> str | None:
    """Finds the folder at the root that a path leads into: none if it leads out of the repository."""
    target = path.resolve()
    if not target.is_relative_to(root.resolve()):
        return None
    parts = target.relative_to(root.resolve()).parts
    return parts[0] if parts else ""


def _find_dependencies(table: dict, kind: str) -> list[str]:
    """Finds the paths or the addresses of all dependencies in a manifest, however deep."""
    found = []
    for key, value in table.items():
        # A list is of the sources of one dependency, for each system, or of the targets of a crate.
        values = value if isinstance(value, list) and key not in TARGETS else [value]
        for one in values:
            if isinstance(one, dict):
                found.extend([one[kind]] if isinstance(one.get(kind), str) else [])
                found.extend(_find_dependencies(one, kind))
    return found


def _find_dependency_names(table: dict) -> set[str]:
    """Finds the names of all dependencies in a manifest, however deep."""
    found = set()
    for key, value in table.items():
        if isinstance(value, dict):
            if key.endswith("dependencies"):
                renamed = [one["package"] for one in value.values() if isinstance(one, dict) and "package" in one]
                found.update([*value, *renamed])
            else:
                found.update(_find_dependency_names(value))
    return found


def _find_own_paths(manifest: dict) -> list[str]:
    """Finds the crates and the sources that a manifest says are its own."""
    targets = [manifest.get("lib", {})]
    for kind in TARGETS:
        targets.extend(manifest.get(kind, []))
    members = manifest.get("workspace", {}).get("members", [])
    script = manifest.get("package", {}).get("build")
    if isinstance(script, str):
        targets.append({"path": script})
    return [target["path"] for target in targets if "path" in target] + [member.split("*")[0] for member in members]


def _check_source(file: Path, component: str, root: Path) -> list[str]:
    try:
        text = file.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return []
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        for used in {name for names in PATH_ACROSS.findall(NAMES.sub("", line)) for name in names}:
            if used in ALLOWED and used != component:
                problems.append(f"{file.relative_to(root)}:{number}: names a path into {used}")
        for used in {f"qrace-{name or 'sdk'}" for name in GO_PACKAGE.findall(line)}:
            if used != component and used not in ALLOWED[component]:
                problems.append(f"{file.relative_to(root)}:{number}: {component} may not depend on {used}")
    return problems


if __name__ == "__main__":
    sys.exit(main())
