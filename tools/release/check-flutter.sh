#!/bin/sh
# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2027
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

# Builds a Flutter app with all Dart packages, for the system this runs on, and runs it. It takes their libraries from the
# app alone, where Flutter puts them: another place on each system.
#
#   tools/release/check-flutter.sh <folder of the packages>

set -eu

folder=$(cd "$1" && pwd)
root_dir=$(cd "$(dirname "$0")/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root_dir/qrace-sdk/Cargo.toml" | head -1)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
system=linux
[ "$(uname -s)" != Darwin ] || system=macos

for package in qrace qrace-control qrace-tuner; do
    tar -xzf "$folder/$package-dart-$version.tar.gz" -C "$work_dir"
done
cd "$work_dir"
flutter create --empty --platforms "$system" app > /dev/null
cd app
flutter pub add 'qrace:{"path":"../qrace"}' 'qrace_control:{"path":"../qrace_control"}' \
    'qrace_tuner:{"path":"../qrace_tuner"}' > /dev/null
cp "$root_dir/tools/release/dart/main.dart" lib
if [ "$system" = macos ]; then
    echo "EXCLUDED_ARCHS = x86_64" >> macos/Runner/Configs/Release.xcconfig
fi
flutter build "$system"
if [ "$system" = macos ]; then
    program=build/macos/Build/Products/Release/app.app/Contents/MacOS/app
else
    program=$(echo build/linux/*/release/bundle/app)
fi

rm -r "$work_dir"/qrace*
DEVICE=$(cat "$root_dir/qrace-control/crates/twin/twin/examples/data/device.json")
CHIP=$(cat "$root_dir/qrace-control/crates/twin/twin/examples/data/chip.toml")
NODES=$(cat "$root_dir/qrace-tuner/crates/tuner/tests/chips/two_transmons/node_config.toml")
export DEVICE CHIP NODES
"$program" | grep '^Counts: {1: 100}$'
