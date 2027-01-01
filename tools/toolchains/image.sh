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

# Builds the image of a language, publishes it, or runs a command in it with the repository mounted.
#
#   tools/toolchains/image.sh build [language...]
#   tools/toolchains/image.sh push [language...]
#   tools/toolchains/image.sh run <language> <command> [argument...]
#   tools/toolchains/image.sh name <language>
#
# Without a language, `build` and `push` take all. `base` is what the languages have in common, which Rust, Python,
# C++ and the documentation need nothing besides. `push` publishes for the computers of the CI: linux/amd64, and linux/arm64
# under a name that ends in -arm64.
#
# The command runs in the folder of the repository that this is called from, as the user of the host.
# Cargo builds into target/toolchains, apart from what the host built, and the libraries of a release
# build are found by the languages that load one.

set -eu

usage="usage: $0 build [language...] | push [language...] | run <language> <command> [argument...] | name <language>"
repository=tergite/qrace-toolchains
languages="base cpp csharp dart go java javascript python r ruby swift"
toolchains_dir=$(cd "$(dirname "$0")" && pwd)
repository_dir=$(cd "$toolchains_dir/../.." && pwd -P)
target_dir=/work/target/toolchains
# An image is named for its Dockerfile, so that a changed one is never run as the old one.
# It is read apart from the sum: a file that cannot be read then stops the script.
dockerfile=$(cat "$toolchains_dir/Dockerfile")
version=$(printf '%s' "$dockerfile" | cksum | cut -d ' ' -f 1)

# Prints the name of a language's image.
name_image() {
    case " $languages " in
    *" $1 "*) ;;
    *) echo "There is no image '$1', only: $languages" >&2 && return 1 ;;
    esac
    case "$1" in
    cpp | python) echo "$repository:base-$version" ;;
    *) echo "$repository:$1-$version" ;;
    esac
}

# Runs a command in a language's image, as the user of the host.
run_in_image() {
    language=$1
    image=$(name_image "$language")
    shift
    if ! docker image inspect "$image" >/dev/null 2>&1; then
        echo "The image $image is not here: run '$0 build $language' first." >&2
        exit 1
    fi
    case "$(pwd -P)/" in
    "$repository_dir"/*) folder=$(pwd -P) && folder=${folder#"$repository_dir"} ;;
    *) folder="" ;;
    esac
    # The image has no name for the user of the host, and .NET does not start for a user without one.
    # The image's list of users is mounted, not to be written to, with that user in it.
    passwd_file="$repository_dir/target/toolchains/passwd-${image#*:}-$(id -u)"
    if [ ! -f "$passwd_file" ]; then
        mkdir -p "$(dirname "$passwd_file")"
        docker run --rm "$image" cat /etc/passwd > "$passwd_file.$$"
        if ! grep -q "^[^:]*:[^:]*:$(id -u):" "$passwd_file.$$"; then
            echo "toolchains:x:$(id -u):$(id -g)::/home/toolchains:/bin/sh" >> "$passwd_file.$$"
        fi
        mv "$passwd_file.$$" "$passwd_file"
    fi
    # Docker on a Mac ignores locks on files of the host, and Cargo's builds then damage each other's files: uv is to
    # build one package after another.
    docker run --rm \
        --env UV_CONCURRENT_BUILDS=1 \
        --user "$(id -u):$(id -g)" \
        --volume "$repository_dir:/work" \
        --volume "$passwd_file:/etc/passwd:ro" \
        --volume qrace-toolchains-cargo:/usr/local/cargo/registry \
        --workdir "/work$folder" \
        --env CARGO_TARGET_DIR="$target_dir" \
        --env CARGO_BUILD_BUILD_DIR="$target_dir/build" \
        --env LD_LIBRARY_PATH="$target_dir/release" \
        "$image" "$@"
}

action=${1:-}
[ $# -eq 0 ] || shift
case "$action" in
build | push)
    [ $# -gt 0 ] || set -- $languages
    for language in "$@"; do
        image=$(name_image "$language")
        target=${image#*:} && target=${target%-*}
        if [ "$action" = push ]; then
            docker buildx build --platform linux/amd64 --target "$target" --tag "$image" --push "$toolchains_dir"
            docker buildx build --platform linux/arm64 --target "$target" --tag "$image-arm64" --push "$toolchains_dir"
        else
            docker build --target "$target" --tag "$image" "$toolchains_dir"
        fi
    done
    ;;
run)
    [ $# -ge 2 ] || { echo "$usage" >&2 && exit 2; }
    run_in_image "$@"
    ;;
name)
    [ $# -eq 1 ] || { echo "$usage" >&2 && exit 2; }
    name_image "$1"
    ;;
*)
    echo "$usage" >&2
    exit 2
    ;;
esac
