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

# Puts together and tries a language's packages for a release, from the libraries that build.sh built on each system.
#
#   tools/release/pack.sh <language> <folder>
#
# The folder is the one that build.sh wrote, with the libraries-*.tar.gz of every system in it. The packages go to
# packages/ in it. A gem holds the library of the system this runs on, and the other packages those of all.
# Go and Swift have one package for all components. It is refused if a system is missing, unless QRACE_IS_PARTIAL is 1.

set -eu

# Prints where the package of a component is: a file, or a folder of packages for Java and C#.
build_package() {
    bindings_dir="$root_dir/qrace-$1/bindings/$language"
    case "$language" in
    csharp)
        rm -rf "$bindings_dir/packages"
        dotnet pack "$bindings_dir/src" --output "$bindings_dir/packages" >&2
        echo "$bindings_dir/packages"
        ;;
    java)
        rm -rf "$bindings_dir/packages"
        "$bindings_dir/gradlew" --project-dir "$bindings_dir" publish >&2
        echo "$bindings_dir/packages"
        ;;
    javascript)
        cd "$bindings_dir"
        npm ci --silent --no-audit --no-fund >&2
        npm run --silent build >&2
        mkdir -p packages
        archive=$(npm pack --silent --pack-destination packages)
        echo "$bindings_dir/packages/$archive"
        ;;
    *) "$bindings_dir/scripts/build-package.sh" ;;
    esac
}

# Installs a component's package as a user does, and runs the examples with it.
try_package() {
    scripts_dir="$root_dir/qrace-$1/bindings/$language/scripts"
    if [ -e "$scripts_dir/test-package.sh" ]; then
        "$scripts_dir/test-package.sh" "$2"
    else
        "$scripts_dir/test.sh" "$2"
    fi
}

# Copies a package into the release. Those of Java are one Maven repository, packed at the end.
collect_package() {
    case "$language" in
    csharp) cp "$1"/*.nupkg "$folder/packages" ;;
    java) cp -R "$1/." "$maven_dir" ;;
    *) cp "$1" "$folder/packages" ;;
    esac
}

language=$1
folder=$(cd "$2" && pwd)
root_dir=$(cd "$(dirname "$0")/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root_dir/qrace-sdk/Cargo.toml" | head -1)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
maven_dir="$work_dir/qrace-java-$version"
mkdir -p "$folder/packages" "$maven_dir"

"$root_dir/tools/release/clear-libraries.sh" "$language"
for archive in "$folder"/libraries-*.tar.gz; do
    tar -xzf "$archive" -C "$root_dir"
done
export QRACE_KEEPS_LIBRARIES=1
# A release runs all tests in a job of their own.
export QRACE_SKIPS_TESTS=1

if [ "$language" = go ]; then
    package=$("$root_dir/tools/release/pack-go.sh")
    "$root_dir/tools/release/check-go.sh" "$package"
    collect_package "$package"
    exit
fi
if [ "$language" = swift ]; then
    # One package has all parts.
    "$root_dir/tools/release/pack-swift.sh" "$folder/packages"
    "$root_dir/tools/release/check-swift.sh" "$folder/packages"
    exit
fi
for component in sdk control tuner; do
    package=$(build_package "$component")
    try_package "$component" "$package"
    collect_package "$package"
done
if [ "$language" = javascript ]; then
    cd "$root_dir/qrace-sdk/bindings/javascript/language-server"
    npm run --silent build >&2
    npm test
    npm pack --silent --pack-destination "$folder/packages"
fi
if [ "$language" = java ]; then
    "$root_dir/qrace-sdk/bindings/scripts/pack-folder.sh" "$maven_dir" "$folder/packages/qrace-java-$version.tar.gz"
fi
