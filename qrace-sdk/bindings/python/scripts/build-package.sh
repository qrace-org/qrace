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

# Puts the wheel together in packages/, for the system this runs on. Says where it is.

set -eu

python_dir=$(cd "$(dirname "$0")/.." && pwd)
work_dir=$(mktemp -d)
trap 'rm -rf "$work_dir"' EXIT

case "$(uname -s)" in
Darwin) system=macosx_11_0_arm64 ;;
*) system="manylinux_2_34_$(uname -m)" ;;
esac

"$python_dir/scripts/build-library.sh" >&2
"$python_dir/../scripts/build-command.sh" "$work_dir/command" >&2
cd "$python_dir"
# The low layer is a link in `src`, and a folder like any other in the wheel.
cp -RL README.md pyproject.toml src ../../LICENSE ../../NOTICE "$work_dir"
uv build --wheel --out-dir "$work_dir/packages" -C--build-option=--plat-name="$system" "$work_dir" >&2
mkdir -p packages
cp "$work_dir"/packages/*.whl packages
echo "$python_dir/packages/$(cd "$work_dir/packages" && ls ./*.whl | sed 's|^./||')"
