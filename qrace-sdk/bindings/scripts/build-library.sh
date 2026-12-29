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

# Builds the shared library of a crate for the system this runs on, as a package has it, and copies
# it to a file.
#
#   build-library.sh <crate> <file>

set -eu

# The oldest glibc that the packages say they work with.
GLIBC_VERSION=2.34

crate=$1
library_file=$2
repository_dir=$(cd "$(dirname "$0")/../.." && pwd)
built_name="lib$(printf '%s' "$crate" | tr - _)"

# The arguments of the linker, if the system needs any.
set --

case "$(uname -s)" in
Darwin)
    built_name="$built_name.dylib"
    # macOS writes into a library the path it was built at, unless it is given a name.
    set -- -C "link-arg=-Wl,-install_name,@rpath/$(basename "$library_file")"
    ;;
*)
    built_name="$built_name.so"
    # Some calls to glibc go to old_glibc.c, which asks for functions that 2.34 has too.
    glibc_dir=$(mktemp -d)
    trap 'rm -rf "$glibc_dir"' EXIT
    cc -O2 -fPIC -c "$repository_dir/bindings/scripts/old_glibc.c" -o "$glibc_dir/old_glibc.o"
    set -- -C "link-arg=$glibc_dir/old_glibc.o" -C link-arg=-Wl,--wrap=hypot \
        -C link-arg=-Wl,--wrap=__isoc23_strtol -C link-arg=-Wl,--wrap=__isoc23_sscanf
    ;;
esac

# A panic names the source it is in, by the path it had where it was built: the paths are written
# without the folders of whoever builds the package.
cargo_dir=${CARGO_HOME:-$HOME/.cargo}
rust_dir=$(rustc --print sysroot)
# Cargo takes its flags with this between them, so that a path may have a space in it.
separator=$(printf '\037')
given_flags=$(printf '%s' "${RUSTFLAGS:-}" | tr -s ' ' "$separator")
export CARGO_ENCODED_RUSTFLAGS="${given_flags:+$given_flags$separator}\
--remap-path-prefix=$(dirname "$repository_dir")=qrace$separator\
--remap-path-prefix=$repository_dir=alqontrol$separator\
--remap-path-prefix=$cargo_dir=cargo$separator\
--remap-path-prefix=$rust_dir=rust"

cargo rustc --release --locked --package "$crate" --lib --crate-type cdylib \
    --manifest-path "$repository_dir/Cargo.toml" -- "$@"
mkdir -p "$(dirname "$library_file")"
built_file="${CARGO_TARGET_DIR:-$repository_dir/target}/release/$built_name"

# A library built on a later Linux may need a later glibc than the packages say they do.
if [ "$(uname -s)" = Linux ]; then
    glibc_version=$(objdump -T "$built_file" | grep -o 'GLIBC_[0-9.]*' | cut -d_ -f2 | sort -V | tail -1)
    if [ -z "$glibc_version" ]; then
        echo "objdump does not say which glibc $built_name needs" >&2
        exit 1
    fi
    newest_version=$(printf '%s\n' "$glibc_version" "$GLIBC_VERSION" | sort -V | tail -1)
    if [ "$newest_version" != "$GLIBC_VERSION" ]; then
        echo "$built_name needs glibc $glibc_version, and the packages are for $GLIBC_VERSION" >&2
        exit 1
    fi
fi

# macOS kills a program that loads a library written over one it knew: it is a new file each time.
rm -f "$library_file"
cp "$built_file" "$library_file"
