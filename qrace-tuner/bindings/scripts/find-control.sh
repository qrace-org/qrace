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

# Says where the source of the qrace-control that Cargo.toml names is, for its packages to be built.

set -eu

cd "$(dirname "$0")/../.."
metadata=$(cargo metadata --locked --format-version 1 --filter-platform "$(rustc --print host-tuple)")
folder=$(printf '%s' "$metadata" |
    grep -o '"manifest_path":"[^"]*/crates/twin/twin/Cargo.toml"' |
    sed 's|^"manifest_path":"\(.*\)/crates/twin/twin/Cargo.toml"$|\1|')
[ -n "$folder" ] || { echo "Cargo.toml names no qrace-control" >&2; exit 1; }
echo "$folder"
