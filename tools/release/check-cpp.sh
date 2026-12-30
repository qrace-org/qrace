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

# Runs the examples with the C++ packages of this system, as programs have them.
#
#   tools/release/check-cpp.sh <folder of the packages>

set -eu

# A release runs all tests in a job of their own.
export QRACE_SKIPS_TESTS=1

folder=$(cd "$1" && pwd)
cd "$(dirname "$0")/../.."
case "$(uname -s) $(uname -m)" in
"Darwin arm64") system=macos-arm64 ;;
"Linux aarch64") system=linux-arm64 ;;
*) system=linux-x86_64 ;;
esac
qrace-sdk/bindings/cpp/scripts/test.sh "$folder"/qrace-[0-9]*-"$system.tar.gz"
qrace-control/bindings/cpp/scripts/test.sh "$folder"/qrace-control-[0-9]*-"$system.tar.gz"
qrace-tuner/bindings/cpp/scripts/test.sh "$folder"/qrace-tuner-[0-9]*-"$system.tar.gz"
qrace-cloud/bindings/cpp/scripts/test.sh "$folder"/qrace-cloud-[0-9]*-"$system.tar.gz"
