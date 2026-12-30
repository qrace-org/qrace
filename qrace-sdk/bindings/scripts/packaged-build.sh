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

# How a package's library or program is built, for build-library.sh and build-command.sh to read in: `.` it, then call
# its functions.

# The oldest glibc that the packages say they work with.
GLIBC_VERSION=2.34

repository_dir=$(cd "$(dirname "$0")/../.." && pwd)
release_dir="${CARGO_TARGET_DIR:-$repository_dir/target}/release"

# The oldest macOS that what is built starts on. Rust takes this one for its own code, but C code is built for the newest
# unless it is told.
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"

# A panic names the source it is in, by the path it had where it was built: the paths are written
# without the folders of whoever builds the package, unless flags that do so are given, as in a release.
hide_paths() {
    [ -z "${CARGO_ENCODED_RUSTFLAGS:-}" ] || return 0
    cargo_dir=${CARGO_HOME:-$HOME/.cargo}
    rust_dir=$(rustc --print sysroot)
    # Cargo takes its flags with this between them, so that a path may have a space in it.
    separator=$(printf '\037')
    given_flags=$(printf '%s' "${RUSTFLAGS:-}" | tr -s ' ' "$separator")
    export CARGO_ENCODED_RUSTFLAGS="${given_flags:+$given_flags$separator}\
--remap-path-prefix=$(dirname "$repository_dir")=qrace$separator\
--remap-path-prefix=$repository_dir=qrace$separator\
--remap-path-prefix=$cargo_dir=cargo$separator\
--remap-path-prefix=$rust_dir=rust"
}

# Builds a crate as `build_crate <crate> <target> <arguments of the linker>…`, the target being cargo's, as `--lib`.
build_crate() {
    crate=$1
    target=$2
    shift 2
    if [ "$(uname -s)" = Linux ]; then
        # Some calls to glibc go to old_glibc.c, which asks for functions that 2.34 has too.
        glibc_dir=$(mktemp -d)
        trap 'rm -rf "$glibc_dir"' EXIT
        # A guard of its stack would be a symbol of the loader's on arm64, which the linker of a program is not given.
        cc -O2 -fPIC -fno-stack-protector -c "$repository_dir/bindings/scripts/old_glibc.c" \
            -o "$glibc_dir/old_glibc.o"
        set -- "$@" -C "link-arg=$glibc_dir/old_glibc.o" -C link-arg=-Wl,--wrap=hypot \
            -C link-arg=-Wl,--wrap=__isoc23_strtol -C link-arg=-Wl,--wrap=__isoc23_sscanf
    fi
    hide_paths
    # The target may be several words, as `--lib --crate-type cdylib` is.
    # shellcheck disable=SC2086
    cargo rustc --release --locked --package "$crate" $target \
        --manifest-path "$repository_dir/Cargo.toml" -- "$@"
}

# Fails if what was built on a later Linux needs a later glibc than the packages say they do.
check_glibc() {
    [ "$(uname -s)" = Linux ] || return 0
    glibc_version=$(objdump -T "$1" | grep -o 'GLIBC_[0-9.]*' | cut -d_ -f2 | sort -V | tail -1)
    if [ -z "$glibc_version" ]; then
        echo "objdump does not say which glibc $1 needs" >&2
        exit 1
    fi
    newest_version=$(printf '%s\n' "$glibc_version" "$GLIBC_VERSION" | sort -V | tail -1)
    if [ "$newest_version" != "$GLIBC_VERSION" ]; then
        echo "$1 needs glibc $glibc_version, and the packages are for $GLIBC_VERSION" >&2
        exit 1
    fi
}

# Puts a built file where a package wants it.
place() {
    mkdir -p "$(dirname "$2")"
    # macOS kills a program that loads a library written over one it knew: it is a new file each time.
    rm -f "$2"
    cp "$1" "$2"
}
