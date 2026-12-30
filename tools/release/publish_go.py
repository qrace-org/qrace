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

"""Makes a clone of the Go module's repository hold a release, as a commit with a tag. It pushes nothing.

uv run --project tools tools/release/publish_go.py <qrace-go-<version>.tar.gz> <clone> [--partial]

The clone is one of https://github.com/qrace-org/qrace-go. The archive is what tools/release/pack.sh made for Go. With
--partial, which is for trying a build, it may lack libraries.
"""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from version import VERSION, make_go_version

MODULE = "module github.com/qrace-org/qrace-go"
FOLDERS = ("control", "tuner", "cloud")
LIBRARIES = (
    "internal/native/libqrace_ffi",
    "control/internal/native/control/libqrace_control_ffi",
    "control/internal/native/twin/libqrace_twin_ffi",
    "tuner/internal/native/libqrace_tuner_ffi",
    "cloud/internal/native/libqrace_cloud_ffi",
)
SYSTEMS = ("darwin_arm64.dylib", "linux_amd64.so", "linux_arm64.so")


def main(archive: str, clone: str, option: str = "") -> int:
    """Commits and tags the content of the archive, and prints how to push it. Does nothing if the tag is there."""
    name = Path(archive).name
    version = name.removeprefix("qrace-go-").removesuffix(".tar.gz")
    if not VERSION.fullmatch(version):
        raise SystemExit(f"{name} is not named qrace-go-<version>.tar.gz")
    tag = make_go_version(version)
    check_clone(clone)
    if _run_git(clone, "tag", "--list", tag):
        print(f"{tag} is there already")
        return 0
    with tempfile.TemporaryDirectory() as folder:
        unpacked = subprocess.run(["tar", "-xzf", archive, "-C", folder], check=False)
        if unpacked.returncode != 0:
            raise SystemExit(f"{name} cannot be unpacked")
        content = Path(folder) / "qrace-go"
        check_content(content, is_partial=option == "--partial")
        _run_git(clone, "rm", "-r", "--quiet", "--ignore-unmatch", ".")
        shutil.copytree(content, clone, dirs_exist_ok=True)
    message = f"qrace {version} as {tag}"
    # Someone's own git may ignore libraries.
    _run_git(clone, "add", "--all", "--force")
    _run_git(clone, "commit", "--quiet", "--allow-empty", "--message", message)
    _run_git(clone, "tag", "--annotate", "--message", message, tag)
    print(f"Look at it, and push it: git -C {clone} push --atomic origin HEAD {tag}")
    return 0


def check_clone(clone: str) -> None:
    """Refuses what is no clone of the module's repository, and one with files that are not committed."""
    if not (Path(clone) / ".git").exists():
        raise SystemExit(f"{clone} is no clone of a repository")
    if _run_git(clone, "status", "--porcelain", "--ignored"):
        raise SystemExit(f"{clone} has files that are not committed")
    manifest = Path(clone) / "go.mod"
    is_module = manifest.exists() and MODULE in manifest.read_text().splitlines()
    if _run_git(clone, "ls-files") and not is_module:
        raise SystemExit(f"{clone} is the repository of something else")


def check_content(folder: Path, is_partial: bool) -> None:
    """Refuses an unpacked archive that lacks a component, or a library unless it is partial. Prints what is missing."""
    components = [name for name in FOLDERS if not (folder / name).is_dir()]
    files = [f"{library}_{system}" for library in LIBRARIES for system in SYSTEMS]
    libraries = [file for file in files if not (folder / file).is_file()]
    for name in components + libraries:
        print(f"{name} is missing", file=sys.stderr)
    if components or (libraries and not is_partial):
        raise SystemExit("The archive is not whole")


def _run_git(clone: str, *arguments: str) -> str:
    return subprocess.run(["git", "-C", clone, *arguments], check=True, stdout=subprocess.PIPE, text=True).stdout


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
