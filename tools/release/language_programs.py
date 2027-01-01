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

"""Finds the programs of each language in a page of the documentation."""

import re

PROGRAM = re.compile(
    r"^```(python|js|java|csharp|cpp|go|rust|swift|dart|ruby|r)(?:,ignore)?\n(.*?)^```$", re.MULTILINE | re.DOTALL
)


def find_programs(text: str, language: str) -> list[str]:
    """Finds the programs of a page in a language."""
    return [code for tag, code in PROGRAM.findall(text) if tag == language]


def keep_programs(text: str, language: str) -> str:
    """Leaves out the programs in other languages, and a paragraph that introduces nothing else."""
    kept = ""
    for group in re.split(r"((?:^```(?:\w+)(?:,ignore)?\n.*?^```$\n*)+)", text, flags=re.MULTILINE | re.DOTALL):
        programs = PROGRAM.findall(group) if group.startswith("```") else []
        if not programs:
            kept += group
            continue
        own = PROGRAM.sub(lambda program: _keep_program(program, language), group).strip()
        if own:
            kept += re.sub(r"\n{3,}", "\n\n", own) + "\n\n"
        else:
            kept = _drop_introduction(kept)
    return kept


def _keep_program(program: re.Match[str], language: str) -> str:
    return f"```{language}\n{program[2]}```" if program[1] == language else ""


def _drop_introduction(text: str) -> str:
    """Drops the last paragraph, if it ends as one that says what comes next."""
    paragraphs = text.rstrip().split("\n\n")
    if paragraphs[-1].endswith(":"):
        paragraphs.pop()
    return "\n\n".join(paragraphs) + "\n\n"
