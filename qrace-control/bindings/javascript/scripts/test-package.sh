#!/bin/sh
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

# Installs the package in a folder of its own, as a user does, and runs the example there. The
# package is the one given, or else one packed now.
#
#   scripts/test-package.sh [package.tgz]

set -eu

javascript_dir=$(cd "$(dirname "$0")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

if [ $# -gt 0 ]; then
    cp "$1" "$work_dir/package.tgz"
else
    packed=$(cd "$javascript_dir" && npm pack --silent --pack-destination "$work_dir")
    mv "$work_dir/$packed" "$work_dir/package.tgz"
fi

cp "$javascript_dir/examples/bell.mjs" "$work_dir"
cp "$javascript_dir"/../../crates/twin/twin/examples/data/* "$work_dir"
cd "$work_dir"
echo '{ "private": true }' > package.json
npm install --silent --offline --no-audit --no-fund ./package.tgz
node bell.mjs > output.txt
diff "$javascript_dir/examples/bell.txt" output.txt
"$javascript_dir/node_modules/.bin/tsc" --noEmit --strict --allowJs --checkJs \
    --module nodenext --target es2024 \
    --types node --typeRoots "$javascript_dir/node_modules/@types" bell.mjs
echo "The example runs from the installed package."
