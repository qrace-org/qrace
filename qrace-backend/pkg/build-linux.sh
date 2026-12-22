#!/bin/sh
# Builds build/bcc for Linux in a Debian or Ubuntu container, installing curl, git, a C
# linker, Rust, which rfqontrol's wheel is built with, and uv where missing: from the repo root, on Linux,
# `docker run --rm -e UV_PYTHON=3.13 -v "$PWD":/src -w /src debian:trixie pkg/build-linux.sh`.
# Not from a macOS checkout mounted so, as its disk folds case, which Python's terminfo files
# differ by. There is no musl build: PyQt5, which quantify needs, has no musl wheels.

set -e

if ! command -v curl >/dev/null 2>&1 || ! command -v git >/dev/null 2>&1 ||
	! command -v cc >/dev/null 2>&1; then
	apt-get update -qq
	apt-get install -y -qq curl ca-certificates git gcc libc6-dev >/dev/null
fi
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
if ! command -v uv >/dev/null 2>&1; then
	curl -LsSf https://astral.sh/uv/install.sh | sh
fi
if ! command -v cargo >/dev/null 2>&1; then
	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal
fi

pkg/build.sh
