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

# Compiles the generated layer with its test for Java 22, and runs the test against the
# built libraries, which the system must find: the toolchain image sets LD_LIBRARY_PATH.

set -eu

java_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$java_dir/../.." && pwd)
classes_dir="${CARGO_TARGET_DIR:-$repository_dir/target}/java"

cd "$repository_dir"
rm -rf "$classes_dir"
find "$java_dir" -name '*.java' > "${classes_dir}.sources"
javac --release 22 -Xlint:all -Werror -encoding UTF-8 -d "$classes_dir" "@${classes_dir}.sources"
java --enable-native-access=ALL-UNNAMED -Dfile.encoding=UTF-8 -cp "$classes_dir" Tests
