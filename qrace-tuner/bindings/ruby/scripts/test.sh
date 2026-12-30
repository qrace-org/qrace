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
#
# Checks the code of the gem for warnings, installs it as a user does, and runs its tests, its example and those of the
# docs on the twin of qrace-control's own gem. The gem is the one given, or else one built now.
#
#   scripts/test.sh [gem]

set -eu

ruby_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$ruby_dir/../.." && pwd)
cd "$ruby_dir"
for file in lib/*/*.rb lib/*/*.rb generated/*/*.rb examples/*.rb test/*.rb test/*/*.rb; do
    warnings=$(ruby -wc "$file" 2>&1 | grep -v '^Syntax OK$' || true)
    [ -z "$warnings" ] || { echo "$file: $warnings" >&2; exit 1; }
done

gem=$(realpath "${1:-$(scripts/build-package.sh)}")
control_dir=$(../scripts/find-control.sh)
control_gem=$("$control_dir/bindings/ruby/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
export GEM_HOME="$work_dir/gems"
gem install --local --no-document "$gem" "$control_gem"

# The files that the tests and the examples read.
cd "$repository_dir/crates/tuner/tests/chips/two_transmons"

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The tests:"
    ruby -w -I"$ruby_dir/test" -e 'Dir["#{ARGV.shift}/*_test.rb"].each { |file| require file }' "$ruby_dir/test" --verbose
fi

echo "The example:"
ruby -w "$ruby_dir/examples/tune_qubit.rb" > "$work_dir/output.txt"
grep -q '^rabi_oscillations: amp180 = ' "$work_dir/output.txt"
echo "ok"

if [ -z "${QRACE_SKIPS_TESTS:-}" ]; then
    echo "The minimal backend:"
    python3 "$repository_dir/examples/minimal-backend/check.py" ruby -w "$repository_dir/examples/minimal-backend/ruby/backend.rb"
fi

echo "The examples of the docs:"
for page in "$ruby_dir/README.md" "$repository_dir/docs/src/reference/ruby.md"; do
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
