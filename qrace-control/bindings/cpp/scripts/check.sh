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

# Tests the package as a program has it, unpacked, with its examples on the twin and on the emulator.

set -eu

cd "$(dirname "$0")"
./test.sh
if command -v cmake > /dev/null; then
    ./test-cmake.sh
else
    echo "skipped the package's CMake files: there is no CMake here"
fi
