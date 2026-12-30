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

# Removes the built libraries that the packages of a language would hold, or those of all languages, whichever system they
# are for: an old one is not to end up in a release.
#
#   tools/release/clear-libraries.sh [language]

set -eu

cd "$(dirname "$0")/../.."
find qrace-*/bindings/${1:-*} -type f \( -name '*.so' -o -name '*.dylib' -o -name '*.node' -o -name '*.a' \) \
    \( -path '*/native/*' -o -path '*/runtimes/*' -o -path '*/swift/lib/*' \) \
    -not -path '*/node_modules/*' -not -path '*/.venv/*' -exec rm {} +
