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

# Tries the package for Swift as a user takes it, by its address and version: runs an example of each part and those of its
# pages, and a program with all parts. A repository made here stands for the one on GitHub, and SwiftPM finds the libraries
# in its cache, where it would have put them after a download. It checks their checksums all the same.
#
#   tools/release/check-swift.sh <folder of the packages>

set -eu

folder=$(cd "$1" && pwd)
root_dir=$(cd "$(dirname "$0")/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root_dir/qrace-sdk/Cargo.toml" | head -1)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
program_dir="$work_dir/program"
configuration=debug
mkdir -p "$program_dir/Sources/program" "$work_dir/cache/artifacts"

# Runs a Swift file as the program, with its arguments.
run_program() {
    cp "$1" "$program_dir/Sources/program/main.swift"
    shift
    # In the user's own folder, Swift would remember the commit made here as this version's, and refuse the real one.
    swift run --quiet --configuration "$configuration" --package-path "$program_dir" --cache-path "$work_dir/cache" \
        --security-path "$work_dir/security" program "$@"
}

# Runs the examples of a page, each of which has to print something.
run_examples() {
    awk -v folder="$work_dir" '
        /^```swift$/ { file = folder "/example" ++count ".swift"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$root_dir/$1"
    for example in "$work_dir"/example*.swift; do
        output=$(run_program "$example")
        [ -n "$output" ] || { echo "an example of $1 prints nothing" >&2; exit 1; }
        rm "$example"
        echo "ok      $1"
    done
}

export GIT_CONFIG_GLOBAL="$work_dir/gitconfig"
cat > "$GIT_CONFIG_GLOBAL" <<END
[user]
    name = qrace
    email = qrace@example.org
[url "file://$work_dir/qrace-swift.git"]
    insteadOf = https://github.com/qrace-org/qrace-swift
END
git init --quiet --bare "$work_dir/qrace-swift.git"
git clone --quiet "$work_dir/qrace-swift.git" "$work_dir/clone" 2> /dev/null
uv run --quiet --no-project --python 3.12 "$root_dir/tools/release/publish_to_repository.py" \
    "$folder/qrace-swift-$version.tar.gz" "$work_dir/clone"
git -C "$work_dir/clone" push --quiet --atomic origin HEAD "v$version"

for bundle in "$folder"/*-"$version".artifactbundle.zip; do
    address="https://github.com/qrace-org/qrace/releases/download/v$version/$(basename "$bundle")"
    cp "$bundle" "$work_dir/cache/artifacts/$(printf '%s' "$address" | tr -c 'A-Za-z0-9' _)"
done

echo "The repository's own tests:"
for command in "test" "build --package-path Examples"; do
    # shellcheck disable=SC2086
    (cd "$work_dir/clone" && swift $command --quiet --cache-path "$work_dir/cache" --security-path "$work_dir/security")
done

# The manifest is the one that the documentation shows.
awk '/^\/\/ swift-tools-version/ { is_code = 1 } /^```$/ { is_code = 0 } is_code' "$root_dir/docs/src/installing.md" \
    > "$program_dir/Package.swift"

echo "Qrace:"
run_program "$root_dir/qrace-sdk/bindings/swift/examples/bell.swift" |
    diff "$root_dir/qrace-sdk/bindings/swift/examples/bell.txt" -
for page in bindings/swift/README.md docs/src/getting-started.md docs/src/tutorial.md docs/src/reference/swift.md; do
    run_examples "qrace-sdk/$page"
done
echo "QraceControl:"
cd "$root_dir/qrace-control/crates/twin/twin/examples/data"
run_program "$root_dir/qrace-control/bindings/swift/examples/bell.swift" |
    diff "$root_dir/qrace-control/bindings/swift/examples/bell.txt" -
run_examples qrace-control/bindings/swift/README.md
run_examples qrace-control/docs/src/reference/swift.md
echo "QraceTuner:"
mkdir "$work_dir/chips" "$work_dir/data"
cp -R "$root_dir/qrace-tuner/crates/tuner/tests/chips/two_transmons" "$work_dir/chips"
cp -R "$root_dir/qrace-tuner/crates/tuner/tests/data/resonator_spectroscopy" "$work_dir/data"
cd "$work_dir/chips/two_transmons"
run_program "$root_dir/qrace-tuner/bindings/swift/examples/tune_qubit.swift" > "$work_dir/tuned.txt"
grep '^rabi_oscillations: amp180 = ' "$work_dir/tuned.txt"
run_examples qrace-tuner/bindings/swift/README.md
run_examples qrace-tuner/docs/src/reference/swift.md
for configuration in debug release; do
    echo "All parts in one program, built for $configuration:"
    run_program "$root_dir/tools/release/swift/main.swift"
done
