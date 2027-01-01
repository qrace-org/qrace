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

"""The repositories that Go and Swift fetch their packages from, which the releases of qrace write."""

import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from version import make_go_version

DOCUMENTS = ("README.md", "AGENTS.md", "CHANGELOG.md", "CONTRIBUTING.md", "CREDITS.md", "LICENSE", "NOTICE")


@dataclass(frozen=True)
class Repository:
    """What is special to the repository of a language.

    Attributes:
        name: Its name, which the archive and the folder in it have too.
        language: The language, as it is written.
        manifest: A file at its root.
        line: A line of that file which no other repository has there.
        examples: The folder of its examples.
        content: The files and folders that every release has.
        libraries: The files that only a partial release may lack.
        make_tag: Makes the tag of a version.
    """

    name: str
    language: str
    manifest: str
    line: str
    examples: str
    content: tuple[str, ...]
    libraries: tuple[str, ...]
    make_tag: Callable[[str], str]


GO = Repository(
    name="qrace-go",
    language="Go",
    manifest="go.mod",
    line="module github.com/qrace-org/qrace-go",
    examples="examples",
    content=(*DOCUMENTS, ".github/workflows", "control", "docs", "examples", "sdk", "tuner"),
    libraries=tuple(
        f"{library}_{system}"
        for library in (
            "sdk/internal/native/libqrace_ffi",
            "control/internal/native/control/libqrace_control_ffi",
            "control/internal/native/twin/libqrace_twin_ffi",
            "tuner/internal/native/libqrace_tuner_ffi",
        )
        for system in ("darwin_arm64.dylib", "linux_amd64.so", "linux_arm64.so")
    ),
    make_tag=make_go_version,
)

SWIFT = Repository(
    name="qrace-swift",
    language="Swift",
    manifest="Package.swift",
    line='    name: "qrace-swift",',
    examples="Examples",
    content=(
        *DOCUMENTS,
        ".github/workflows",
        "Examples",
        "Sources/QraceControl",
        "Sources/QraceSDK",
        "Sources/QraceTuner",
        "Tests",
        "docs",
    ),
    libraries=(),
    make_tag=lambda version: f"v{version}",
)
