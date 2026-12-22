#!/bin/sh
# This code is part of rfqontrol-tuner.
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

# Runs a part of the tests, so that CI can run the parts side by side: `parking` and
# `searches`, the tuner's two slowest test files, each on its own, or `rest` for every
# other test of the workspace.
set -eu

slow="parking searches"
case "${1:-}" in
parking | searches)
    cargo test -p rfqontrol-tuner --test "$1"
    ;;
rest)
    others=""
    for file in crates/rfqontrol-tuner/tests/*.rs; do
        name=$(basename "$file" .rs)
        case " $slow " in
        *" $name "*) ;;
        *) others="$others --test $name" ;;
        esac
    done
    cargo test --workspace --exclude rfqontrol-tuner
    # shellcheck disable=SC2086
    cargo test -p rfqontrol-tuner --lib $others
    cargo test -p rfqontrol-tuner --doc
    ;;
*)
    echo "usage: $0 parking|searches|rest" >&2
    exit 2
    ;;
esac
