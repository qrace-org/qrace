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

# Installs the package as a user does, and runs the example, those of the docs and R's own check.
# The package is the archive given, or else one made now.
#
#   scripts/test-package.sh [archive]

set -eu

# R writes the lines of a drawing as codes where the locale has no such letters.
export LC_ALL=C.UTF-8

r_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$r_dir/../.." && pwd)
archive=$(realpath "${1:-$("$r_dir/scripts/build-package.sh")}")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/library"
export R_LIBS="$work_dir/library"
Rscript -e 'install.packages(commandArgs(TRUE), lib = Sys.getenv("R_LIBS"), repos = NULL)' "$archive"
cd "$work_dir"

echo "The example:"
Rscript "$r_dir/examples/bell.R" > output.txt
diff "$r_dir/examples/bell.txt" output.txt
echo "ok"

if ! tar -xzOf "$archive" alqontrol/DESCRIPTION | grep -q "^Packaged: [^;]*; alqontrol$"; then
    echo "The package names who built it" >&2
    exit 1
fi

echo "R's own check:"
R CMD check --no-manual "$archive" > check.txt || { cat check.txt >&2; exit 1; }
# It takes a warning for no failure, such as a function with no page in the manual.
if grep "WARNING" check.txt; then
    cat check.txt >&2
    exit 1
fi
tail -n 5 check.txt | grep "^Status"
# It says nothing of the smaller faults of a page, such as a word in braces with no macro before them.
tar -xzf "$archive" -C "$work_dir"
Rscript -e 'for (page in commandArgs(TRUE)) print(tools::checkRd(page))' "$work_dir"/alqontrol/man/*.Rd > pages.txt
if [ -s pages.txt ]; then
    cat pages.txt >&2
    exit 1
fi
echo "ok"

echo "The examples of the docs:"
for page in bindings/r/README.md docs/src/getting-started.md docs/src/tutorial.md docs/src/reference/r.md; do
    awk -v folder="$work_dir" '
        /^```r$/ { file = folder "/example" ++count ".R"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$repository_dir/$page"
    [ -e "$work_dir/example1.R" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.R; do
        output=$(Rscript "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        rm "$example"
        echo "ok      $page"
    done
done
