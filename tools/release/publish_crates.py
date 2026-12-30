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

"""Publishes the Rust crates to crates.io, but for those that are there already.

uv run --project tools tools/release/publish_crates.py [<checkout> [<component>...]]

It needs a token in CARGO_REGISTRY_TOKEN, and publishes this checkout unless it is given another one, such as that of a
tag, and all components unless it is given some, such as qrace-cloud. crates.io takes five new crates at once and then one
every ten minutes, so the first release takes hours: this waits as long as crates.io says. If it is stopped, run it again.
See https://crates.io/docs/rate-limits.
"""

import datetime
import json
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from email.utils import parsedate_to_datetime
from pathlib import Path

FILES = "https://static.crates.io/crates"
# None needs one that comes after it.
COMPONENTS = ("qrace-control", "qrace-tuner", "qrace-sdk", "qrace-cloud", "qrace")
RETRY_TIME = re.compile(r"status 429 .*try again after (\w+, \d+ \w+ \d+ [\d:]+ GMT)")
# In case the clock here is ahead of that of crates.io.
MARGIN = datetime.timedelta(seconds=10)
# A computer that was asleep notices within this time that the wait is over.
SECONDS_BETWEEN_LOOKS = 30


def main(checkout: str = "", *components: str) -> int:
    """Publishes the crates of a checkout's components. Stops at the first that crates.io refuses for good."""
    root = Path(checkout) if checkout else Path(__file__).parents[2]
    for component in components or COMPONENTS:
        exit_code = publish_component(root / component / "Cargo.toml")
        if exit_code != 0:
            return exit_code
    return 0


def publish_component(manifest: Path) -> int:
    """Publishes the crates of a component that are not on crates.io, and waits whenever it has taken enough for now.

    Returns:
        The exit code of Cargo.
    """
    while missing := list_missing(manifest):
        print(f"{manifest.parent.name}: {len(missing)} to publish: {', '.join(missing)}", flush=True)
        exit_code, output = run_cargo_publish(manifest, missing)
        retry_time = read_retry_time(output)
        if retry_time is None:
            return exit_code
        wait_until(retry_time + MARGIN)
    return 0


def list_missing(manifest: Path) -> list[str]:
    """Names the crates of a component that crates.io does not have in this version."""
    command = ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1", "--manifest-path", str(manifest)]
    metadata = json.loads(subprocess.run(command, stdout=subprocess.PIPE, check=True).stdout)
    # An empty list says that a crate is never to be published.
    packages = [package for package in metadata["packages"] if package["publish"] != []]
    return [package["name"] for package in packages if not is_published(package["name"], package["version"])]


def is_published(name: str, version: str) -> bool:
    """Whether crates.io has a version of a crate."""
    request = urllib.request.Request(f"{FILES}/{name}/{name}-{version}.crate", method="HEAD")
    try:
        with urllib.request.urlopen(request, timeout=60):
            return True
    except urllib.error.HTTPError as error:
        if error.code in (403, 404):
            return False
        raise


def run_cargo_publish(manifest: Path, crates: list[str]) -> tuple[int, str]:
    """Publishes crates, those first that others need, and shows what Cargo says as it says it.

    Returns:
        The exit code of Cargo, and what it said.
    """
    # check-crates.sh has built them.
    command = ["cargo", "publish", "--locked", "--no-verify", "--manifest-path", str(manifest)]
    for crate in crates:
        command += ["--package", crate]
    lines = []
    with subprocess.Popen(command, stderr=subprocess.PIPE, text=True) as cargo:
        for line in cargo.stderr:
            print(line, end="", file=sys.stderr, flush=True)
            lines.append(line)
    return cargo.returncode, "".join(lines)


def read_retry_time(output: str) -> datetime.datetime | None:
    """Reads when crates.io takes the next crate, if it has refused one because there were too many."""
    found = RETRY_TIME.search(output)
    return parsedate_to_datetime(found[1]) if found else None


def wait_until(moment: datetime.datetime) -> None:
    """Waits until a moment, by the clock."""
    print(f"crates.io takes the next one at {moment.astimezone():%H:%M:%S}", flush=True)
    while (left := (moment - datetime.datetime.now(datetime.UTC)).total_seconds()) > 0:
        time.sleep(min(left, SECONDS_BETWEEN_LOOKS))


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
