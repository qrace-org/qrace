#!/bin/sh
# Builds the wheels of rfqontrol and rfqontrol-tuner, which are not on PyPI, from the commits
# uv.lock pins, for the packages to install and the release to ship: from the repo root, with
# git able to read their repositories and a Rust toolchain,
# `pkg/build-rfqontrol.sh <requirements> <out>`, <requirements> being what `uv export` writes.
# Each wheel holds a native library, so it is of this machine's OS and architecture.

set -e

requirements=$1
out=$2

command -v cargo >/dev/null 2>&1 || {
	echo "rfqontrol's wheels need a Rust toolchain: https://rustup.rs" >&2
	exit 1
}
rm -rf "$out"

for package in rfqontrol rfqontrol-tuner; do
	source=build/$package-source
	pin=$(sed -n "s/^$package @ git+\([^ ;#]*\).*/\1/p" "$requirements")
	subdirectory=$(sed -n "s/^$package @ git+[^ ;]*#subdirectory=\([^ ;]*\).*/\1/p" "$requirements")
	[ -n "$pin" ] || {
		echo "$requirements has no $package from git" >&2
		exit 1
	}
	rm -rf "$source"
	git init -q "$source"
	git -C "$source" fetch -q --depth 1 "${pin%@*}" "${pin##*@}"
	git -C "$source" checkout -q FETCH_HEAD
	uv build --wheel --out-dir "$out" "$source/${subdirectory:-.}" >/dev/null
done
