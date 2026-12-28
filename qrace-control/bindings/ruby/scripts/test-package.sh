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
# Installs the gem as a user does, and runs the example and those of the docs. The gem is the one given, or else one
# made now.
#
#   scripts/test-package.sh [gem]

set -eu

ruby_dir=$(cd "$(dirname "$0")/.." && pwd)
gem=$(realpath "${1:-$("$ruby_dir/scripts/build-package.sh")}")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
export GEM_HOME="$work_dir/gems"
gem install --local --no-document "$gem"
mkdir "$work_dir/data"
cd "$work_dir/data"
cp "$ruby_dir"/../../crates/twin/twin/examples/data/* .

echo "The example:"
ruby -w "$ruby_dir/examples/bell.rb" > output.txt
diff "$ruby_dir/examples/bell.txt" output.txt
echo "ok"

echo "The examples of the docs:"
for page in "$ruby_dir/README.md" "$ruby_dir/../../docs/src/reference/ruby.md"; do
    rm -f "$work_dir"/example*.rb
    awk -v folder="$work_dir" '
        /^```ruby$/ { file = folder "/example" ++count ".rb"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e "$work_dir/example1.rb" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.rb; do
        output=$(ruby -w "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
