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

"""Runs the Q1ASM assembler that qblox-instruments ships, as its dummy cluster does."""

import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from importlib.metadata import version
from pathlib import Path

import qblox_instruments

VERSION = version("qblox-instruments")
SOURCE = "program.q1asm"
ASSEMBLERS = {"win32": "q1asm_windows.exe", "darwin": "q1asm_macos"}
DEFAULT_ASSEMBLER = "q1asm_linux"
DUMPED = re.compile(r"^\d+:")
# The column and the text are absent from some errors: one of a label has no column, and one of
# the whole program has no place at all.
LOCATED = re.compile(rf"^{re.escape(SOURCE)}:(\d+)(?::(\d+))?: (.*)$")
# An error of a label's value has the line of the program after it.
RANGE_END = re.compile(r"(out of range \(-?\d+,-?\d+\)).*$")
TOO_LONG = re.compile(r"^Program too long.*$")
WARNING = "Warning: "
# A warning is written into the middle of the dump, so none is asked for.
LOG_LEVEL = "error"


@dataclass(frozen=True)
class Error:
    """One error of the assembler: where it is, 1 for the first line and 0 for the first column."""

    line: int | None
    column: int | None
    message: str


@dataclass(frozen=True)
class Assembly:
    is_accepted: bool
    listing: list[str]
    errors: list[Error]
    output: str


def assemble(program: str) -> Assembly:
    """Assembles a program, with the dump of what it was assembled to."""
    with tempfile.TemporaryDirectory(prefix="rfqontrol-q1asm-") as directory:
        (Path(directory) / SOURCE).write_bytes(program.encode())
        process = subprocess.run(
            [str(get_assembler_path()), "-l", LOG_LEVEL, "-d", "-o", "program", SOURCE],
            cwd=directory,
            capture_output=True,
            text=True,
            check=False,
        )
    output = process.stdout + process.stderr
    lines = output.splitlines()
    return Assembly(
        is_accepted=process.returncode == 0,
        listing=[re.sub(r"\s+", " ", line) for line in lines if DUMPED.match(line)],
        errors=get_errors(lines),
        output=output,
    )


def get_assembler_path() -> Path:
    name = ASSEMBLERS.get(sys.platform, DEFAULT_ASSEMBLER)
    return Path(qblox_instruments.__file__).parent / "assemblers" / name


def get_errors(lines: list[str]) -> list[Error]:
    errors = []
    for line in lines:
        located = LOCATED.match(line)
        if located and not located.group(3).startswith(WARNING):
            column = located.group(2)
            message = RANGE_END.sub(r"\1", located.group(3)).rstrip(": ")
            errors.append(Error(int(located.group(1)), None if column is None else int(column), message))
        elif TOO_LONG.match(line):
            errors.append(Error(None, None, line.strip()))
    return list(dict.fromkeys(errors))
