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

# Runs circuits on rfqontrol's twin of a chip, with this package and that of rfqontrol, which is the commit in
# Cargo.toml, or the checkout that RFQONTROL_SOURCE names. The package is the archive given, or else one made now.
#
#   scripts/test-on-twin.sh [archive]

set -eu

r_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=$(realpath "${1:-$("$r_dir/scripts/build-package.sh")}")
rfqontrol_dir=${RFQONTROL_SOURCE:-$("$r_dir/../scripts/copy-rfqontrol.sh")}
rfqontrol_archive=$("$rfqontrol_dir/bindings/r/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/library"
export R_LIBS="$work_dir/library"
R CMD INSTALL --library="$R_LIBS" "$archive" "$rfqontrol_archive"

cd "$r_dir/tests-on-twin"
Rscript twin.R

echo "The example of the docs:"
awk '/^```r$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$r_dir/../../docs/src/running-on-hardware.md" > "$work_dir/example.R"
cd "$r_dir/../../examples/twin"
Rscript "$work_dir/example.R" | grep '^11: '
