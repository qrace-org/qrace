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

# Builds what a release has for the system this runs on, into a folder:
#
# - packages/: the Python wheels and the C++ packages;
# - libraries-<system>.tar.gz: the libraries that the packages of the other languages hold, one for each system, which
#   pack.sh puts together.
#
# The backend's program stays in qrace-backend/build, for its installer. On Linux this is run by build-linux.sh, so that
# older systems can load what it builds.
#
#   tools/release/build.sh <folder>

set -eu

# The folders of a component that its packages take libraries from.
library_folders="csharp/runtimes dart/lib/src/native go/internal/native java/native javascript/native r/native \
    ruby/native swift/lib"

build_wheels() {
    tools/installed/build-wheels.sh "$folder/packages"
    # uv writes it into the folder it builds to.
    rm -f "$folder/packages/.gitignore"
}

build_cpp_packages() {
    for component in sdk control tuner cloud; do
        archive=$("qrace-$component/bindings/cpp/scripts/build-package.sh")
        cp "$archive" "$folder/packages"
    done
}

build_libraries() {
    tools/release/clear-libraries.sh
    for script in qrace-*/bindings/*/scripts/build-*.sh; do
        case "$(uname -s) $script" in
        *build-package.sh | *build-emulator.sh | */python/*) ;;
        # The R packages are for Linux only.
        "Darwin "*/r/*) ;;
        *) "$script" ;;
        esac
    done
}

pack_libraries() {
    set --
    for library_folder in $library_folders; do
        for path in qrace-*/bindings/"$library_folder"; do
            [ ! -d "$path" ] || set -- "$@" "$path"
        done
    done
    COPYFILE_DISABLE=1 tar -czf "$folder/libraries-$(uname -s)-$(uname -m).tar.gz" "$@"
}

mkdir -p "$1/packages"
folder=$(cd "$1" && pwd)
cd "$(dirname "$0")/../.."
. tools/installed/build-settings.sh
build_wheels
build_cpp_packages
build_libraries
pack_libraries
