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

# Fetches the Go module of this version from GitHub, as a user does, and runs a program with all its parts.
#
#   tools/release/fetch-go.sh

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)
work_dir=$(mktemp -d)
# Go lets nobody write to the modules that it fetched.
trap 'chmod -R u+w "$work_dir" && rm -rf "$work_dir"' EXIT
export GOTOOLCHAIN=local GOFLAGS= GOWORK=off GOMODCACHE="$work_dir/modules"

mkdir "$work_dir/program"
cd "$work_dir/program"
# The commands are those the reference shows.
awk '/^```bash$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code && /^go (get|mod init) /' \
    "$root_dir/qrace-sdk/docs/src/reference/go.md" > "$work_dir/commands.sh"
sh -eux "$work_dir/commands.sh"
cp "$root_dir/tools/release/go/main.go" .
go run . "$root_dir/qrace-tuner/crates/tuner/tests/chips/two_transmons"
