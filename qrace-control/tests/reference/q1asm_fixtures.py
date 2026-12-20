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

"""Writes what the assembler of qblox-instruments makes of each Q1 program of the tests.

The programs are the cases in `tests/reference/q1asm/`, and every program the Qblox compiler's
fixtures hold. The emulator's assembler is compared with the result.

    uv run --python 3.12 --with qblox-instruments==1.4.2 tests/reference/q1asm_fixtures.py

A case starts at a line `//// name`. A name that ends in `!` has its body's escapes, as `\\r`,
replaced. One that ends in `[x100]` has the first line of its body 100 times, which the fixture
says in `repeat_count` and does not write out. A fixture keeps the last 1024 instructions of what
a program is assembled to, and how many there are; or the errors of one that is refused, and the
log if it is short.
"""

import json
import re
from pathlib import Path

from q1asm_vendor import assemble

ROOT = Path(__file__).resolve().parents[2]
CASES = Path(__file__).resolve().parent / "q1asm"
COMPILED = ROOT / "crates/rfqontrol-qblox/tests/fixtures"
FIXTURES = ROOT / "crates/rfqontrol-emulator/tests/fixtures/q1asm.json"
CASE_START = re.compile(r"^//// ?(.*)$", re.M)
REPEATED = re.compile(r" \[x(\d+)\]$")
ESCAPED = "!"
LISTING_END_LENGTH = 1024
# a log longer than this is not kept: its errors are
MAX_LOG_LENGTH = 16384


def main() -> None:
    cases = get_cases() + get_compiled_programs()
    names = [name for name, *_ in cases]
    assert len(names) == len(set(names)), "two cases share a name"
    fixtures = [get_fixture(*case) for case in cases]
    FIXTURES.parent.mkdir(parents=True, exist_ok=True)
    lines = ",\n".join(json.dumps(fixture, ensure_ascii=True) for fixture in fixtures)
    FIXTURES.write_text(f"[\n{lines}\n]\n")
    accepted = sum(fixture["is_accepted"] for fixture in fixtures)
    print(f"{len(fixtures)} programs: {accepted} accepted, {len(fixtures) - accepted} refused")


def get_cases() -> list[tuple[str, str, int]]:
    """Each case as its name, its program and how many times the first line of that is run."""
    cases = []
    for path in sorted(CASES.glob("*.q1asm")):
        blocks = CASE_START.split(path.read_text())
        for name, body in zip(blocks[1::2], blocks[2::2]):
            body = body.removeprefix("\n")
            if name.endswith(ESCAPED):
                body = body.encode().decode("unicode_escape").encode("latin-1").decode()
            repeated = REPEATED.search(name)
            cases.append((f"{path.stem}: {name}", body, int(repeated.group(1)) if repeated else 1))
    return cases


def get_compiled_programs() -> list[tuple[str, str, int]]:
    """Every distinct program of the compiler's fixtures, under the first place it is found."""
    programs: dict[str, str] = {}
    for path in sorted(COMPILED.glob("*.json")):
        for place, program in get_programs(json.loads(path.read_text()), path.stem):
            programs.setdefault(program, place)
    return [(f"compiled: {place}", program, 1) for program, place in programs.items()]


def get_programs(value: object, place: str) -> list[tuple[str, str]]:
    if isinstance(value, list):
        return [found for item in value for found in get_programs(item, place)]
    if not isinstance(value, dict):
        return []
    found = []
    for key, item in value.items():
        if key == "program" and isinstance(item, str):
            found.append((place, item))
        else:
            found += get_programs(item, f"{place}/{key}")
    return found


def get_fixture(name: str, program: str, repeat_count: int) -> dict:
    first, separator, rest = program.partition("\n")
    result = assemble((first + separator) * repeat_count + rest)
    return {
        "name": name,
        "program": program,
        "repeat_count": repeat_count,
        "is_accepted": result.is_accepted,
        "instruction_count": len(result.listing),
        "listing_end": result.listing[-LISTING_END_LENGTH:],
        "errors": [
            {"line": error.line, "column": error.column, "message": error.message}
            for error in result.errors
        ],
        "log": result.log if len(result.log) <= MAX_LOG_LENGTH else None,
    }


if __name__ == "__main__":
    main()
