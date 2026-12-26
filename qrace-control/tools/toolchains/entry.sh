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

# What the image runs a command through. A command is run as the user of the host, whom the
# image has no name for, and .NET does not start for a user without a name: give them one.

set -eu

if ! id -un >/dev/null 2>&1; then
    echo "toolchains:x:$(id -u):$(id -g)::${HOME}:/bin/sh" >> /etc/passwd
fi
exec "$@"
