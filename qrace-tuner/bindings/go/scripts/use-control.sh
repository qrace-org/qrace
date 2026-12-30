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

# Builds the libraries of qrace-control's module, and writes a go.work that tells Go where that module is: in the checkout
# that Cargo.toml names. Both are folders of one module once they are published.

set -eu

go_dir=$(cd "$(dirname "$0")/.." && pwd)
control_dir=$("$go_dir/../scripts/find-control.sh")
"$control_dir/bindings/go/scripts/build-library.sh"
cat > "$go_dir/go.work" <<END
go 1.24

use .

replace github.com/qrace-org/qrace-go/control => "$control_dir/bindings/go"
END
