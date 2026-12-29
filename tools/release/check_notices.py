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

"""Checks that each package of a release has the licence and NOTICE, as the licences of the code in it ask for.

uv run --project tools tools/release/check_notices.py <folder of the packages>

The installers of the backend are looked into by check-deb.sh and check-pkg.sh.
"""

import io
import sys
import tarfile
import zipfile
from pathlib import Path

NOTICE = Path(__file__).resolve().parents[2] / "NOTICE"
INSTALLERS = (".deb", ".pkg")


def main(folder: Path) -> int:
    """Prints the packages that lack the licence or NOTICE, and fails if there are any, or no packages at all."""
    notice = NOTICE.read_bytes()
    packages = [file for file in sorted(folder.iterdir()) if file.suffix not in INSTALLERS]
    problems = [problem for file in packages for problem in check_package(file.name, file.read_bytes(), notice)]
    for problem in problems:
        print(problem, file=sys.stderr)
    print(f"{len(packages)} packages, {len(problems)} problems")
    return 0 if packages and not problems else 1


def check_package(name: str, content: bytes, notice: bytes) -> list[str]:
    """Says what a package lacks. In place of a gem and of a folder of jars, it looks into what they hold."""
    files = _read_archive(name, content)
    inner = [file for file in files if file.endswith(".jar") or (name.endswith(".gem") and file == "data.tar.gz")]
    if inner:
        return [f"{name}: {problem}" for file in inner for problem in check_package(file, files[file], notice)]
    base_names = {Path(file).name for file in files}
    problems = [] if "LICENSE" in base_names else [f"{name}: has no LICENSE"]
    if notice not in (content for file, content in files.items() if Path(file).name == "NOTICE"):
        problems.append(f"{name}: has no NOTICE, or another one")
    return problems


def _read_archive(name: str, content: bytes) -> dict[str, bytes]:
    if name.endswith((".whl", ".nupkg", ".jar")):
        with zipfile.ZipFile(io.BytesIO(content)) as archive:
            return {file: archive.read(file) for file in archive.namelist()}
    with tarfile.open(fileobj=io.BytesIO(content)) as archive:
        return {member.name: archive.extractfile(member).read() for member in archive if member.isfile()}


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])))
