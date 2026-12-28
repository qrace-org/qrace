#!/bin/sh
# This code is part of rfqontrol.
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

# Builds the toolchain image, or runs a command in it with the repository mounted.
#
#   tools/toolchains/image.sh build
#   tools/toolchains/image.sh run <command> [argument...]
#
# The command runs in the folder of the repository that this is called from, as the user of the host.
# Cargo builds into target/toolchains, apart from what the host built, and the libraries of a release
# build are found by the languages that load one.

set -eu

toolchains_dir=$(cd "$(dirname "$0")" && pwd)
repository_dir=$(cd "$toolchains_dir/../.." && pwd -P)
# The image is named for its files, so that a changed Dockerfile is never run as the old one.
# They are read apart from the sum: a file that cannot be read then stops the script.
image_text=$(cat "$toolchains_dir/Dockerfile" "$toolchains_dir/versions.sh")
image_hash=$(printf '%s' "$image_text" | cksum | cut -d ' ' -f 1)
image="rfqontrol-toolchains:$image_hash"
target_dir=/work/target/toolchains
# The image's list of users with the user of the host added: see `run`.
passwd_file="$repository_dir/target/toolchains/passwd-$image_hash-$(id -u)"

case "${1:-}" in
build)
    docker build --tag "$image" "$toolchains_dir"
    ;;
run)
    shift
    if ! docker image inspect "$image" >/dev/null 2>&1; then
        echo "The toolchain image is not built: run '$0 build' first." >&2
        exit 1
    fi
    case "$(pwd -P)/" in
    "$repository_dir"/*) folder=$(pwd -P) && folder=${folder#"$repository_dir"} ;;
    *) folder="" ;;
    esac
    # The command runs as the user of the host, whom the image has no name for, and .NET does
    # not start for a user without one. The image's list of users is mounted, not to be
    # written to, with that user in it.
    if [ ! -f "$passwd_file" ]; then
        mkdir -p "$(dirname "$passwd_file")"
        docker run --rm "$image" cat /etc/passwd > "$passwd_file.$$"
        if ! grep -q "^[^:]*:[^:]*:$(id -u):" "$passwd_file.$$"; then
            echo "toolchains:x:$(id -u):$(id -g)::/home/toolchains:/bin/sh" >> "$passwd_file.$$"
        fi
        mv "$passwd_file.$$" "$passwd_file"
    fi
    docker run --rm \
        --user "$(id -u):$(id -g)" \
        --volume "$repository_dir:/work" \
        --volume "$passwd_file:/etc/passwd:ro" \
        --volume rfqontrol-toolchains-cargo:/usr/local/cargo/registry \
        --workdir "/work$folder" \
        --env CARGO_TARGET_DIR="$target_dir" \
        --env CARGO_BUILD_BUILD_DIR="$target_dir/build" \
        --env LD_LIBRARY_PATH="$target_dir/release" \
        "$image" "$@"
    ;;
*)
    echo "usage: $0 build | $0 run <command> [argument...]" >&2
    exit 2
    ;;
esac
