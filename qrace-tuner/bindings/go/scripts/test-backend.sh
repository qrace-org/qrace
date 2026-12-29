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

# Builds the minimal backend in Go, with qrace-control's own module, and checks it.
#
#   scripts/test-backend.sh

set -eu

go_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$go_dir/../.." && pwd)
control_dir=$("$go_dir/../scripts/find-control.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

# The modules look for the libraries here.
(cd "$repository_dir" && cargo build --release -p qrace-tuner-ffi --features twin --target-dir target)
(cd "$control_dir" && cargo build --release -p qrace-control-ffi --target-dir target)

cp "$repository_dir"/examples/minimal-backend/go/* "$work_dir"
cd "$work_dir"
go mod edit \
    -replace "github.com/qrace-org/qrace/qrace-tuner/bindings/go=$go_dir" \
    -replace "github.com/qrace-org/qrace/qrace-control/bindings/go=$control_dir/bindings/go"
go mod tidy
go vet .
go build -o backend .
python3 "$repository_dir/examples/minimal-backend/check.py" "$work_dir/backend"
