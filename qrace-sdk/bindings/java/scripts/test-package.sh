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

# Installs the package in a new project, as a user does, and runs the example there. The package is the
# one in the folder given, or else one built now.
#
#   scripts/test-package.sh [folder]

set -eu

java_dir=$(cd "$(dirname "$0")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

if [ $# -gt 0 ]; then
    package_dir=$(cd "$1" && pwd)
else
    package_dir="$java_dir/packages"
    "$java_dir/gradlew" --project-dir "$java_dir" publish
fi

version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$java_dir/build.gradle.kts")
mkdir -p "$work_dir/bell/src/main/java"
cd "$work_dir/bell"
cp "$java_dir/examples/Bell.java" src/main/java/
echo 'rootProject.name = "bell"' > settings.gradle.kts
cat > build.gradle.kts <<END
plugins {
    application
}

repositories {
    maven { url = uri("$package_dir") }
}

dependencies {
    implementation("io.github.qrace-org:qrace:$version")
}

application {
    mainClass = "Bell"
    // A drawing is of characters that the encoding of a build machine may lack.
    applicationDefaultJvmArgs = listOf("--enable-native-access=ALL-UNNAMED", "-Dstdout.encoding=UTF-8")
}
END
"$java_dir/gradlew" --project-dir . installDist
build/install/bell/bin/bell > output.txt
diff "$java_dir/examples/Bell.txt" output.txt
echo "The example runs from the installed package."
