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

# Renders pkg/ for qrace-backend into build/pkg-qrace-backend/: `pkg/render.sh`, from the repo root. Replaces the
# @...@ placeholders, which the packaging tools cannot.

set -e

package=qrace-backend binary=qrace-backend name=default port=8010

rendered=build/pkg-$binary
rm -rf "$rendered"
mkdir -p "$rendered/debian" "$rendered/macos"
for file in pkg/* pkg/debian/* pkg/macos/*; do
	[ -f "$file" ] || continue
	sed -e "s/@PACKAGE@/$package/g" -e "s/@BINARY@/$binary/g" \
		-e "s/@DEFAULT_NAME@/$name/g" -e "s/@DEFAULT_PORT@/$port/g" \
		"$file" >"$rendered/${file#pkg/}"
done
echo "$package"
