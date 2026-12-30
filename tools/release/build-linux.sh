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

# Runs build.sh on Linux in the image that Python's packages are built in, whose glibc is old: what it builds runs on
# that glibc and on every later one.
#
#   tools/release/build-linux.sh <folder>

set -eu

image=quay.io/pypa/manylinux_2_28_$(uname -m | sed 's/arm64/aarch64/'):2026.12.26-1
root_dir=$(cd "$(dirname "$0")/../.." && pwd)
rust_version=$(sed -n 's/^ARG RUST_VERSION=//p' "$root_dir/tools/toolchains/Dockerfile")
mkdir -p "$1/packages"
folder=$(cd "$1" && pwd)

docker run --rm \
    --volume "$root_dir:/work" --volume "$folder:/release" --volume qrace-release-cargo:/root/.cargo/registry \
    --workdir /work \
    --env RUST_VERSION="$rust_version" --env OWNER="$(id -u):$(id -g)" \
    --env CARGO_TARGET_DIR=/work/target/release-linux --env CARGO_BUILD_BUILD_DIR=/work/target/release-linux/build \
    --env MATURIN_PEP517_ARGS="--compatibility manylinux_2_28" \
    --env UV_PYTHON=/opt/python/cp312-cp312/bin/python --env UV_CONCURRENT_BUILDS=1 \
    "$image" sh -euc '
        trap "chown -R $OWNER /work /release" EXIT
        curl --proto "=https" --tlsv1.2 --silent --show-error --fail https://sh.rustup.rs |
            sh -s -- -y --quiet --profile minimal --default-toolchain "$RUST_VERSION"
        . "$HOME/.cargo/env"
        tools/release/build.sh /release
    '
