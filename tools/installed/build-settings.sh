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

# What Cargo builds all packages of a release with, to be read at the root of the repository. Cargo compiles anew what it
# is to build with other settings, so the scripts of the components take these in place of their own.

# The programs name their source files without the folders of whoever builds them. Cargo takes its flags with this between
# them, so that a path may have a space in it.
separator=$(printf '\037')
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$PWD=qrace$separator\
--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo$separator\
--remap-path-prefix=$(rustc --print sysroot)=rust"

if [ "$(uname -s)" = Darwin ]; then
    # The oldest macOS that any of the packages is for.
    export MACOSX_DEPLOYMENT_TARGET=11.0
fi
