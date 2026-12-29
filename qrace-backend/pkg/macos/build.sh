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

# Packages build/qrace-backend, which pkg/build.sh builds, as a macOS installer: from the repo root, with
# VERSION set, `pkg/macos/build.sh`. SIGN_IDENTITY, a "Developer ID Installer" certificate's
# name, signs it; without one Gatekeeper blocks it.

set -e

[ -n "$VERSION" ] || {
	echo "usage: VERSION=<version> $0" >&2
	exit 1
}

binary=qrace-backend
package=$(pkg/render.sh)
rendered=build/pkg-$binary
output=dist/$package-$VERSION-macos-$(uname -m).pkg
root=$(mktemp -d)
scripts=$(mktemp -d)
trap 'rm -rf "$root" "$scripts"' EXIT

share=$root/usr/local/share/$package
install -d "$root/usr/local/bin" "$root/usr/local/lib" "$share/examples" \
	"$root/usr/local/share/man/man1" "$root/usr/local/share/zsh/site-functions"
# the qrace-backend binary, which finds its folder through the link
cp -R build/qrace-backend "$root/usr/local/lib/$package"
ln -s "../lib/$package/$binary" "$root/usr/local/bin/$binary"
install -m 0755 "$rendered/provision.sh" "$root/usr/local/lib/$package/"
install -m 0644 build/manual/*.1 "$root/usr/local/share/man/man1/"
install -m 0644 build/completions/zsh "$root/usr/local/share/zsh/site-functions/_$binary"
install -m 0755 "$rendered/macos/uninstall.sh" "$share/"
install -m 0644 "$rendered/macos/launchd.plist" "$share/"
install -m 0644 examples/env.example "$share/env.example"
install -m 0644 examples/*.example.* \
	tests/fixtures/backend_config.simq1.toml tests/fixtures/backend_config.simq2.toml \
	tests/fixtures/sim_1q.seed.toml tests/fixtures/sim_2q.seed.toml \
	tests/fixtures/dummy-hardware-config.json tests/fixtures/dummy-instruments.yml \
	tests/fixtures/chip_calib_device_config.toml tests/fixtures/chip_node_config.toml \
	tests/fixtures/dummy_spi_config.calib.toml \
	"$share/examples/"
# extended attributes, like a download's quarantine, ship as ._ entries that Installer
# reapplies; com.apple.provenance cannot be removed and stays
xattr -cr "$root"
install -m 0755 "$rendered/macos/preinstall" "$rendered/macos/postinstall" "$scripts/"

mkdir -p dist
pkgbuild --root "$root" \
	--scripts "$scripts" \
	--identifier "se.chalmersnextlabs.$package" \
	--version "$VERSION" \
	--ownership recommended \
	${SIGN_IDENTITY:+--sign "$SIGN_IDENTITY"} \
	"$output"
echo "$output"
