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

# Runs circuits on qrace-control's twin of a chip, with this package and that of qrace-control.

set -eu

java_dir=$(cd "$(dirname "$0")/.." && pwd)

control_dir=$("$java_dir/../scripts/find-control.sh")
control_dir=$(cd "$control_dir" && pwd)
"$control_dir/bindings/java/scripts/build-libraries.sh"
"$java_dir/gradlew" --project-dir "$control_dir/bindings/java" publish

"$java_dir/gradlew" --project-dir "$java_dir/tests-on-twin" test \
    -PcontrolPackages="$control_dir/bindings/java/packages"
