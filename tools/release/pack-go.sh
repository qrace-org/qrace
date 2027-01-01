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

# Puts together what the repository of the Go module holds, from the Go packages of all components and their libraries:
# the SDK's is the root, and the others are folders in it. Says where the archive is.
#
#   tools/release/pack-go.sh

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)
archive=$("$root_dir/qrace-sdk/bindings/go/scripts/build-package.sh")
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
export COPYFILE_DISABLE=1

tar -xzf "$archive" -C "$work_dir"
for component in control tuner; do
    # The tests and the examples need the repository, and stay in it. A go.mod would make another module of the folder.
    cd "$root_dir/qrace-$component/bindings/go"
    find . -type f \( -name '*.go' -o -name README.md -o -path './internal/native/*' \) ! -name '*_test.go' \
        ! -path './examples/*' ! -path './internal/testutils/*' ! -name .DS_Store > "$work_dir/files.txt"
    mkdir "$work_dir/qrace-go/$component"
    tar -cf - -T "$work_dir/files.txt" | tar -xf - -C "$work_dir/qrace-go/$component"
done
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root_dir/qrace-sdk/Cargo.toml" | head -1)
mkdir -p "$work_dir/qrace-go/.github/workflows"
sed "s/@version@/$version/" "$root_dir/tools/release/go/release.yml" > "$work_dir/qrace-go/.github/workflows/release.yml"
"$root_dir/qrace-sdk/bindings/scripts/pack-folder.sh" "$work_dir/qrace-go" "$archive"
echo "$archive"
