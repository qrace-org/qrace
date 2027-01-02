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

# Runs the tests of the package, then its example from the package installed as a user does, and circuits on the twin.

set -eu

cd "$(dirname "$0")/.."
npm ci
npm run build
npm test
npm run test:package
npm run test:twin

cd language-server
npm run build
npm test
