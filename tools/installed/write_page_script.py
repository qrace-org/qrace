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

A block of `shell` is run. One of `shell,background` is left running, once it answers on its port. A file is written where
the page says "Save this as `name`" or "Save it as `name`" before a block. Other blocks are only shown.
"""

import re
import shlex
import sys
from pathlib import Path

# The port of the one program that the pages start.
PORT = 8010

BLOCK = re.compile(r"^```(\S+)\n(.*?)^```$", re.MULTILINE | re.DOTALL)
FILE_NAME = re.compile(r"\bSave (?:this|it) as\s+`([^`]+)`:\s*$")

HEAD = """set -eu
trap 'kill $(jobs -p) 2>/dev/null || true; wait' EXIT
"""


def main(page: str) -> None:
    """Prints the script of a page."""
    print(write_script(Path(page).read_text()))


def write_script(page: str) -> str:
    """Turns the blocks of a page into a script, in their order."""
    commands = [HEAD]
    end_of_last = 0
    for block in BLOCK.finditer(page):
        kind, text = block.groups()
        file_name = FILE_NAME.search(page[end_of_last : block.start()])
        end_of_last = block.end()
        if file_name:
            commands.append(f"printf %s {shlex.quote(text)} > {shlex.quote(file_name[1])}")
        elif kind == "shell":
            commands.append(text)
        elif kind == "shell,background":
            commands.append(_write_background(text))
    return "\n".join(commands)


def _write_background(command: str) -> str:
    """Writes a command that is left running, and a wait of at most a minute until it answers."""
    waiting = (
        f"curl --silent --output /dev/null --retry 60 --retry-delay 1 --retry-connrefused http://localhost:{PORT}/"
    )
    return f"{command.strip()} > background.log 2>&1 &\n{waiting} || {{ cat background.log >&2; exit 1; }}"


if __name__ == "__main__":
    main(sys.argv[1])
