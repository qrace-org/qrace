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

# Installs the backend's package on this Mac, starts instances with it and removes it again. It is for a computer of the
# CI: it adds a user to the system, and the instances stay.
#
#   tools/release/check-pkg.sh <package>

set -eu

sudo installer -pkg "$1" -target /
cd "$(dirname "$0")/../../qrace-backend"
sudo pkg/smoke-test.sh > /dev/null
cmp /usr/local/share/qrace-backend/NOTICE NOTICE
cmp /usr/local/share/qrace-backend/LICENSE.txt LICENSE.txt
sudo /usr/local/share/qrace-backend/uninstall.sh
echo "The package installs, and its instances start."
