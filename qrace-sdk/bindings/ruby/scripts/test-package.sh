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

# Installs the gem as a user does, and runs the example and those of the docs. The gem is the one given, or else one
# made now.
#
#   scripts/test-package.sh [gem]

set -eu

ruby_dir=$(cd "$(dirname "$0")/.." && pwd)
docs_dir="$ruby_dir/../../docs/src"
gem=$(realpath "${1:-$("$ruby_dir/scripts/build-package.sh")}")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
export GEM_HOME="$work_dir/gems"
gem install --local --no-document "$gem"
cd "$work_dir"

echo "The example:"
ruby -w "$ruby_dir/examples/bell.rb" > output.txt
diff "$ruby_dir/examples/bell.txt" output.txt
echo "ok"

echo "The examples of the docs:"
for page in "$ruby_dir/README.md" "$docs_dir/getting-started.md" "$docs_dir/tutorial.md" "$docs_dir/reference/ruby.md"; do
    rm -f example*.rb
    awk '
        /^```ruby$/ { file = "example" ++count ".rb"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$page"
    [ -e example1.rb ] || { echo "$page has no example" >&2; exit 1; }
    for example in example*.rb; do
        output=$(ruby -w "$example")
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok"
    done
done
