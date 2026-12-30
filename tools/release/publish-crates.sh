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

# Publishes the Rust crates to crates.io, but for those that are there already.
#
#   tools/release/publish-crates.sh
#
# It needs a token in CARGO_REGISTRY_TOKEN. crates.io takes a few new crates at once and then one every ten minutes, so run
# this again if it stops there.

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)

# Prints the crates of a component that crates.io does not have in this version, each after a --package.
list_missing() {
    # Each step by itself, as a pipe would hide that one of them failed.
    metadata=$(cargo metadata --locked --no-deps --format-version 1 --manifest-path "$1") || return 1
    crates=$(printf '%s' "$metadata" | python3 -c '
import json, sys
for package in json.load(sys.stdin)["packages"]:
    if package["publish"] != []:
        print(package["name"], package["version"])') || return 1
    echo "$crates" | while read -r name version; do
        curl --fail --silent --location --output /dev/null "https://static.crates.io/crates/$name/$name-$version.crate" ||
            echo "--package $name"
    done
}

for folder in qrace-control qrace-tuner qrace-sdk qrace; do
    manifest="$root_dir/$folder/Cargo.toml"
    missing=$(list_missing "$manifest")
    # check-crates.sh has built them. Each is an option and its value.
    # shellcheck disable=SC2086
    [ -z "$missing" ] || cargo publish --locked --no-verify --manifest-path "$manifest" $missing
done
