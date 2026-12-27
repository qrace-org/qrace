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
#
# Installs the package as a user does, and runs the example, those of the docs and R's own check of the manual.
# The package is the archive given, or else one made now.
#
#   scripts/test-package.sh [archive]

set -eu

r_dir=$(cd "$(dirname "$0")/.." && pwd)
archive=$(realpath "${1:-$("$r_dir/scripts/build-package.sh")}")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
mkdir "$work_dir/library" "$work_dir/data"
export R_LIBS="$work_dir/library"
Rscript -e 'install.packages(commandArgs(TRUE), lib = Sys.getenv("R_LIBS"), repos = NULL)' "$archive"
cd "$work_dir/data"
cp "$r_dir"/../../crates/twin/twin/examples/data/* .

echo "The example:"
Rscript "$r_dir/examples/bell.R" > output.txt
diff "$r_dir/examples/bell.txt" output.txt
echo "ok"

echo "The manual:"
Rscript - <<END
problems <- c(
  capture.output(print(tools::undoc("rfqontrol"))),
  capture.output(print(tools::codoc("rfqontrol"))),
  capture.output(print(tools::checkDocFiles("rfqontrol")))
)
if (length(problems) > 0) stop(paste(problems, collapse = "\\n"))
END
tar -xzf "$archive" -C "$work_dir"
Rscript -e 'for (page in commandArgs(TRUE)) print(tools::checkRd(page))' "$work_dir"/rfqontrol/man/*.Rd > rd.txt
if [ -s rd.txt ]; then
    cat rd.txt >&2
    exit 1
fi
echo "ok"

echo "The examples of the docs:"
for page in "$r_dir/README.md" "$r_dir/../../docs/src/reference/r.md"; do
    rm -f "$work_dir"/example*.R
    awk -v folder="$work_dir" '
        /^```r$/ { file = folder "/example" ++count ".R"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.R" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.R; do
        output=$(Rscript "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
