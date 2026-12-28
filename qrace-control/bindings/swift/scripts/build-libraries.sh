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
#
# Builds the library and its twin for the system this runs on, and puts them and their headers where the
# package looks.

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
case "$(uname -s) $(uname -m)" in
"Darwin arm64") system=macos-arm64 extension=dylib ;;
"Linux aarch64") system=linux-arm64 extension=so ;;
"Linux x86_64") system=linux-x86_64 extension=so ;;
*)
    echo "The package is not built for $(uname -s) on $(uname -m)" >&2
    exit 1
    ;;
esac

cp "$repository_dir/crates/interface/c/include/rfqontrol.h" "$swift_dir/Sources/CRfqontrol"
cp "$repository_dir/crates/twin/c/include/rfqontrol_twin.h" "$swift_dir/Sources/CRfqontrolTwin"
for library in rfqontrol rfqontrol_twin; do
    crate=$(printf '%s' "$library" | tr _ -)-ffi
    file="lib${library}_ffi.$extension"
    "$swift_dir/../scripts/build-library.sh" "$crate" "$swift_dir/lib/$system/$file"
done
