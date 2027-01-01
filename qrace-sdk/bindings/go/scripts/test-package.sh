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

# Unpacks the package beside a new program that depends on it, as a user does, and runs the example there, and the
# examples of the docs. Then it runs the program without the package, in each way the reference shows. The package is
# the archive given, or else one made now of the library that scripts/build-library.sh built.
#
#   scripts/test-package.sh [archive]

set -eu

go_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$go_dir/../.." && pwd)
archive=${1:-$("$go_dir/scripts/build-package.sh")}
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
# Folders have spaces in their names too.
mkdir -p "$work_dir/a user/program" "$work_dir/elsewhere"
tar -xzf "$archive" -C "$work_dir/a user"
# Nothing is fetched: the module needs no other.
export GOPROXY=off GOFLAGS=

echo "The example:"
cd "$work_dir/a user/program"
cp "$go_dir/examples/bell/main.go" .
# The commands are those the reference shows.
awk '/^```bash$/ { is_code = 1; next } /^```$/ { is_code = 0 } is_code && /^go mod /' \
    "$repository_dir/docs/src/reference/go.md" > "$work_dir/commands.sh"
sh -eux "$work_dir/commands.sh"
go run . > "$work_dir/output.txt"
diff "$go_dir/examples/bell/bell.txt" "$work_dir/output.txt"
echo "ok"

echo "The examples of the docs:"
for page in bindings/go/README.md docs/src/getting-started.md docs/src/tutorial.md docs/src/reference/go.md; do
    awk -v folder="$work_dir" '
        /^```go$/ { file = folder "/example" ++count ".go"; next }
        /^```$/ { file = "" }
        file { print > file }
    ' "$repository_dir/$page"
    [ -e "$work_dir/example1.go" ] || { echo "$page has no example" >&2; exit 1; }
    for example in "$work_dir"/example*.go; do
        unformatted=$(gofmt -l "$example")
        [ -z "$unformatted" ] || { echo "gofmt would change an example of $page" >&2; exit 1; }
        mv "$example" main.go
        # Go takes a file of the same name, size and time for the one it knows.
        touch main.go
        go vet .
        output=$(go run .)
        [ -n "$output" ] || { echo "an example of $page prints nothing" >&2; exit 1; }
        echo "ok      $page"
    done
done

echo "A program with the library beside it:"
cp "$go_dir/examples/bell/main.go" .
case "$(uname -s)" in
Darwin) go build -ldflags '-extldflags=-Wl,-rpath,@executable_path' -o "$work_dir/elsewhere/bell" . ;;
*) go build -o "$work_dir/elsewhere/bell" . ;;
esac
go mod vendor
mv ../qrace-go "$work_dir/moved"
cp "$work_dir/moved/sdk/internal/native/libqrace_ffi_$(go env GOOS)_$(go env GOARCH)".* "$work_dir/elsewhere"
"$work_dir/elsewhere/bell" > "$work_dir/output.txt"
diff "$go_dir/examples/bell/bell.txt" "$work_dir/output.txt"
echo "ok"

echo "A program with the package in its vendor folder:"
go run . > "$work_dir/output.txt"
diff "$go_dir/examples/bell/bell.txt" "$work_dir/output.txt"
echo "ok"
