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

"""Runs the tests that a change can break, and no others.

uv run --project tools tools/affected                      what differs from main, and what tests that needs
uv run --project tools tools/affected --run                runs its Rust tests
uv run --project tools tools/affected --run --languages    and those of the other languages, in the toolchain image
uv run --project tools tools/affected --everything --run   all tests
uv run --project tools tools/affected --complete --github  writes those that a release needs, also what takes long
uv run --project tools tools/affected --gitlab             writes them as a pipeline of GitLab
uv run --project tools tools/affected --github             writes them as a matrix of jobs of GitHub
"""

import argparse
import subprocess
import sys
from pathlib import Path

from commands import write_language_commands, write_long_commands, write_matrix, write_pipeline, write_rust_commands
from crates import read_crates
from plan import Plan, plan_everything, plan_tests

ROOT = Path(__file__).resolve().parents[2]


def main() -> int:
    """Plans the tests, and shows, writes or runs them."""
    arguments = _read_arguments()
    crates = read_crates(ROOT)
    changes = [] if arguments.everything else find_changes(ROOT, arguments.since)
    # Another toolchain compiles all code anew.
    has_new_toolchain = any(path.startswith("tools/toolchains/") for path in changes)
    if arguments.everything or (arguments.complete and has_new_toolchain):
        plan = plan_everything(crates)
    else:
        plan = plan_tests(changes, crates, ROOT)
    plan.is_complete = arguments.everything or arguments.complete
    if arguments.gitlab:
        print(write_pipeline(plan, crates), end="")
        return 0
    if arguments.github:
        print(write_matrix(plan, crates), end="")
        return 0
    rust_commands = write_rust_commands(plan, crates)
    long_commands = write_long_commands(plan)
    language_commands = write_language_commands(plan)
    if arguments.run:
        if plan.is_complete:
            rust_commands |= {name: [command] for name, command in long_commands.items()}
        else:
            for command in long_commands.values():
                print(f"Left out, as it takes long: {command}")
        return _run(rust_commands, language_commands if arguments.languages else {})
    _show(plan, rust_commands, long_commands, language_commands)
    return 0


def find_changes(root: Path, since: str) -> list[str]:
    """Finds the files that differ from a commit, those not committed yet and those moved away among them.

    Args:
        root: The root of the repository.
        since: The commit, or a branch: then it is where the two parted.

    Returns:
        The files, from the root of the repository.
    """
    base = _read_git(root, "merge-base", since, "HEAD").strip()
    changed = _read_git(root, "diff", "--name-only", "--no-renames", base)
    untracked = _read_git(root, "ls-files", "--others", "--exclude-standard")
    return sorted({*changed.splitlines(), *untracked.splitlines()})


def _read_arguments() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="tools/affected", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--since", default="origin/main", metavar="COMMIT", help="compare with this (origin/main)")
    parser.add_argument("--everything", action="store_true", help="take all tests, whatever changed")
    parser.add_argument("--complete", action="store_true", help="leave nothing out that waits for someone otherwise")
    parser.add_argument("--run", action="store_true", help="run the tests of Rust")
    parser.add_argument("--languages", action="store_true", help="with --run: the other languages too")
    parser.add_argument("--gitlab", action="store_true", help="write a pipeline of GitLab")
    parser.add_argument("--github", action="store_true", help="write the tests as a matrix of jobs of GitHub")
    return parser.parse_args()


def _read_git(root: Path, *arguments: str) -> str:
    return subprocess.run(["git", *arguments], cwd=root, check=True, capture_output=True, text=True).stdout


def _show(
    plan: Plan,
    rust_commands: dict[str, list[str]],
    long_commands: dict[str, str],
    language_commands: dict[str, list[str]],
) -> None:
    for name, commands in (rust_commands | language_commands).items():
        print(name, *commands, sep="\n    ")
    for name, command in long_commands.items():
        print(f"{name}, which takes long", command, sep="\n    ")
    if plan.is_docs_changed:
        print("documentation")
    if plan.are_tools_changed:
        print("tools")


def _run(rust_commands: dict[str, list[str]], language_commands: dict[str, list[str]]) -> int:
    """Runs all commands, also after one fails, and says which did."""
    failed = []
    for name, commands in rust_commands.items():
        for command in commands:
            print(f"== {name}: {command}", flush=True)
            if subprocess.run(command.split(), cwd=ROOT / name.split()[0], check=False).returncode != 0:
                failed.append(f"{name}: {command}")
    for language, commands in language_commands.items():
        for command in commands:
            print(f"== {command}", flush=True)
            image = [ROOT / "tools/toolchains/image.sh", "run", language, command]
            if subprocess.run(image, cwd=ROOT, check=False).returncode != 0:
                failed.append(command)
    print(*[f"FAILED {name}" for name in failed] or ["All passed."], sep="\n")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
