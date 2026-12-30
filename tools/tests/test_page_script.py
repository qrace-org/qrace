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
"""Tests of what turns a page of the documentation into a script."""

import socket
import subprocess
import sys

from write_page_script import write_script

PAGE = """Save it as `greeting.txt`:

```text
It's a "greeting" with $HOME
```

Then show it:

```shell
cat greeting.txt
```

It prints this:

```text
not run
```
"""


def test_a_script_does_what_its_page_says(tmp_path):
    result = subprocess.run(
        ["bash", "-c", write_script(PAGE)], cwd=tmp_path, check=True, capture_output=True, text=True
    )
    assert result.stdout == 'It\'s a "greeting" with $HOME\n'


def test_a_program_in_the_background_is_there_for_the_next_command(tmp_path):
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        port = free.getsockname()[1]
    serve = f"{sys.executable} -m http.server --bind 127.0.0.1 {port}"
    page = f"```shell,background,port-{port}\n{serve}\n```\n\n```shell\ncurl --fail http://127.0.0.1:{port}/\n```\n"
    subprocess.run(["bash", "-c", write_script(page)], cwd=tmp_path, check=True, capture_output=True)


def test_a_command_that_fails_fails_the_script(tmp_path):
    script = write_script("```shell\nfalse\n```\n\n```shell\ntrue\n```\n")
    assert subprocess.run(["bash", "-c", script], cwd=tmp_path, check=False).returncode == 1
