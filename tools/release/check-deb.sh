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

# Installs the packages of the backend and of the cloud on the oldest Ubuntu that they are for, and starts both.
#
#   tools/release/check-deb.sh <package>...

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)
for package in "$@"; do
    # qrace-cloud of qrace-cloud_2027.1.0_amd64.deb
    name=$(basename "$package" | cut -d_ -f1)
    docker run --rm --volume "$root_dir:/work:ro" --volume "$(realpath "$package"):/tmp/$name.deb:ro" \
        --workdir "/work/$name" --env NAME="$name" --env DEBIAN_FRONTEND=noninteractive ubuntu:22.04 sh -euc '
            apt-get update -qq
            apt-get install -y -qq --no-install-recommends curl systemd "/tmp/$NAME.deb" > /dev/null
            systemd-analyze verify /lib/systemd/system/"$NAME"*.service
            pkg/smoke-test.sh > /dev/null
            # The image leaves out what a package has for share/doc.
            dpkg-deb --extract "/tmp/$NAME.deb" /tmp/package
            cmp "/tmp/package/usr/share/doc/$NAME/NOTICE" NOTICE
            cmp "/tmp/package/usr/share/doc/$NAME"/LICENSE* LICENSE*
        '
    echo "$name installs and starts."
done
