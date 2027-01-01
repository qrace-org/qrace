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
# it to a file: or the static one, if the name of the file ends in .a.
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

crate_type=cdylib
case "$(uname -s) $library_file" in
*.a)
    crate_type=staticlib
    built_file="$built_file.a"
    ;;
Darwin*)
    built_file="$built_file.dylib"
    # macOS writes into a library the path it was built at, unless it is given a name.
    # Dart gives it a longer name in the program it builds, which the library has to have room for.
    set -- -C "link-arg=-Wl,-install_name,@rpath/$(basename "$library_file")" \
        -C link-arg=-Wl,-headerpad_max_install_names
    ;;
*) built_file="$built_file.so" ;;
esac

build_crate "$crate" "--lib --crate-type $crate_type" "$@"
# A static library asks for no version of glibc.
[ "$crate_type" = staticlib ] || check_glibc "$built_file"
place "$built_file" "$library_file"
