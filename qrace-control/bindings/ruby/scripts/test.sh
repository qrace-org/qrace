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

#
# Builds the libraries and the emulator, checks the code of the package for warnings and runs its tests.

set -eu

cd "$(dirname "$0")/.."
scripts/build-libraries.sh
# The tests of sequencers and SPI racks run it.
cargo build --release --locked --package qrace-twin --bin qrace-instruments-emulator --manifest-path ../../Cargo.toml
for file in lib/*/*.rb lib/*/*.rb generated/*/*.rb examples/*.rb test/*.rb test/*/*.rb; do
    warnings=$(ruby -wc "$file" 2>&1 | grep -v '^Syntax OK$' || true)
    [ -z "$warnings" ] || { echo "$warnings" >&2; exit 1; }
done
ruby -w -Ilib -Itest -e 'Dir["./test/*_test.rb"].each { |file| require file }' -- --verbose
