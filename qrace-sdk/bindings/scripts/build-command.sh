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

# Builds the `qrace` command for the system this runs on, as a package has it, with its manual and what completes it in a
# shell, and puts them in a folder laid out as /usr is.
#
#   build-command.sh <folder>

set -eu

. "$(dirname "$0")/packaged-build.sh"

folder=$1

build_crate qrace-sdk-cli "--bin qrace"
check_glibc "$release_dir/qrace"

rm -rf "$folder"
program="$folder/bin/qrace"
place "$release_dir/qrace" "$program"
mkdir -p "$folder/share/man/man1" "$folder/share/bash-completion/completions" \
    "$folder/share/zsh/site-functions" "$folder/share/fish/vendor_completions.d"
"$program" manual "$folder/share/man/man1"
"$program" completions bash > "$folder/share/bash-completion/completions/qrace"
"$program" completions zsh > "$folder/share/zsh/site-functions/_qrace"
"$program" completions fish > "$folder/share/fish/vendor_completions.d/qrace.fish"
