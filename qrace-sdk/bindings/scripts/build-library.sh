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

# Builds the shared library of a crate for the system this runs on, as a package has it, and copies
# it to a file.
#
#   build-library.sh <crate> <file>

set -eu

. "$(dirname "$0")/packaged-build.sh"

crate=$1
library_file=$2
# A release packs libraries that other computers built, some of them for this system.
if [ -n "${QRACE_KEEPS_LIBRARIES:-}" ]; then
    [ -e "$library_file" ] || { echo "$library_file is missing" >&2; exit 1; }
    exit 0
fi
built_file="$release_dir/lib$(printf '%s' "$crate" | tr - _)"

# The arguments of the linker, if the system needs any.
set --

case "$(uname -s)" in
Darwin)
    built_file="$built_file.dylib"
    # macOS writes into a library the path it was built at, unless it is given a name.
    set -- -C "link-arg=-Wl,-install_name,@rpath/$(basename "$library_file")"
    ;;
*) built_file="$built_file.so" ;;
esac

build_crate "$crate" "--lib --crate-type cdylib" "$@"
check_glibc "$built_file"
place "$built_file" "$library_file"
