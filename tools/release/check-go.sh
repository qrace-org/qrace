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

# Fetches the Go module of a release with `go get` as a user does, but from a repository on this computer, and runs the
# examples with it.
#
#   tools/release/check-go.sh <archive>
#
# With QRACE_IS_PARTIAL=1, the archive may lack the libraries of other systems.

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)
archive=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
work_dir=$(mktemp -d)
# Go lets nobody write to the modules that it fetched.
trap 'chmod -R u+w "$work_dir" && rm -rf "$work_dir"' EXIT

export GIT_CONFIG_GLOBAL=/dev/null
export GIT_AUTHOR_NAME=qrace GIT_AUTHOR_EMAIL=qrace@example.com
export GIT_COMMITTER_NAME=qrace GIT_COMMITTER_EMAIL=qrace@example.com
git init --quiet --bare "$work_dir/qrace-go.git"
git clone --quiet "$work_dir/qrace-go.git" "$work_dir/clone" 2> "$work_dir/clone.txt"
uv run --quiet --no-project --python 3.12 "$root_dir/tools/release/publish_to_repository.py" "$archive" "$work_dir/clone" \
    ${QRACE_IS_PARTIAL:+--partial}
git -C "$work_dir/clone" push --quiet --follow-tags origin HEAD

export GIT_CONFIG_COUNT=1
export GIT_CONFIG_KEY_0="url.file://$work_dir/qrace-go.git.insteadOf"
export GIT_CONFIG_VALUE_0=https://github.com/qrace-org/qrace-go
export GOPROXY=direct GONOSUMDB=github.com/qrace-org GOTOOLCHAIN=local GOFLAGS= GOWORK=off
# Folders have spaces in their names too.
export GOMODCACHE="$work_dir/a user/modules"

echo "All components in one program:"
mkdir "$work_dir/program"
cd "$work_dir/program"
# The commands are those the reference shows.
awk '/^```bash$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code && /^go (get|mod init) /' \
    "$root_dir/qrace-sdk/docs/src/reference/go.md" > "$work_dir/commands.sh"
sh -eux "$work_dir/commands.sh"
cp "$root_dir/tools/release/go/main.go" .
go vet .
go build -o "$work_dir/together" .
"$work_dir/together" "$root_dir/qrace-tuner/crates/tuner/tests/chips/two_transmons"

echo "The examples of the components:"
"$root_dir/qrace-sdk/bindings/go/scripts/test-package.sh" "$archive"
cp "$root_dir/qrace-tuner/bindings/go/examples/tune_qubit/main.go" .
go run . "$root_dir/qrace-tuner/crates/tuner/tests/chips/two_transmons"
awk '/^```go$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code' \
    "$root_dir/qrace-cloud/bindings/go/README.md" > main.go
go run .
