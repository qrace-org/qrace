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

# Runs circuits on qrace-control's twin of a chip, with this gem and that of qrace-control. The gem is the one given,
# or else one made now.
#
#   scripts/test-on-twin.sh [gem]

set -eu

ruby_dir=$(cd "$(dirname "$0")/.." && pwd)
gem=$(realpath "${1:-$("$ruby_dir/scripts/build-package.sh")}")
control_dir=$("$ruby_dir/../scripts/find-control.sh")
control_gem=$("$control_dir/bindings/ruby/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
export GEM_HOME="$work_dir/gems"
gem install --local --no-document "$gem" "$control_gem"

ruby -w "$ruby_dir/test-on-twin/twin_test.rb" --verbose

echo "The example of the docs:"
awk '/^```ruby$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$ruby_dir/../../docs/src/running-on-hardware.md" > "$work_dir/example.rb"
cd "$ruby_dir/../../examples/twin"
ruby -w "$work_dir/example.rb" | grep '^11: '
