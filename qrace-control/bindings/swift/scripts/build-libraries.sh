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

# Builds the library and its twin for the system this runs on, and puts them where the package looks: each in an
# artifact bundle with its header.

set -eu

swift_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$swift_dir/../.." && pwd)
"$swift_dir/../scripts/build-bundle.sh" qrace-control-ffi "$repository_dir/crates/interface/c/include/qrace_control.h" \
    "$swift_dir/lib/CQraceControl.artifactbundle"
"$swift_dir/../scripts/build-bundle.sh" qrace-twin-ffi "$repository_dir/crates/twin/c/include/qrace_twin.h" \
    "$swift_dir/lib/CQraceTwin.artifactbundle"
