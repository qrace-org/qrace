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
# each has a folder in it. Says where the archive is.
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
    # The tests need the repository, and stay in it. write_repository.py takes the examples. A go.mod would make another
    # module of the folder.
    cd "$root_dir/qrace-$component/bindings/go"
    find . -type f \( -name '*.go' -o -name README.md -o -path './internal/native/*' \) ! -name '*_test.go' \
        ! -path './examples/*' ! -path './internal/testutils/*' ! -name .DS_Store > "$work_dir/files.txt"
    mkdir "$work_dir/qrace-go/$component"
    tar -cf - -T "$work_dir/files.txt" | tar -xf - -C "$work_dir/qrace-go/$component"
done
mv "$work_dir/qrace-go/README.md" "$work_dir/qrace-go/sdk"
uv run --quiet --no-project --python 3.12 "$root_dir/tools/release/write_repository.py" go "$work_dir/qrace-go"
"$root_dir/qrace-sdk/bindings/scripts/pack-folder.sh" "$work_dir/qrace-go" "$archive"
echo "$archive"
