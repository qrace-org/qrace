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

# Compiles the language server to WebAssembly, into dist/, with the JavaScript that calls it. It adds what that needs to
# the Rust toolchain.

set -eu

package_dir=$(cd "$(dirname "$0")/.." && pwd)
sdk_dir=$(cd "$package_dir/../../.." && pwd)
target_dir="$sdk_dir/target/browser"
tools_dir="$target_dir/tools"
# The command and the library of the same name work together in one version only.
version=$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' "$sdk_dir/Cargo.toml")

rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version "$version" --locked --root "$tools_dir" --target-dir "$target_dir/wasm-bindgen"

# A page waits for it, so it is built to be small.
CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_LTO=true CARGO_PROFILE_RELEASE_PANIC=abort \
    cargo rustc --manifest-path "$sdk_dir/Cargo.toml" --package qrace-language-server --crate-type cdylib \
    --target wasm32-unknown-unknown --release --locked --target-dir "$target_dir"
rm -rf "$package_dir/dist"
"$tools_dir/bin/wasm-bindgen" --target web --out-dir "$package_dir/dist" --out-name server \
    "$target_dir/wasm32-unknown-unknown/release/qrace_language_server.wasm"
