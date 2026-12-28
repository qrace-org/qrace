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
# Cargo.toml, or the checkout that RFQONTROL_SOURCE names. This package is the archive given, or else one made now
# of the library that scripts/build-library.sh built.
#
#   scripts/test-on-twin.sh [archive]

set -eu

go_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$go_dir/../.." && pwd)
archive=${1:-$("$go_dir/scripts/build-package.sh")}
rfqontrol_dir=${RFQONTROL_SOURCE:-$("$go_dir/../scripts/copy-rfqontrol.sh")}
# rfqontrol's package for Go finds its libraries where its own checkout builds them.
(
    unset CARGO_TARGET_DIR
    cargo build --release --locked --manifest-path "$rfqontrol_dir/Cargo.toml" -p rfqontrol-ffi -p rfqontrol-twin-ffi
)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
tar -xzf "$archive" -C "$work_dir"

mkdir -p "$work_dir/program/example"
cp "$go_dir"/test-on-twin/* "$work_dir/program"
awk '/^```go$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$repository_dir/docs/src/running-on-hardware.md" > "$work_dir/program/example/main.go"
cd "$work_dir/program"
export GOPROXY=off
go mod edit -replace "github.com/chalmersnextlabs/alqontrol/bindings/go=$work_dir/alqontrol"
go mod edit -replace "github.com/chalmersnextlabs/rfqontrol/bindings/go=$rfqontrol_dir/bindings/go"
go mod tidy
go vet ./...
go build -o "$work_dir/example" ./example
go test -c -race -o "$work_dir/tests" .

# Both read the chip from the folder they run in.
cd "$repository_dir/examples/twin"
"$work_dir/tests" -test.v
echo "The example of the docs:"
"$work_dir/example" > "$work_dir/example.txt"
cat "$work_dir/example.txt"
grep -q '^11: ' "$work_dir/example.txt"
