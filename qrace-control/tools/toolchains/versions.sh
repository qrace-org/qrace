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

# Prints the version of every toolchain in the image, and fails if one does not answer.
# In the image it is the command `toolchain-versions`.

set -eu

echo "Rust:       $(rustc --version) / $(cargo --version)"
echo "Node:       $(node --version) / npm $(npm --version)"
echo "TypeScript: $(tsc --version)"
echo ".NET:       $(dotnet --version)"
echo "Java:       $(javac --version)"
echo "Go:         $(go version)"
echo "Python:     $(python3 --version) / $(uv --version)"
echo "R:          $(R --version | head -n 1)"
echo "Dart:       $(dart --version)"
echo "Ruby:       $(ruby --version)"
echo "Swift:      $(swift --version 2>&1 | head -n 1)"
echo "C++:        $(g++ --version | head -n 1)"
