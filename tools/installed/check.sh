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
# and its manual, the libraries, and circuits sent to a backend that a user made in a folder. Then it does what the tutorial
# of the documentation says, with these wheels and this repository in place of the published ones.
#
#   tools/installed/check.sh <folder of the wheels>

set -eu

tools_dir=$(cd "$(dirname "$0")" && pwd)
root_dir=$(cd "$tools_dir/../.." && pwd)
wheels_dir=$(cd "$1" && pwd)
work_dir=$(mktemp -d)
backend=
trap '[ -z "$backend" ] || kill "$backend"; wait; rm -rf "$work_dir"' EXIT
cd "$work_dir"

uv venv --quiet --python 3.12
version=$(basename "$wheels_dir"/qrace-[0-9]*.whl | cut -d- -f2)
uv pip install --quiet --find-links "$wheels_dir" "qrace[all]==$version"
export PATH="$work_dir/.venv/bin:$PATH"

echo "The command and its manual:"
printf 'OPENQASM 3.0;\ninclude "stdgates.inc";\nqubit[2] q;\nh q[0];\ncx q[0], q[1];\nbit[2] c = measure q;\n' > bell.qasm
qrace run bell.qasm --shots 100 --seed 7 | grep "^100 shots, seed 7$"
for page in qrace qrace-run qrace-backend qrace-backend-provision; do
    [ -s ".venv/share/man/man1/$page.1" ] || { echo "there is no manual page of $page" >&2; exit 1; }
done
qrace help backend | grep "provision"

echo "The libraries, and a backend:"
port=$(python -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
qrace backend provision sim_2q --device sim_2q --folder . --port "$port" > /dev/null
if find sim_2q -exec ls -ld {} + | grep -v "^[d-]...------"; then
    echo "others can read these files of an instance" >&2
    exit 1
fi
qrace backend start --host 127.0.0.1 --env-file sim_2q/backend.env > backend.log 2>&1 &
backend=$!
python "$tools_dir/try_together.py" "http://localhost:$port" sim_2q/client.key || { cat backend.log >&2; exit 1; }

echo "The tutorial:"
kill "$backend"
wait "$backend" || true
backend=
mkdir tutorial
python "$tools_dir/write_page_script.py" "$root_dir/docs/src/tutorial.md" > tutorial.sh
# pip would take a published version that is newer.
printf "%s==$version\n" qrace qrace-control qrace-tuner qrace-backend > versions.txt
export PIP_CONSTRAINT="$work_dir/versions.txt" PIP_FIND_LINKS="$wheels_dir" PIP_DISABLE_PIP_VERSION_CHECK=1
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0="url.file://$root_dir.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/qrace-org/qrace.git
(cd tutorial && bash ../tutorial.sh) > tutorial.log 2>&1 || { cat tutorial.log >&2; exit 1; }
grep "^00  506 " tutorial.log
grep "^defcal x " tutorial.log
