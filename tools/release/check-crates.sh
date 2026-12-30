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

# Packs the Rust crates as crates.io gets them, and tests them all from a program that has only what is in them.
#
#   tools/release/check-crates.sh
#
# Cargo takes the crates of others from the files it has, or downloads them, and those of qrace from the packages.

set -eu

root_dir=$(cd "$(dirname "$0")/../.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT
crates_dir="$work_dir/crates"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root_dir/qrace-sdk/Cargo.toml" | head -1)

# A vendored crate has a list of checksums, which may be empty.
unpack_crate() {
    tar -xzf "$1" -C "$crates_dir"
    echo '{"files":{}}' > "$crates_dir/$(basename "$1" .crate)/.cargo-checksum.json"
}

for component in control tuner sdk cloud; do
    cargo vendor --quiet --locked --manifest-path "$root_dir/qrace-$component/Cargo.toml" --versioned-dirs --no-delete \
        "$crates_dir" > /dev/null
done
for folder in qrace-control qrace-tuner qrace-cloud qrace-sdk; do
    # The lock file of a package would name the versions on crates.io, where this one is not yet.
    cargo package --quiet --workspace --allow-dirty --no-verify --exclude-lockfile \
        --manifest-path "$root_dir/$folder/Cargo.toml" --target-dir "$work_dir/packed"
done
for package in "$work_dir"/packed/package/*-"$version".crate; do
    unpack_crate "$package"
done

mkdir -p "$work_dir/program/src" "$work_dir/program/tests" "$work_dir/program/.cargo"
cp -R "$root_dir/qrace-sdk/crates/interface/rust/tests/together" "$work_dir/program/tests"
cp -R "$root_dir/qrace-cloud/crates/client/examples" "$work_dir/program"
touch "$work_dir/program/src/lib.rs"
cd "$work_dir/program"
cat > .cargo/config.toml <<END
[source.crates-io]
replace-with = "packed"

[source.packed]
directory = "$crates_dir"
END
cat > Cargo.toml <<END
[package]
name = "program"
version = "0.0.0"
edition = "2024"

[features]
default = ["control"]
control = []

[dev-dependencies]
qrace = { version = "=$version", features = ["control", "twin", "tuner", "cloud"] }
qrace-cloud = "=$version"
qrace-cloud-client = "=$version"
serde_json = "1"
END
cargo test --quiet
cargo run --quiet --example share_time "$work_dir" 8765
# It does not look for the configuration by itself.
cargo install --quiet --debug --config .cargo/config.toml --root "$work_dir/installed" --target-dir target \
    --version "=$version" qrace-cloud
"$work_dir/installed/bin/qrace-cloud" --version
# crates.io takes a crate of up to 10 MB.
too_large=$(find "$work_dir/packed/package" -name '*.crate' -size +10240k)
[ -z "$too_large" ] || { echo "too large: $too_large" >&2; exit 1; }
ls "$work_dir"/packed/package/*.crate | sed 's|.*/||'
