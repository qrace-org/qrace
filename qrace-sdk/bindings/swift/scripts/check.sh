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

# Runs the tests of the package, then its examples from the package installed as a user does, and circuits on the twin.

set -eu

cd "$(dirname "$0")/.."
scripts/test.sh
package=$(scripts/build-package.sh)
scripts/test-package.sh "$package"
scripts/test-on-twin.sh "$package"
