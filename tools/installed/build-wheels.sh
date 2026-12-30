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

# Builds the wheels of `qrace[all]` for the system this runs on.
#
#   tools/installed/build-wheels.sh <folder>

set -eu

mkdir -p "$1"
folder=$(cd "$1" && pwd)
cd "$(dirname "$0")/../.."
. tools/installed/build-settings.sh

cp "$(qrace-sdk/bindings/python/scripts/build-package.sh)" "$folder"
(cd qrace-backend && pkg/wheel.sh "$folder")
if [ "$(uname -s)" = Darwin ]; then
    # Maturin has flags of its own for the modules of Python on macOS, so what it builds for them is kept apart.
    export MATURIN_PEP517_ARGS="--config 'build.build-dir=\"$PWD/target/build/maturin\"'"
fi
for component in control tuner; do
    uv build --wheel --out-dir "$folder" "qrace-$component/bindings/python"
done
cp "$(qrace-cloud/bindings/python/scripts/build-package.sh)" "$folder"
