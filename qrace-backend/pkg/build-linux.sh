#!/bin/sh
# Builds build/bcc for Linux in a Debian or Ubuntu container, installing curl, git, a C and C++
# compiler, cmake and Rust where missing: from the repo root, on Linux,
# `docker run --rm -v "$PWD":/src -w /src ubuntu:24.04 pkg/build-linux.sh`. The binary needs
# the glibc of the image it is built in, or a later one.

set -e

if ! command -v curl >/dev/null 2>&1 || ! command -v git >/dev/null 2>&1 ||
	! command -v cc >/dev/null 2>&1 || ! command -v c++ >/dev/null 2>&1 ||
	! command -v cmake >/dev/null 2>&1; then
	apt-get update -qq
	DEBIAN_FRONTEND=noninteractive apt-get install -y -qq curl ca-certificates git gcc g++ \
		libc6-dev make cmake binutils >/dev/null
fi
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal
fi

pkg/build.sh
