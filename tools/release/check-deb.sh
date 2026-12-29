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

# Installs the backend's package on the oldest Ubuntu that it is for, and starts instances with it.
#
#   tools/release/check-deb.sh <package>

set -eu

package=$(realpath "$1")
backend_dir=$(cd "$(dirname "$0")/../../qrace-backend" && pwd)
docker run --rm --volume "$backend_dir:/work:ro" --volume "$package:/tmp/qrace-backend.deb:ro" \
    --volume "$backend_dir/../NOTICE:/tmp/NOTICE:ro" --workdir /work \
    --env DEBIAN_FRONTEND=noninteractive ubuntu:22.04 sh -euc '
        apt-get update -qq
        apt-get install -y -qq --no-install-recommends /tmp/qrace-backend.deb >/dev/null
        pkg/smoke-test.sh >/dev/null
        # The image leaves out what a package has for share/doc.
        dpkg-deb --extract /tmp/qrace-backend.deb /tmp/package
        cmp /tmp/package/usr/share/doc/qrace-backend/NOTICE /tmp/NOTICE
        cmp /tmp/package/usr/share/doc/qrace-backend/LICENSE.txt LICENSE.txt
    '
echo "The package installs, and its instances start."
