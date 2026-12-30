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

"""Writes the syntax tree openpulse gives each test program, for qrace-control's tests to compare with.

    uv run --python 3.12 --with 'openpulse==1.0.1' --with 'openqasm3[parser]==1.0.2' \
        tests/reference/qasm_tree_fixtures.py

A file in `tests/reference/programs/` is one program, or several: a line `//// name` starts a
case of that name, which runs to the next such line. Each case is parsed with openpulse, which
is openqasm3 and a parser of the bodies of calibrations, and the trees of a file go to `crates/interface/rust/tests/qasm/fixtures/<file>.json`, next to the programs.

A node is written as an object with the name of its class under `node`; an enumeration as the
name of its member; a number that is not finite as text; a program the reference does not parse,
as the error it raises.

openpulse places what is in the body of a calibration from the start of the body. Here it is placed
in the program, as everything else is.
"""

import argparse
import dataclasses
import enum
import json
import math
from importlib.metadata import version
from pathlib import Path

import openpulse
from openpulse import ast

REPOSITORY = Path(__file__).resolve().parents[2]
PROGRAMS = REPOSITORY / "tests/reference/programs"
FIXTURES = REPOSITORY / "crates/interface/rust/tests/qasm/fixtures"
CASE_MARK = "//// "


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("names", nargs="*", help="files to write; all of them if none is given")
    paths = sorted(PROGRAMS.rglob("*.qasm"))
    names = parser.parse_args().names or [path.stem for path in paths]

    for path in paths:
        if path.stem not in names:
            continue
        cases = [
            {"name": name, "program": program, **parse_program(program)}
            for name, program in get_cases(path)
        ]
        reference = f"openpulse {version('openpulse')}, openqasm3 {version('openqasm3')}"
        fixture = {"reference": reference, "cases": cases}
        (FIXTURES / f"{path.stem}.json").write_text(
            json.dumps(fixture, indent=1, ensure_ascii=False, allow_nan=False) + "\n"
        )
        print(f"wrote {path.stem}: {len(cases)} cases")


def get_cases(path: Path) -> list[tuple[str, str]]:
    """The programs of a file, each with its name. A file with no case marks is one program."""
    text = path.read_text()
    if CASE_MARK not in text:
        return [(path.stem, text)]
    cases = []
    for part in text.split(CASE_MARK)[1:]:
        name, _, program = part.partition("\n")
        cases.append((name.strip(), program))
    return cases


def parse_program(program: str) -> dict:
    """The tree of a program; for one the reference does not parse, what it raises."""
    try:
        return {"tree": to_json(openpulse.parse(program), program)}
    except Exception as error:  # noqa: BLE001 - whatever the reference raises is the fixture
        return {"error": f"{type(error).__name__}: {error}"}


def to_json(value, program: str):
    """Reduces a tree to plain JSON values."""
    if isinstance(value, ast.Span):
        return dataclasses.asdict(value)
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        fields = {field.name: getattr(value, field.name) for field in dataclasses.fields(value)}
        node = {"node": type(value).__name__, **to_json(fields, program)}
        if isinstance(value, (ast.CalibrationStatement, ast.CalibrationDefinition)):
            move_into_program(node["body"], *get_body_start(value.span, program))
        return node
    if isinstance(value, dict):
        return {key: to_json(item, program) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [to_json(item, program) for item in value]
    if isinstance(value, enum.Enum):
        return value.name
    if isinstance(value, float) and not math.isfinite(value):
        return repr(value)
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    raise TypeError(f"a {type(value).__name__} in a syntax tree")


def get_body_start(span, program: str) -> tuple[int, int]:
    """The line and the column after the `{` of the calibration that starts at `span`."""
    lines = program.split("\n")
    start = sum(len(line) + 1 for line in lines[: span.start_line - 1]) + span.start_column
    before = program[: program.index("{", start) + 1]
    return before.count("\n") + 1, len(before) - (before.rfind("\n") + 1)


def move_into_program(value, line: int, column: int) -> None:
    """Changes every span of a body, counted from the body's start, to its place in the program."""
    if isinstance(value, list):
        for item in value:
            move_into_program(item, line, column)
    if not isinstance(value, dict):
        return
    for key, item in value.items():
        if key != "span":
            move_into_program(item, line, column)
        elif item is not None:
            for edge in ("start", "end"):
                if item[f"{edge}_line"] == 1:
                    item[f"{edge}_column"] += column
                item[f"{edge}_line"] += line - 1


if __name__ == "__main__":
    main()
