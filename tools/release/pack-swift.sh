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

# Puts together the package of all parts for Swift, from the libraries that build.sh built on each system:
#
# - qrace-swift-<version>.tar.gz: what the repository qrace-swift is to hold, which publish_to_repository.py puts there;
# - <library>-<version>.artifactbundle.zip: the C libraries, which that repository names by their addresses in the release.
#
#   tools/release/pack-swift.sh <folder>
#
# It fails if a library of a system is missing, unless QRACE_IS_PARTIAL is 1.

set -eu

folder=$(cd "$1" && pwd)
root_dir=$(cd "$(dirname "$0")/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root_dir/qrace-sdk/Cargo.toml" | head -1)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
package_dir="$work_dir/qrace-swift"
mkdir -p "$package_dir/Sources"

for component in sdk control tuner; do
    swift_dir="$root_dir/qrace-$component/bindings/swift"
    "$swift_dir"/scripts/build-librar*.sh
    # The generated layer is a link in the repository.
    cp -RL "$swift_dir"/Sources/* "$package_dir/Sources"
    for bundle in "$swift_dir"/lib/*.artifactbundle; do
        name=$(basename "$bundle" .artifactbundle)
        file="$folder/$name-$version.artifactbundle.zip"
        uv run --quiet --no-project --python 3.12 "$root_dir/tools/release/pack_bundle.py" "$bundle" "$file"
        # Swift leaves a folder where it is run.
        checksum=$(cd "$work_dir" && swift package compute-checksum "$file")
        echo "s/@$name@/$checksum/" >> "$work_dir/checksums.sed"
    done
done

mv "$package_dir/Sources/Qrace" "$package_dir/Sources/QraceSDK"
uv run --quiet --no-project --python 3.12 "$root_dir/tools/release/write_repository.py" swift "$package_dir"
sed -f "$work_dir/checksums.sed" "$package_dir/Package.swift" > "$work_dir/Package.swift"
mv "$work_dir/Package.swift" "$package_dir"
cp "$root_dir/LICENSE" "$root_dir/NOTICE" "$package_dir"
"$root_dir/qrace-sdk/bindings/scripts/pack-folder.sh" "$package_dir" "$folder/qrace-swift-$version.tar.gz"
