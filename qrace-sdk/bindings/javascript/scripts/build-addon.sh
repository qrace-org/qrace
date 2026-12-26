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

# Builds the addon for the system this runs on and puts it, with the generated layer that loads
# it, where the package looks: native/<system>.

set -eu

javascript_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$javascript_dir/../.." && pwd)
system=$(node --print '`${process.platform}-${process.arch}`')
native_dir="$javascript_dir/native/$system"
case "$system" in
darwin-*) library=libalqontrol_node.dylib ;;
*) library=libalqontrol_node.so ;;
esac

cargo build --release --locked --package alqontrol-node --manifest-path "$repository_dir/Cargo.toml"
mkdir -p "$native_dir"
cp "${CARGO_TARGET_DIR:-$repository_dir/target}/release/$library" "$native_dir/alqontrol.node"
cp "$javascript_dir/generated/alqontrol/index.js" "$native_dir/index.js"
