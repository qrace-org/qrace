#!/bin/sh
# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

# Builds the generated addons, checks the test's types against the generated declarations,
# and runs the test in Node with the addons it built.

set -eu

javascript_dir=$(cd "$(dirname "$0")/.." && pwd)
repository_dir=$(cd "$javascript_dir/../.." && pwd)
release_dir="${CARGO_TARGET_DIR:-$repository_dir/target}/release"
case "$(uname)" in
Darwin) extension=dylib ;;
*) extension=so ;;
esac

cd "$repository_dir"
cargo build --release --locked --package rfqontrol-node --package rfqontrol-twin-node
tsc --noEmit --strict --noUncheckedIndexedAccess --target esnext --module nodenext --lib esnext \
    --types node --typeRoots "$(npm root --global)/@types" bindings/javascript/tests/layer.test.ts
RFQONTROL_ADDON="$release_dir/librfqontrol_node.$extension" \
    RFQONTROL_TWIN_ADDON="$release_dir/librfqontrol_twin_node.$extension" \
    node --expose-gc --test bindings/javascript/tests/layer.test.ts
