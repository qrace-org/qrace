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

# Builds the library and its twin for the system this runs on and puts them where the package looks:
# runtimes/<system>/native, by .NET's names of the systems. It builds the emulator that the tests run too.

set -eu

csharp_dir=$(cd "$(dirname "$0")/.." && pwd)
case "$(uname -s) $(uname -m)" in
"Darwin arm64") system=osx-arm64 extension=dylib ;;
"Linux aarch64") system=linux-arm64 extension=so ;;
"Linux x86_64") system=linux-x64 extension=so ;;
*)
    echo "The package is not built for $(uname -s) on $(uname -m)" >&2
    exit 1
    ;;
esac

for library in qrace_control qrace_twin; do
    crate=$(printf '%s' "$library" | tr _ -)-ffi
    file="lib${library}_ffi.$extension"
    "$csharp_dir/../scripts/build-library.sh" "$crate" "$csharp_dir/runtimes/$system/native/$file"
done

cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path "$csharp_dir/../../Cargo.toml"
