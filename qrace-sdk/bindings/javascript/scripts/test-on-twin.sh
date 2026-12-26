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

# Runs circuits on rfqontrol's twin of a chip, from this package and that of rfqontrol, both
# installed in a project of their own. rfqontrol is the commit in Cargo.toml, or the checkout that
# RFQONTROL_SOURCE names.

set -eu

javascript_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$javascript_dir/../.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

rfqontrol_dir=${RFQONTROL_SOURCE:-$("$repository_dir/bindings/scripts/copy-rfqontrol.sh")}
cd "$rfqontrol_dir/bindings/javascript"
npm ci --silent --no-audit --no-fund
npm run --silent build
npm pack --silent --pack-destination "$work_dir"
cd "$javascript_dir"
npm pack --silent --pack-destination "$work_dir"

cp "$repository_dir"/examples/twin/* "$javascript_dir"/tests/on-twin/* "$work_dir"
cp "$repository_dir/docs/src/running-on-hardware.md" "$work_dir"
cd "$work_dir"
echo '{ "private": true }' > package.json
npm install --silent --offline --no-audit --no-fund ./*.tgz
node --test twin.test.mjs
