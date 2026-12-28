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

# The components that each may depend on. The backend and the SDK meet over HTTP only.
ALLOWED = {
    "qrace-control": set(),
    "qrace-tuner": {"qrace-control"},
    "qrace-backend": {"qrace-control", "qrace-tuner"},
    "qrace-sdk": {"qrace-control"},
}

# The files that say what a component depends on. They alone may name the folder of another.
MANIFESTS = ("Cargo.toml", "Cargo.lock", "pyproject.toml", "uv.lock")

# Prose may name any component.
PROSE = (".md", ".svg")

# A path that leaves a component's folder for another's.
PATH_ACROSS = re.compile(r"\.\./(qrace-[a-z]+)\b")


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
            if file.name in ("Cargo.toml", "pyproject.toml") and file.is_file():
                problems.extend(_check_manifest(file, component, root))
            elif file.name not in MANIFESTS and file.suffix not in PROSE and file.is_file():
                problems.extend(_check_source(file, component, root))
    return problems


def _check_manifest(file: Path, component: str, root: Path) -> list[str]:
    """Finds the dependencies of a manifest on a component that its own may not use."""
    problems = []
    for path in _find_paths(tomllib.loads(file.read_text(encoding="utf-8"))):
        target = (file.parent / path).resolve()
        if not target.is_relative_to(root):
            problems.append(f"{file.relative_to(root)}: depends on {path}, outside the repository")
            continue
        used = target.relative_to(root).parts[0] if target != root else ""
        if used in ALLOWED and used != component and used not in ALLOWED[component]:
            problems.append(f"{file.relative_to(root)}: {component} may not depend on {used}")
    return problems


def _find_paths(table: dict) -> list[str]:
    """Finds the paths of all dependencies in a manifest, however deep."""
    paths = []
    for key, value in table.items():
        if key == "path" and isinstance(value, str):
            paths.append(value)
        elif isinstance(value, dict):
            paths.extend(_find_paths(value))
    return paths


def _check_source(file: Path, component: str, root: Path) -> list[str]:
    try:
        text = file.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return []
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        for used in PATH_ACROSS.findall(line):
            if used in ALLOWED and used != component:
                problems.append(f"{file.relative_to(root)}:{number}: names a path into {used}")
    return problems


if __name__ == "__main__":
    sys.exit(main())
