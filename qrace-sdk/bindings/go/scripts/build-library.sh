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

# Builds the library for the system this runs on, and puts it and its header where the package looks.

set -eu

go_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$go_dir/../.." && pwd)
system="$(go env GOOS)_$(go env GOARCH)"
case "$system" in
darwin_arm64) extension=dylib ;;
linux_amd64 | linux_arm64) extension=so ;;
*)
    echo "The package is not built for $system" >&2
    exit 1
    ;;
esac

native_dir="$go_dir/internal/native"
cp "$repository_dir/crates/interface/c/include/alqontrol.h" "$native_dir"
"$go_dir/../scripts/build-library.sh" alqontrol-ffi "$native_dir/libalqontrol_ffi_$system.$extension"
