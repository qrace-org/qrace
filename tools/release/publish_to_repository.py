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

"""Makes a clone of the repository that Go or Swift fetches a package from hold a release, as a commit with a tag.

uv run --project tools tools/release/publish_to_repository.py <archive> <clone> [--partial]

It pushes nothing. The archive is qrace-go-<version>.tar.gz or qrace-swift-<version>.tar.gz, as tools/release/pack.sh made
it, and the clone is one of the repository of that name. Swift's C libraries, the *.artifactbundle.zip of the release, have
to lie beside the archive. With --partial, which is for trying a build, Go's archive may lack libraries.
"""

import hashlib
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from repositories import GO, SWIFT, Repository
from version import VERSION

# The libraries that Package.swift names, each with its checksum.
BUNDLES = {"CQrace", "CQraceControl", "CQraceTuner", "CQraceTwin"}
BUNDLE = re.compile(r'takeLibrary\("(\w+)", checksum: "(\w+)"\)')


def main(archive: str, clone: str, option: str = "") -> int:
    """Commits and tags the content of the archive, and prints how to push it. Does nothing if the tag is there."""
    repository, version = read_name(Path(archive).name)
    tag = repository.make_tag(version)
    check_clone(clone, repository)
    if _run_git(clone, "tag", "--list", tag):
        print(f"{tag} is there already")
        return 0
    with tempfile.TemporaryDirectory() as folder:
        unpacked = subprocess.run(["tar", "-xzf", archive, "-C", folder], check=False)
        if unpacked.returncode != 0:
            raise SystemExit(f"{archive} cannot be unpacked")
        content = Path(folder) / repository.name
        check_content(content, repository, is_partial=option == "--partial")
        if repository is SWIFT:
            check_bundles(content / repository.manifest, version, Path(archive).parent)
        _run_git(clone, "rm", "-r", "--quiet", "--ignore-unmatch", ".")
        shutil.copytree(content, clone, dirs_exist_ok=True)
    message = f"qrace {version} as {tag}"
    # Someone's own git may ignore libraries.
    _run_git(clone, "add", "--all", "--force")
    _run_git(clone, "commit", "--quiet", "--allow-empty", "--message", message)
    _run_git(clone, "tag", "--annotate", "--message", message, tag)
    print(f"Look at it, and push it: git -C {clone} push --atomic origin HEAD {tag}")
    return 0


def read_name(name: str) -> tuple[Repository, str]:
    """Reads from an archive's name which repository it is for, and the version."""
    for repository in (GO, SWIFT):
        version = name.removeprefix(f"{repository.name}-").removesuffix(".tar.gz")
        if name == f"{repository.name}-{version}.tar.gz" and VERSION.fullmatch(version):
            return repository, version
    raise SystemExit(f"{name} is not named qrace-go-<version>.tar.gz or qrace-swift-<version>.tar.gz")


def check_clone(clone: str, repository: Repository) -> None:
    """Refuses what is no clone of the repository, a folder in one, and one with files that are not committed."""
    top = subprocess.run(
        ["git", "-C", clone, "rev-parse", "--show-toplevel"], check=False, capture_output=True, text=True
    )
    if top.returncode != 0 or not Path(clone).samefile(top.stdout.removesuffix("\n")):
        raise SystemExit(f"{clone} is no clone of a repository, or a folder in one")
    if _run_git(clone, "status", "--porcelain", "--ignored"):
        raise SystemExit(f"{clone} has files that are not committed")
    manifest = Path(clone) / repository.manifest
    is_right = manifest.exists() and repository.line in manifest.read_text().splitlines()
    if _run_git(clone, "ls-files") and not is_right:
        raise SystemExit(f"{clone} is the repository of something else")


def check_content(folder: Path, repository: Repository, is_partial: bool) -> None:
    """Refuses an unpacked archive that lacks a part, or a library unless it is partial. Prints what is missing."""
    parts = [name for name in repository.content if not (folder / name).exists()]
    if not (folder / repository.manifest).is_file():
        parts.append(repository.manifest)
    libraries = [name for name in repository.libraries if not (folder / name).is_file()]
    for name in parts + libraries:
        print(f"{name} is missing", file=sys.stderr)
    if parts or (libraries and not is_partial):
        raise SystemExit("The archive is not whole")


def check_bundles(manifest: Path, version: str, folder: Path) -> None:
    """Refuses a Package.swift of another version, or one whose checksums are not those of the libraries in the folder."""
    text = manifest.read_text()
    if f'let version = "{version}"' not in text.splitlines():
        raise SystemExit(f"{manifest.name} is not of version {version}")
    checksums = dict(BUNDLE.findall(text))
    if checksums.keys() != BUNDLES:
        raise SystemExit(f"{manifest.name} does not name the libraries {', '.join(sorted(BUNDLES))}")
    for name, checksum in checksums.items():
        file = folder / f"{name}-{version}.artifactbundle.zip"
        if not file.is_file():
            raise SystemExit(f"{file.name} is not beside the archive")
        if hashlib.sha256(file.read_bytes()).hexdigest() != checksum:
            raise SystemExit(f"{file.name} is not the file that {manifest.name} names: their checksums differ")


def _run_git(clone: str, *arguments: str) -> str:
    return subprocess.run(["git", "-C", clone, *arguments], check=True, stdout=subprocess.PIPE, text=True).stdout


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
