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

# Builds the backend's Python wheel, which holds the program: from `qrace-backend`, `pkg/wheel.sh [folder]`,
# the folder being dist if none is given, with uv and what `pkg/build.sh` needs.

set -e

# the oldest macOS that the wheel says it is for, as pkg/build.sh has it
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-13.0}"

pkg/build.sh >&2
data=pkg/python/data
rm -rf "$data"
mkdir -p "$data/data/share/man/man1"
cp -R build/share "$data/data/share/qrace-backend"
cp build/manual/*.1 "$data/data/share/man/man1/"
cp LICENSE.txt pkg/python/LICENSE
cp NOTICE pkg/python/NOTICE
uv build --wheel --out-dir "${1:-dist}" pkg/python
