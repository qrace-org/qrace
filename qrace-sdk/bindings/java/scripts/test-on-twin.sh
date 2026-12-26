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

# Runs circuits on rfqontrol's twin of a chip, with this package and that of rfqontrol, which is the commit
# in Cargo.toml, or the checkout that RFQONTROL_SOURCE names.

set -eu

java_dir=$(cd "$(dirname "$0")/.." && pwd)

rfqontrol_dir=${RFQONTROL_SOURCE:-$("$java_dir/../scripts/copy-rfqontrol.sh")}
rfqontrol_dir=$(cd "$rfqontrol_dir" && pwd)
"$rfqontrol_dir/bindings/java/scripts/build-libraries.sh"
"$java_dir/gradlew" --project-dir "$rfqontrol_dir/bindings/java" publish

"$java_dir/gradlew" --project-dir "$java_dir/tests-on-twin" test \
    -PrfqontrolPackages="$rfqontrol_dir/bindings/java/packages"
