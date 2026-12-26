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

# Copies the rfqontrol that Cargo.toml names, which cargo fetched, to where its packages can be built, and
# says where that is.

set -eu

repository_dir=$(cd "$(dirname "$0")/../.." && pwd)
cd "$repository_dir"
metadata=$(cargo metadata --locked --format-version 1 --filter-platform "$(rustc --print host-tuple)")
source_dir=$(echo "$metadata" | grep -o '"manifest_path":"[^"]*/crates/twin/twin/Cargo.toml"' |
    sed 's|^"manifest_path":"\(.*\)/crates/twin/twin/Cargo.toml"$|\1|')
copy_dir="$repository_dir/target/rfqontrol/$(basename "$source_dir")"
mkdir -p "$copy_dir"
git -C "$source_dir" archive HEAD | tar -x -C "$copy_dir"
echo "$copy_dir"
