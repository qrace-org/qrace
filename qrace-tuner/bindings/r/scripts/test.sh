#!/bin/sh
# This code is part of rfqontrol-tuner.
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
# Installs the package in a library of its own, as a user does, and runs R's own check, the tests, the example and
# those of the docs with it, on the twin of rfqontrol's own package. The package is the archive given, or else one built
# now.
#
#   scripts/test.sh [archive]
#
# RFQONTROL_SOURCE is where rfqontrol's source is, if not the one that Cargo.toml names.

set -eu

# R's check warns of names it cannot show in the locale it runs in.
export LC_ALL=C.UTF-8

r_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$r_dir/../.." && pwd)
archive=$(realpath "${1:-$("$r_dir/scripts/build-package.sh")}")
rfqontrol_dir=${RFQONTROL_SOURCE:-$("$r_dir/../scripts/copy-rfqontrol.sh")}
rfqontrol_archive=$("$rfqontrol_dir/bindings/r/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/library"
export R_LIBS="$work_dir/library"
Rscript -e 'install.packages(commandArgs(TRUE), lib = Sys.getenv("R_LIBS"), repos = NULL)' \
    "$rfqontrol_archive" "$archive"

if ! tar -xzOf "$archive" rfqontrol.tuner/DESCRIPTION | grep -q "^Packaged: [^;]*; rfqontrol.tuner$"; then
    echo "The package names who built it" >&2
    exit 1
fi

echo "R's own check:"
R CMD check --no-manual --output="$work_dir" "$archive" > "$work_dir/check.txt" ||
    { cat "$work_dir/check.txt" >&2; exit 1; }
if grep "WARNING" "$work_dir/check.txt"; then
    cat "$work_dir/check.txt" >&2
    exit 1
fi
grep "NOTE$\|^Status" "$work_dir/check.txt"
Rscript -e 'for (page in commandArgs(TRUE)) print(tools::checkRd(page))' "$r_dir"/man/*.Rd > "$work_dir/pages.txt"
if [ -s "$work_dir/pages.txt" ]; then
    cat "$work_dir/pages.txt" >&2
    exit 1
fi
echo "ok"

# The files that the tests and the examples read.
cd "$repository_dir/crates/tuner/tests/chips/two_transmons"

for test in "$r_dir"/tests/*.R; do
    echo "$(basename "$test"):"
    TESTS_DIR="$r_dir/tests" Rscript "$test"
done

echo "The example:"
Rscript "$r_dir/examples/tune_qubit.R" > "$work_dir/output.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/output.txt"
echo "ok"

echo "The minimal backend:"
python3 "$repository_dir/examples/minimal-backend/check.py" Rscript "$repository_dir/examples/minimal-backend/r/backend.R"

echo "The examples of the docs:"
for page in "$r_dir/README.md" "$repository_dir/docs/src/reference/r.md"; do
    awk -v folder="$work_dir" '
        /^```r$/ { count++; file = folder "/example" count ".R"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.R" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.R; do
        output=$(Rscript "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        rm "$example"
        echo "ok"
    done
done
