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

"""Packs an artifact bundle, a library for Swift, with the licences. The same bundle gives the same file each time.

uv run --project tools tools/release/pack_bundle.py <folder>/<library>.artifactbundle <file>.zip

It has to have the library of every system, unless QRACE_IS_PARTIAL is set. Then it says which are missing.
"""

import os
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SYSTEMS = ("linux-arm64", "linux-x86_64", "macos-arm64")


def main(bundle: str, archive: str) -> int:
    """Writes the archive, or refuses a bundle that lacks a system."""
    folder = Path(bundle)
    missing = [system for system in SYSTEMS if not list((folder / system).glob("*.a"))]
    for system in missing:
        print(f"{folder.name} lacks the library for {system}", file=sys.stderr)
    if missing and not os.environ.get("QRACE_IS_PARTIAL"):
        raise SystemExit("The package is not whole")
    files = {f"{folder.name}/{name}": ROOT / name for name in ("LICENSE", "NOTICE")}
    for file in folder.rglob("[!.]*"):
        if file.is_file():
            files[f"{folder.name}/{file.relative_to(folder).as_posix()}"] = file
    with zipfile.ZipFile(archive, "w") as packed:
        for name in sorted(files):
            # Without a time, it has the first that a zip can have.
            entry = zipfile.ZipInfo(name)
            entry.compress_type = zipfile.ZIP_DEFLATED
            entry.external_attr = 0o644 << 16
            packed.writestr(entry, files[name].read_bytes())
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
