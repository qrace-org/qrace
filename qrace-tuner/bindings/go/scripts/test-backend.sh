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

# Builds the minimal backend in Go, with rfqontrol's own module, and checks it.
#
#   scripts/test-backend.sh
#
# RFQONTROL_SOURCE is where rfqontrol's source is, if not the one that Cargo.toml names.

set -eu

go_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$go_dir/../.." && pwd)
rfqontrol_dir=${RFQONTROL_SOURCE:-$("$go_dir/../scripts/copy-rfqontrol.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

# The modules look for the libraries here.
(cd "$repository_dir" && cargo build --release -p rfqontrol-tuner-ffi --features twin --target-dir target)
(cd "$rfqontrol_dir" && cargo build --release -p rfqontrol-ffi --target-dir target)

cp "$repository_dir"/examples/minimal-backend/go/* "$work_dir"
cd "$work_dir"
go mod edit \
    -replace "github.com/chalmersnextlabs/rfqontrol-tuner/bindings/go=$go_dir" \
    -replace "github.com/chalmersnextlabs/rfqontrol/bindings/go=$rfqontrol_dir/bindings/go"
go mod tidy
go vet .
go build -o backend .
python3 "$repository_dir/examples/minimal-backend/check.py" "$work_dir/backend"
