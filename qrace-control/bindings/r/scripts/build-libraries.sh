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
#
# Builds the library and its twin for the system this runs on, and puts them where the package is made from.

set -eu

r_dir=$(cd "$(dirname "$0")/.." && pwd)
case "$(uname -s) $(uname -m)" in
"Linux aarch64" | "Linux x86_64") system="linux-$(uname -m)" && extension=so ;;
"Darwin arm64") system=darwin-arm64 && extension=dylib ;;
*)
    echo "The package is not built for $(uname -s) on $(uname -m)" >&2
    exit 1
    ;;
esac

for library in qrace-control qrace-twin; do
    file="lib$(printf '%s' "$library" | tr - _)_ffi.$extension"
    "$r_dir/../scripts/build-library.sh" "$library-ffi" "$r_dir/native/$system/$file"
done
