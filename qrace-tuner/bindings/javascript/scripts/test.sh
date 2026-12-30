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

# Installs the package in a project as a user does, with qrace-control's own for its twin, and there runs the tests, the
# example and those of the docs. The package is the one given, or else one built now.
#
#   scripts/test.sh [package.tgz]

set -eu

javascript_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$javascript_dir/../.." && pwd)
package=$(realpath "${1:-$("$javascript_dir/scripts/build-package.sh")}")
control_dir=$("$javascript_dir/../scripts/find-control.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

cd "$control_dir/bindings/javascript"
npm ci --silent --no-audit --no-fund
npm run --silent build
control_package="$work_dir/$(npm pack --silent --pack-destination "$work_dir")"

cd "$work_dir"
cp -R "$javascript_dir/tests" "$javascript_dir/examples" "$javascript_dir/tsconfig.json" .
echo '{ "private": true }' > package.json
npm install --silent --offline --no-audit --no-fund "$package" "$control_package"

echo "The types of the tests and of the example:"
tsc="$javascript_dir/node_modules/.bin/tsc"
types="$javascript_dir/node_modules/@types"
"$tsc" --typeRoots "$types"
"$tsc" --ignoreConfig --noEmit --strict --allowJs --checkJs --module nodenext --target es2024 \
    --types node --typeRoots "$types" examples/tune-qubit.mjs
echo "ok"

# The files that the tests and the examples read, at the paths that they have in the repository.
mkdir chips data
cp -R "$repository_dir/crates/tuner/tests/chips/two_transmons" chips
cp -R "$repository_dir/crates/tuner/tests/data/resonator_spectroscopy" data
cd chips/two_transmons

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The tests:"
    node --test "$work_dir/tests/*.test.mts"
fi

echo "The example:"
node "$work_dir/examples/tune-qubit.mjs" > "$work_dir/output.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/output.txt"
echo "ok"

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The minimal backend:"
    cp "$repository_dir/examples/minimal-backend/javascript/backend.mjs" "$work_dir"
    python3 "$repository_dir/examples/minimal-backend/check.py" node "$work_dir/backend.mjs"
fi

echo "The examples of the docs:"
for page in "$javascript_dir/README.md" "$repository_dir/docs/src/reference/javascript.md"; do
    rm -f "$work_dir"/example*.mjs
    awk -v folder="$work_dir" '
        /^```js$/ { file = folder "/example" ++count ".mjs"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.mjs" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.mjs; do
        output=$(node "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
