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

# Runs circuits on rfqontrol's twin of a chip, with this wheel and that of rfqontrol, which is the commit in Cargo.toml,
# or the checkout that RFQONTROL_SOURCE names. The wheel is the one given, or else one made now.
#
#   scripts/test-on-twin.sh [wheel]

set -eu

python_dir=$(cd "$(dirname "$0")/.." && pwd)
wheel=$(realpath "${1:-$("$python_dir/scripts/build-package.sh")}")
rfqontrol_dir=${RFQONTROL_SOURCE:-$("$python_dir/../scripts/copy-rfqontrol.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
cd "$work_dir"
uv venv --quiet --python 3.10
uv build --wheel --python 3.10 --out-dir rfqontrol "$rfqontrol_dir/bindings/python"
uv pip install --quiet "$wheel" rfqontrol/*.whl pytest==9.2.0

.venv/bin/python -m pytest -p no:cacheprovider "$python_dir/tests_on_twin"

echo "The example of the docs:"
awk '/^```python$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$python_dir/../../docs/src/running-on-hardware.md" > example.py
cd "$python_dir/../../examples/twin"
"$work_dir/.venv/bin/python" "$work_dir/example.py" | grep '^11: '
