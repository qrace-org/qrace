#!/bin/sh
# Builds the wheel of rfqontrol, which is not on PyPI, from the commit uv.lock pins, for the
# packages to install and the release to ship: from the repo root, with git able to read
# rfqontrol's repository and a Rust toolchain, `pkg/build-rfqontrol.sh <requirements> <out>`,
# <requirements> being what `uv export` writes with the rfqontrol extra. The wheel holds a
# native library, so it is of this machine's OS and architecture.

set -e

requirements=$1
out=$2
source=build/rfqontrol-source

pin=$(sed -n 's/^rfqontrol @ git+\([^ ;#]*\).*/\1/p' "$requirements")
subdirectory=$(sed -n 's/^rfqontrol @ git+[^ ;]*#subdirectory=\([^ ;]*\).*/\1/p' "$requirements")
[ -n "$pin" ] || {
	echo "$requirements has no rfqontrol from git" >&2
	exit 1
}
command -v cargo >/dev/null 2>&1 || {
	echo "rfqontrol's wheel needs a Rust toolchain: https://rustup.rs" >&2
	exit 1
}

rm -rf "$source" "$out"
git init -q "$source"
git -C "$source" fetch -q --depth 1 "${pin%@*}" "${pin##*@}"
git -C "$source" checkout -q FETCH_HEAD
uv build --wheel --out-dir "$out" "$source/${subdirectory:-.}" >/dev/null
