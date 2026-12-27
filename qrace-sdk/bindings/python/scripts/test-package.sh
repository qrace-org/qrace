#!/bin/sh
# This code is part of alqontrol.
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

# Installs the wheel as a user does, and runs the example and those of the docs. The wheel is the one given, or else one
# made now.
#
#   scripts/test-package.sh [wheel]

set -eu

python_dir=$(cd "$(dirname "$0")/.." && pwd)
docs_dir="$python_dir/../../docs/src"
wheel=$(realpath "${1:-$("$python_dir/scripts/build-package.sh")}")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
cd "$work_dir"
uv venv --quiet --python 3.10
uv pip install --quiet "$wheel"

echo "The example:"
.venv/bin/python -W error "$python_dir/examples/bell.py" > output.txt
diff "$python_dir/examples/bell.txt" output.txt
echo "ok"

echo "The examples of the docs:"
for page in "$python_dir/README.md" "$docs_dir/getting-started.md" "$docs_dir/tutorial.md" "$docs_dir/reference/python.md"; do
    rm -f example*.py
    awk '
        /^```python$/ { file = "example" ++count ".py"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e example1.py ] || { echo "$page has no example" >&2; exit 1; }
    for example in example*.py; do
        output=$(.venv/bin/python -W error "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
