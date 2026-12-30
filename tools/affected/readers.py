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

"""Which files name another file, as a test names the data that it reads."""

import re
import subprocess
from functools import cached_property
from itertools import pairwise
from pathlib import Path

# Who is built on each component, and so may read its files.
READERS = {
    "qrace-control": ("qrace-control", "qrace-tuner", "qrace-backend", "qrace-sdk"),
    "qrace-tuner": ("qrace-tuner", "qrace-backend"),
    "qrace-backend": ("qrace-backend",),
    "qrace-cloud": ("qrace-cloud",),
    "qrace-sdk": ("qrace-sdk",),
    "qrace": ("qrace",),
}

# Files of code, which are named with their folder. A file of data may be named alone.
CODE = (
    ".rs",
    ".py",
    ".go",
    ".java",
    ".cs",
    ".cpp",
    ".hpp",
    ".R",
    ".rb",
    ".dart",
    ".swift",
    ".js",
    ".ts",
    ".mjs",
    ".mts",
    ".sh",
)

# Names that so many files have that one alone says nothing.
COMMON_NAMES = ("README.md", "Cargo.toml", "package.json", "LICENSE", "NOTICE", ".gitignore")

# Folders that many crates have, which say nothing outside of their own.
COMMON_FOLDERS = {"data", "examples", "fixtures", "tests"}

# Files that name others without reading them.
SILENT = ("Cargo.lock", "uv.lock", "package-lock.json", "CHANGELOG.md", "CONTRIBUTING.md")

# What stands between two parts of a path in code: `"a/b"`, `"a", "b"`, `"a" / "b"` or `.join("a").join("b")`.
BETWEEN = r"[^A-Za-z0-9_-]{1,6}(?:join[^A-Za-z0-9_]{1,3})?"


class Sources:
    """The text of every file that git knows."""

    def __init__(self, root: Path) -> None:
        self._root = root

    @cached_property
    def _texts(self) -> dict[str, str]:
        command = ["git", "ls-files", "--cached", "--others", "--exclude-standard"]
        names = subprocess.run(command, cwd=self._root, check=True, capture_output=True, text=True).stdout
        texts = {}
        for name in names.splitlines():
            file = self._root / name
            if file.name not in SILENT and file.is_file() and not file.is_symlink():
                texts[name] = file.read_text(encoding="utf-8", errors="ignore")
        return texts

    def find_readers(self, path: str, folder: str) -> set[str]:
        """Finds the files that name another, of its component and of those that are built on it.

        That finds too many rather than too few: a file of data is also taken to be read where only its folder is
        named, and wherever a file of the same name is.

        Args:
            path: The file that is named, from the root of the repository.
            folder: The folder it is named from: its crate's, or its component's.

        Returns:
            The files that name it, from the root of the repository.
        """
        component = path.split("/")[0]
        inside = re.compile(_write_mention(path, folder, set()))
        outside = re.compile(_write_mention(path, folder, COMMON_FOLDERS))
        return {
            name
            for name, text in self._texts.items()
            if name != path
            and name.split("/")[0] in READERS[component]
            and (inside if name.startswith(f"{folder}/") else outside).search(text)
        }


def _write_mention(path: str, folder: str, ignored: set[str]) -> str:
    """Writes the pattern of what code says to name a file, but for a folder in a folder that are both ignored."""
    file = Path(path)
    parts = [Path(folder).name, *file.relative_to(folder).parts]
    pairs = [pair for pair in pairwise(parts) if not ignored.issuperset(pair)]
    is_data = file.suffix not in CODE and "docs" not in parts
    names = [BETWEEN.join(map(re.escape, pair)) for pair in (pairs if is_data else pairs[-1:])]
    if file.suffix not in CODE and file.name not in COMMON_NAMES:
        names.append(re.escape(file.name))
    return rf"(?<![A-Za-z0-9_-])(?:{'|'.join(names)})(?![A-Za-z0-9_-])"
