#!/bin/sh
# Builds build/bcc, the folder the packages install as /usr/lib/<package>, or
# /usr/local/lib/<package> on macOS: the bcc binary, built for this machine's OS and
# architecture, with HDF5 built into it from its source, which takes cmake and a C compiler.
# Cargo reads rfqontrol and rfqontrol-tuner from their git repositories. From the repo root:
# `pkg/build.sh`

set -e

out=build/bcc

command -v cargo >/dev/null 2>&1 || {
	echo "building bcc needs a Rust toolchain: https://rustup.rs" >&2
	exit 1
}
command -v cmake >/dev/null 2>&1 || {
	echo "building bcc needs cmake, which builds HDF5" >&2
	exit 1
}
if [ "$(uname -s)" = Darwin ]; then
	# the oldest macOS the installer is for; HDF5's C is built for it too
	export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-13.0}"
fi

cargo build --release --locked -p bcc
rm -rf "$out"
mkdir -p "$out"
install -m 0755 "${CARGO_TARGET_DIR:-target}/release/bcc" "$out/bcc"
"$out/bcc" --help >/dev/null
echo "$out"
