#!/bin/sh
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

# Installs `qrace[all]` from wheels into an empty environment, as a user does, and tries its parts together: the command
# and its manual, and the libraries. Then it does what the tutorial of the documentation says, with these wheels and this
# repository in place of the published ones.
#
#   tools/installed/check.sh <folder of the wheels>

set -eu

tools_dir=$(cd "$(dirname "$0")" && pwd)
root_dir=$(cd "$tools_dir/../.." && pwd)
wheels_dir=$(cd "$1" && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
cd "$work_dir"

uv venv --quiet --seed --python 3.12
# Each by its file: one that is published already is not to take its place.
uv pip install --quiet "$wheels_dir"/qrace_*.whl "qrace[all] @ file://$(echo "$wheels_dir"/qrace-[0-9]*.whl)"
export PATH="$work_dir/.venv/bin:$PATH"

echo "The command and its manual:"
printf 'OPENQASM 3.0;\ninclude "stdgates.inc";\nqubit[2] q;\nh q[0];\ncx q[0], q[1];\nbit[2] c = measure q;\n' > bell.qasm
qrace run bell.qasm --shots 100 --seed 7 | grep "^100 shots, seed 7$"
for page in qrace qrace-run qrace-draw; do
    [ -s ".venv/share/man/man1/$page.1" ] || { echo "there is no manual page of $page" >&2; exit 1; }
done

echo "The libraries:"
python "$tools_dir/try_together.py"

echo "The tutorial:"
# From these files alone, or a version that is published already could take the place of this one.
python -m pip download --quiet --dest others numpy
export PIP_NO_INDEX=1 PIP_PRE=1 PIP_FIND_LINKS="$wheels_dir $work_dir/others" PIP_DISABLE_PIP_VERSION_CHECK=1
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.file://$root_dir.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/qrace-org/qrace.git
mkdir tutorial
python "$tools_dir/write_page_script.py" "$root_dir/docs/src/tutorial.md" > tutorial.sh
(cd tutorial && bash ../tutorial.sh) > tutorial.log 2>&1 || { cat tutorial.log >&2; exit 1; }
for line in "00  506 " "On the chip: " "defcal x "; do
    grep "^$line" tutorial.log || { echo "the tutorial has not printed: $line" >&2; cat tutorial.log >&2; exit 1; }
done
