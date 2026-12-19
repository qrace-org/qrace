# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Writes the syntax tree openqasm3 gives each test program, for rfqontrol's tests to compare with.

    uv run --python 3.12 --with 'openqasm3[parser]==1.0.2' \
        tests/reference/qasm_tree_fixtures.py

A file in `tests/reference/programs/` is one program, or several: a line `//// name` starts a
case of that name, which runs to the next such line. Each case is parsed with openqasm3, and the
trees of a file go to `crates/rfqontrol-qasm/tests/fixtures/<file>.json`, next to the programs.

A node is written as an object with the name of its class under `node`; an enumeration as the
name of its member; a number that is not finite as text; a program openqasm3 does not parse,
as the error it raises.
"""

import argparse
import dataclasses
import enum
import json
import math
from importlib.metadata import version
from pathlib import Path

import openqasm3
from openqasm3 import ast

REPOSITORY = Path(__file__).resolve().parents[2]
PROGRAMS = REPOSITORY / "tests/reference/programs"
FIXTURES = REPOSITORY / "crates/rfqontrol-qasm/tests/fixtures"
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
        fixture = {"reference": f"openqasm3 {version('openqasm3')}", "cases": cases}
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
        return {"tree": to_json(openqasm3.parse(program))}
    except Exception as error:  # noqa: BLE001 - whatever the reference raises is the fixture
        return {"error": f"{type(error).__name__}: {error}"}


def to_json(value):
    """Reduces a tree to plain JSON values."""
    if isinstance(value, ast.Span):
        return dataclasses.asdict(value)
    if dataclasses.is_dataclass(value) and not isinstance(value, type):
        fields = {field.name: getattr(value, field.name) for field in dataclasses.fields(value)}
        return {"node": type(value).__name__, **to_json(fields)}
    if isinstance(value, dict):
        return {key: to_json(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [to_json(item) for item in value]
    if isinstance(value, enum.Enum):
        return value.name
    if isinstance(value, float) and not math.isfinite(value):
        return repr(value)
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    raise TypeError(f"a {type(value).__name__} in a syntax tree")


if __name__ == "__main__":
    main()
