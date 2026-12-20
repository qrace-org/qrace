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

"""Writes the table of Q1ASM instructions the emulator assembles by.

The assembler that qblox-instruments ships is asked what it knows: every word in it is tried as an
instruction, a wrong call makes it name the signatures it takes, a value too large makes it name
the field and its range, and its dump shows what each instruction is assembled to.

    uv run --python 3.12 --with qblox-instruments==1.4.2 tests/reference/q1asm_table.py
"""

import re
from pathlib import Path

from q1asm_vendor import VERSION, assemble, get_assembler_path

ROOT = Path(__file__).resolve().parents[2]
TABLE = ROOT / "crates/rfqontrol-emulator/src/qblox/q1asm/table.rs"
CASES = Path(__file__).resolve().parent / "q1asm/forms.q1asm"
CASES_HEADER = "# Written by q1asm_table.py. Do not edit: change the script and run it again.\n"
WORD = re.compile(rb"(?<![a-z_0-9])[a-z][a-z_0-9]{1,20}(?![a-z_0-9])")
SIGNATURES = re.compile(r"Supported signatures: (.*?): *$", re.M)
OUT_OF_RANGE = re.compile(
    r"Instruction (\S+) argument (\d+) \(([a-z_0-9]+)\) value: \S+ out of range \((-?\d+),(-?\d+)\)"
)
REGISTER = "R#"
TOO_MANY_ARGUMENTS = "1,1,1,1,1,1,1,1"
TOO_LARGE = {REGISTER: "R99", "#": "99999999999999"}
BATCH = 200
ALL_BITS = 0xFFFFFFFF
ZERO = "0x0"
NOT_FOUND = "not found"
HEADER = f"""\
// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Every instruction of Q1ASM: what it takes, and what it is assembled to.
//!
//! Written by `tests/reference/q1asm_table.py` from what the assembler of qblox-instruments
//! {VERSION} says of itself. Do not edit: change the script and run it again.

use super::{{Definition, Emit, Form, Kind, Parameter, Value}};

#[rustfmt::skip]
pub(super) static DEFINITIONS: &[Definition] = &[
"""


def main() -> None:
    mnemonics = get_mnemonics()
    table = {mnemonic: get_forms(mnemonic) for mnemonic in mnemonics}
    TABLE.write_text(HEADER + "".join(get_definition(*item) for item in table.items()) + "];\n")
    CASES.write_text(get_cases(table))
    print(f"{len(table)} instructions, {sum(len(forms) for forms in table.values())} forms")


def get_mnemonics() -> list[str]:
    """Every word in the assembler that it takes as an instruction."""
    words = sorted({word.decode() for word in WORD.findall(get_assembler_path().read_bytes())})
    mnemonics = []
    for start in range(0, len(words), BATCH):
        batch = words[start : start + BATCH]
        errors = assemble("".join(f"{word}\n" for word in batch)).errors
        unknown = {error.line for error in errors if error.message.endswith(NOT_FOUND)}
        mnemonics += [word for line, word in enumerate(batch, 1) if line not in unknown]
    return mnemonics


def get_forms(mnemonic: str) -> list[dict]:
    found = SIGNATURES.search(assemble(f"{mnemonic} {TOO_MANY_ARGUMENTS}\n").output)
    signatures = re.findall(r'"([^"]*)"', found.group(1)) if found else [""]
    return [get_form(mnemonic, [kind for kind in signature.split(",") if kind]) for signature in signatures]


def get_form(mnemonic: str, kinds: list[str]) -> dict:
    zeros = [0] * len(kinds)
    parameters = []
    for index, kind in enumerate(kinds):
        arguments = [get_argument(other, 0) for other in kinds]
        arguments[index] = TOO_LARGE[kind]
        hit = OUT_OF_RANGE.search(assemble(f"{mnemonic} {','.join(arguments)}\n").output)
        parameters.append(
            {
                "kind": kind,
                "owner": hit.group(1),
                "position": int(hit.group(2)),
                "field": hit.group(3),
                "min": int(hit.group(4)),
                "max": int(hit.group(5)),
            }
        )
    base = get_dump(mnemonic, kinds, zeros)
    moved = []
    for index, kind in enumerate(kinds):
        values = list(zeros)
        values[index] = get_probe(kind, index)
        moved.append(get_dump(mnemonic, kinds, values))
    # The dump leaves out the status of a `stop` that is 0.
    widths = [max(len(dump[row]) for dump in [base, *moved]) for row in range(len(base))]
    base, *moved = [get_padded(dump, widths) for dump in [base, *moved]]
    for index, parameter in enumerate(parameters):
        parameter["mask"] = get_mask(mnemonic, kinds, index, base) if parameter["min"] < 0 else ALL_BITS
    return {"parameters": parameters, "emits": get_emits(kinds, base, moved)}


def get_emits(kinds: list[str], base: list[list[str]], moved: list[list[list[str]]]) -> list[dict]:
    """What a form is assembled to, from how its dump moves with each of its arguments."""
    emits = []
    for row, (mnemonic, *tokens) in enumerate(base):
        values = []
        for column, token in enumerate(tokens, 1):
            followers = [index for index in range(len(kinds)) if moved[index][row][column] != token]
            if token.startswith("R"):
                (index,) = followers
                assert moved[index][row][column] == f"R{get_probe(REGISTER, index)}"
                values.append(f"Value::Argument({index})")
                continue
            constant = int(token, 16)
            parts = [
                (index, (int(moved[index][row][column], 16) - constant).bit_length() - 1)
                for index in followers
            ]
            if not parts:
                values.append(f"Value::Constant({constant:#x})")
            elif parts == [(parts[0][0], 0)] and constant == 0:
                values.append(f"Value::Argument({parts[0][0]})")
            else:
                shifts = ", ".join(f"({index}, {shift})" for index, shift in parts)
                values.append(f"Value::Packed {{ base: {constant:#x}, parts: &[{shifts}] }}")
        emits.append({"mnemonic": mnemonic, "values": values})
    return emits


def get_mask(mnemonic: str, kinds: list[str], index: int, base: list[list[str]]) -> int:
    """The bits a negative value is kept in: what the dump shows of -1."""
    values = [0] * len(kinds)
    values[index] = -1
    dump = get_padded(get_dump(mnemonic, kinds, values), [len(row) for row in base])
    (mask,) = {
        int(token, 16)
        for row, tokens in enumerate(dump)
        for column, token in enumerate(tokens)
        if token != base[row][column]
    }
    assert mask & (mask + 1) == 0, (mnemonic, index, mask)
    return mask


def get_dump(mnemonic: str, kinds: list[str], values: list[int]) -> list[list[str]]:
    arguments = ",".join(get_argument(kind, value) for kind, value in zip(kinds, values))
    result = assemble(f"{mnemonic} {arguments}\n")
    assert result.is_accepted, (mnemonic, arguments, result.output)
    return [line.split(" ", 1)[1].replace(",", "").split() for line in result.listing]


def get_padded(dump: list[list[str]], widths: list[int]) -> list[list[str]]:
    return [row + [ZERO] * (width - len(row)) for row, width in zip(dump, widths, strict=True)]


def get_argument(kind: str, value: int) -> str:
    return f"R{value}" if kind == REGISTER else str(value)


def get_probe(kind: str, index: int) -> int:
    """A value that shows where an argument goes: a register of its own, or the lowest bit."""
    return index + 5 if kind == REGISTER else 1


def get_cases(table: dict[str, list[dict]]) -> str:
    """Every form with its least values, with its greatest, and with each one step too far."""
    least, greatest, beyond = [], [], []
    for mnemonic, forms in table.items():
        for form in forms:
            parameters = form["parameters"]
            kinds = [parameter["kind"] for parameter in parameters]
            least.append(get_line(mnemonic, kinds, [parameter["min"] for parameter in parameters]))
            greatest.append(get_line(mnemonic, kinds, [parameter["max"] for parameter in parameters]))
            for index, parameter in enumerate(parameters):
                # A register has no number below 0 to write.
                ends = ["max"] if parameter["kind"] == REGISTER else ["min", "max"]
                for end in ends:
                    values = [0] * len(parameters)
                    values[index] = parameter[end] + (1 if end == "max" else -1)
                    beyond.append(get_line(mnemonic, kinds, values))
    cases = {
        "every form with its least values": least,
        "every form with its greatest values": greatest,
        "every value one step too far": beyond,
    }
    return CASES_HEADER + "".join(f"//// {name}\n" + "".join(lines) for name, lines in cases.items())


def get_line(mnemonic: str, kinds: list[str], values: list[int]) -> str:
    arguments = ",".join(get_argument(kind, value) for kind, value in zip(kinds, values))
    return f"{mnemonic} {arguments}".rstrip() + "\n"


def get_definition(mnemonic: str, forms: list[dict]) -> str:
    lines = [f'    Definition {{\n        mnemonic: "{mnemonic}",\n        forms: &[\n']
    for form in forms:
        lines.append("            Form {\n                parameters: &[\n")
        for parameter in form["parameters"]:
            kind = "Register" if parameter["kind"] == REGISTER else "Immediate"
            lines.append(
                f'                    Parameter {{ kind: Kind::{kind}, owner: "{parameter["owner"]}", '
                f'position: {parameter["position"]}, field: "{parameter["field"]}", '
                f'min: {parameter["min"]}, max: {parameter["max"]}, mask: {parameter["mask"]:#x} }},\n'
            )
        lines.append("                ],\n                emits: &[\n")
        for emit in form["emits"]:
            values = ", ".join(emit["values"])
            lines.append(
                f'                    Emit {{ mnemonic: "{emit["mnemonic"]}", values: &[{values}] }},\n'
            )
        lines.append("                ],\n            },\n")
    lines.append("        ],\n    },\n")
    return "".join(lines)


if __name__ == "__main__":
    main()
