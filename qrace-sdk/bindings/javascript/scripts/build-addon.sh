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

# The arguments of the linker, if the system needs any.
set --

javascript_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$javascript_dir/../.." && pwd)
system=$(node --print '`${process.platform}-${process.arch}`')
native_dir="$javascript_dir/native/$system"
case "$system" in
darwin-*)
    library=libalqontrol_node.dylib
    # macOS writes into a library the path it was built at, unless it is given a name.
    set -- -C link-arg=-Wl,-install_name,@rpath/alqontrol.node
    ;;
*) library=libalqontrol_node.so ;;
esac

# A panic names the source it is in, by the path it had where it was built: the paths are written
# without the folders of whoever builds the package.
cargo_dir=${CARGO_HOME:-$HOME/.cargo}
rust_dir=$(rustc --print sysroot)
# Cargo takes its flags with this between them, so that a path may have a space in it.
separator=$(printf '\037')
given_flags=$(printf '%s' "${RUSTFLAGS:-}" | tr -s ' ' "$separator")
export CARGO_ENCODED_RUSTFLAGS="${given_flags:+$given_flags$separator}\
--remap-path-prefix=$repository_dir=alqontrol$separator\
--remap-path-prefix=$cargo_dir=cargo$separator\
--remap-path-prefix=$rust_dir=rust"

cargo rustc --release --locked --package alqontrol-node \
    --manifest-path "$repository_dir/Cargo.toml" -- "$@"
mkdir -p "$native_dir"
cp "${CARGO_TARGET_DIR:-$repository_dir/target}/release/$library" "$native_dir/alqontrol.node"
cp "$javascript_dir/generated/alqontrol/index.js" "$native_dir/index.js"
