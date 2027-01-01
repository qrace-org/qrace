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

"""Puts the examples of a language into its repository, with the files that they read."""

import re
import shutil
from pathlib import Path

from language_programs import find_programs
from repositories import GO, Repository

ROOT = Path(__file__).resolve().parents[2]

# What the examples read: the folder of each in the repository's examples/data, and where it is in qrace.
DATA = {
    "cluster": "qrace-control/crates/interface/rust/examples/data",
    "twin": "qrace-control/crates/twin/twin/examples/data",
    "two_transmons": "qrace-tuner/crates/tuner/tests/chips/two_transmons",
    "resonator_spectroscopy": "qrace-tuner/crates/tuner/tests/data/resonator_spectroscopy",
}

GUIDE = "qrace-sdk/docs/src/running-on-hardware.md"
GUIDE_COMMENT = """// Runs a circuit of two qubits on the twin of a chip, as docs/running-on-hardware.md explains. It reads the files of the
// chip from the folder that it is run in, as {examples}/data/twin is.
"""


def write_examples(repository: Repository, folder: Path) -> None:
    """Writes the examples of all components and the program of the guide, each in a folder of its name."""
    examples_dir = folder / repository.examples
    for file in _list_examples(repository):
        place = examples_dir / place_example(file)
        place.parent.mkdir(parents=True, exist_ok=True)
        place.write_text(move_paths(file.read_text(), repository))
    _write_guide_program(repository, examples_dir)
    for name, source in DATA.items():
        shutil.copytree(ROOT / source, examples_dir / "data" / name)


def place_example(file: Path) -> Path:
    """Finds the place of an example's file: Go has a folder for each example already, and Swift gets one."""
    if file.suffix == ".swift":
        return Path(file.stem, "main.swift")
    return Path(file.parent.name if file.parent.name != "examples" else file.stem, file.name)


def move_paths(text: str, repository: Repository) -> str:
    """Rewrites the paths of the data in qrace to those in the repository, seen from its root."""
    for name, source in DATA.items():
        path_in_component = source.split("/", 1)[1]
        text = re.sub(rf"(\.\./\.\./)?{re.escape(path_in_component)}", f"{repository.examples}/data/{name}", text)
    return text


def _list_examples(repository: Repository) -> list[Path]:
    language = repository.language.lower()
    files = [
        file
        for component in ("sdk", "control", "tuner")
        for file in sorted((ROOT / f"qrace-{component}/bindings/{language}/examples").rglob("*.*"))
        if file.suffix in (".go", ".swift", ".txt")
    ]
    # Control has a Bell pair for Swift too, which the program of the guide is as well.
    return [file for file in files if not file.match("qrace-control/bindings/swift/examples/bell.*")]


def _write_guide_program(repository: Repository, examples_dir: Path) -> None:
    [program] = find_programs((ROOT / GUIDE).read_text(), repository.language.lower())
    licence = (ROOT / "qrace-sdk/bindings/go/examples/bell/main.go").read_text().split("//\n\n")[0]
    comment = GUIDE_COMMENT.format(examples=repository.examples)
    file = examples_dir / "run_on_twin" / ("main.go" if repository is GO else "main.swift")
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(f"{licence}\n{comment}" + ("" if repository is GO else "\n") + program)
