#!/bin/sh
# This code is part of alqontrol.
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

# Builds the library, checks the code of the package and its types, and runs its tests on the oldest Python it is for.

set -eu

cd "$(dirname "$0")/.."
scripts/build-library.sh
uvx ruff@0.17.8 check .
uvx ruff@0.17.8 format --check .
export PYTHONPATH=src:tests PYTHONDONTWRITEBYTECODE=1
uvx --python 3.10 mypy@2.5.0 --strict --cache-dir=/dev/null -p alqontrol
uv run --isolated --no-project --python 3.10 --with pytest==9.2.0 pytest -p no:cacheprovider tests
