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

# Tries a language's finished packages on the system this runs on, which may be another than they were packed on.
#
#   tools/release/try.sh <language> <folder>
#
# The folder has the packages in packages/, and the libraries-*.tar.gz of this system: the trials of the control library and
# of the tuner take its twin from there.

set -eu

# Prints where the package of a component is: a file, or a folder of packages for Java and C#.
find_package() {
    case "$language $1" in
    csharp*) echo "$folder" ;;
    dart*) echo "$folder/$2-dart-$version.tar.gz" ;;
    java\ *) echo "$work_dir/qrace-java-$version" ;;
    javascript*) echo "$folder/$2-$version.tgz" ;;
    # R takes numbers only: a candidate has the version it is a candidate for.
    r\ *) echo "$folder/$(echo "$2" | tr - .)_${version%-rc.*}.tar.gz" ;;
    esac
}

language=$1
folder=$(cd "$2/packages" && pwd)
root_dir=$(cd "$(dirname "$0")/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root_dir/qrace-sdk/Cargo.toml" | head -1)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

for archive in "$folder"/../libraries-*.tar.gz; do
    tar -xzf "$archive" -C "$root_dir"
done
export QRACE_KEEPS_LIBRARIES=1 QRACE_SKIPS_TESTS=1
if [ "$language" = go ]; then
    "$root_dir/tools/release/check-go.sh" "$folder/qrace-go-$version.tar.gz"
    exit
fi
if [ "$language" = swift ]; then
    "$root_dir/tools/release/check-swift.sh" "$folder"
    exit
fi
if [ "$language" = java ]; then
    tar -xzf "$folder/qrace-java-$version.tar.gz" -C "$work_dir"
fi
for component in sdk control tuner; do
    bindings_dir="$root_dir/qrace-$component/bindings/$language"
    name=qrace-$component && name=${name%-sdk}
    if [ "$language" = javascript ]; then
        # The compiler of TypeScript, which reads the example.
        npm ci --prefix "$bindings_dir" --silent --no-audit --no-fund
    fi
    script="$bindings_dir/scripts/test-package.sh"
    [ -e "$script" ] || script="$bindings_dir/scripts/test.sh"
    "$script" "$(find_package "$component" "$name")"
done
