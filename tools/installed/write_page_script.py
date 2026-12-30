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
"""Writes the commands of a page of the documentation as one shell script, which does what a reader of the page does.

python tools/installed/write_page_script.py docs/src/tutorial.md > tutorial.sh

A block of `shell` is run. A file is written where the page says "Save this as `name`" or "Save it as `name`" before a block. Other blocks are only shown.
"""

import re
import shlex
import sys
from pathlib import Path

BLOCK = re.compile(r"^```(\S+)\n(.*?)^```$", re.MULTILINE | re.DOTALL)
FILE_NAME = re.compile(r"\bSave (?:this|it) as\s+`([^`]+)`:\s*$")


def main(page: str) -> None:
    """Prints the script of a page."""
    print(write_script(Path(page).read_text()))


def write_script(page: str) -> str:
    """Turns the blocks of a page into a script, in their order."""
    commands = ["set -eu"]
    end_of_last = 0
    for block in BLOCK.finditer(page):
        kind, text = block.groups()
        file_name = FILE_NAME.search(page[end_of_last : block.start()])
        end_of_last = block.end()
        if file_name:
            commands.append(f"printf %s {shlex.quote(text)} > {shlex.quote(file_name[1])}")
        elif kind == "shell":
            commands.append(text)
    return "\n".join(commands)


if __name__ == "__main__":
    main(sys.argv[1])
