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
# The command runs at the root of the repository, as the user of the host. Cargo builds into
# target/toolchains, apart from what the host built, and the libraries of a release build are
# found by the languages that load one.

set -eu

toolchains_dir=$(cd "$(dirname "$0")" && pwd)
repository_dir=$(cd "$toolchains_dir/../.." && pwd)
# The image is named for its Dockerfile, so that a changed Dockerfile is never run as the old one.
image_files="$toolchains_dir/Dockerfile $toolchains_dir/versions.sh $toolchains_dir/entry.sh"
# shellcheck disable=SC2086
dockerfile_hash=$(cat $image_files | cksum | cut -d ' ' -f 1)
image="rfqontrol-toolchains:$dockerfile_hash"
target_dir=/work/target/toolchains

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
    docker run --rm \
        --user "$(id -u):$(id -g)" \
        --volume "$repository_dir:/work" \
        --volume rfqontrol-toolchains-cargo:/usr/local/cargo/registry \
        --workdir /work \
        --env CARGO_TARGET_DIR="$target_dir" \
        --env LD_LIBRARY_PATH="$target_dir/release" \
        "$image" "$@"
    ;;
*)
    echo "usage: $0 build | $0 run <command> [argument...]" >&2
    exit 2
    ;;
esac
