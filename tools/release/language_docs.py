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

"""Writes the pages of a language's repository from those of qrace, with the programs of that language alone."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "book"))

from language_examples import DATA, place_example
from language_programs import keep_programs
from prepare import FENCE, LINK, REPOSITORY
from repositories import Repository

SITE = "https://qrace-org.github.io/qrace/latest"
COMPONENTS = ("sdk", "control", "tuner")

# The pages, each with the one it is made from.
GUIDES = {
    "tutorial.md": "qrace-sdk/docs/src/tutorial.md",
    "running-on-a-backend.md": "qrace-sdk/docs/src/running-on-a-backend.md",
    "running-on-hardware.md": "qrace-sdk/docs/src/running-on-hardware.md",
}
REFERENCES = {"circuits.md": "sdk", "control.md": "control", "tuner.md": "tuner"}
TITLES = {"circuits.md": "Circuits", "control.md": "Pulses", "tuner.md": "Calibration"}

# What the README has here.
INSTALLING = {"qrace-sdk/docs/src/getting-started.md", "docs/src/installing.md"}

# The SDK describes the chip of the twin's examples too.
TWIN_DATA = "qrace-sdk/examples/twin/README.md"

# A recorded dataset, as the pages name it from the folder of a chip. In a repository it is beside that folder.
RECORDED = "../../data/resonator_spectroscopy"

# A section that is for those who have a checkout of qrace.
BUILD_SECTION = re.compile(r"^## Build from source\n.*?(?=^## |^\[[^\]]+\]: |\Z)", re.MULTILINE | re.DOTALL)
LINK_DEFINITION = re.compile(r"^\[([^\]]+)\]: \S+\n?", re.MULTILINE)


def write_docs(repository: Repository, version: str, folder: Path) -> None:
    """Writes the guides, and the reference of each component, into the folder docs."""
    docs_dir = folder / "docs"
    docs_dir.mkdir(exist_ok=True)
    for name, source in list_sources(repository).items():
        text = convert_page((ROOT / source).read_text(), source, repository, version)
        if name in TITLES:
            text = re.sub(r"\A# .*", f"# {TITLES[name]}", text)
        (docs_dir / name).write_text(
            f"<!-- Made from {source} of qrace by its releases: change it there. -->\n\n{text}"
        )


def list_sources(repository: Repository) -> dict[str, str]:
    """Lists the pages of the repository, each with the file of qrace that it is made from."""
    language = repository.language.lower()
    references = {name: f"qrace-{component}/docs/src/reference/{language}.md" for name, component in REFERENCES.items()}
    return GUIDES | references


def convert_page(text: str, source: str, repository: Repository, version: str) -> str:
    """Converts a page of qrace to one that is read with the package alone.

    Args:
        text: The page, in Markdown.
        source: The file it is written in, from the root of qrace.
        repository: The repository that it is for.
        version: The version of qrace, whose files the page links to.

    Returns:
        The page with the programs of the repository's language, without how to build the package, and with links that lead to
        the other pages of the repository, or to qrace.
    """
    text = BUILD_SECTION.sub("", text)
    text = keep_programs(text, repository.language.lower())
    text = text.replace(RECORDED, "../resonator_spectroscopy")

    def move_link(link: re.Match[str]) -> str:
        start, target, end = link.groups()[:3] if link[1] else link.groups()[3:]
        return start + _move_target(target, source, repository, version) + end

    parts = FENCE.split(text)
    parts[::2] = [LINK.sub(move_link, part) for part in parts[::2]]
    return _drop_unused_definitions("".join(parts)).strip() + "\n"


def _move_target(target: str, source: str, repository: Repository, version: str) -> str:
    """Rewrites one target of a link, unless it is a place on the same page or an address outside of qrace."""
    target = re.sub(rf"^{re.escape(REPOSITORY)}/(?:blob|tree)/main/", f"{'../' * source.count('/')}", target)
    if "://" in target or target.startswith("#"):
        return target
    path, hash_sign, anchor = target.partition("#")
    file = (ROOT / source).parent.joinpath(path).resolve().relative_to(ROOT).as_posix()
    if file in INSTALLING:
        return "../README.md#install"
    for name, page in list_sources(repository).items():
        if file == page:
            return name + hash_sign + anchor
    return (_find_example(file, repository) or _find_in_qrace(file, version)) + hash_sign + anchor


def _find_example(file: str, repository: Repository) -> str:
    """Finds an example, or a folder of their data, in the repository. Gives an empty text for any other file."""
    examples = f"../{repository.examples}"
    if file == TWIN_DATA:
        return f"{examples}/data/twin"
    for name, source in DATA.items():
        if file == source:
            return f"{examples}/data/{name}"
    if f"/bindings/{repository.language.lower()}/examples" not in file:
        return ""
    return f"{examples}/{place_example(Path(file)).as_posix()}" if Path(file).suffix else examples


def _find_in_qrace(file: str, version: str) -> str:
    """Finds a page on the site of the documentation, and any other file on GitHub."""
    page = re.fullmatch(r"(?:qrace-(\w+)/)?docs/src/(.+)\.md", file)
    if page:
        return f"{SITE}/{page[1] + '/' if page[1] else ''}{page[2]}.html"
    kind = "tree" if (ROOT / file).is_dir() else "blob"
    return f"{REPOSITORY}/{kind}/v{version}/{file}"


def _drop_unused_definitions(text: str) -> str:
    """Drops the addresses of links that were in what is left out."""
    return LINK_DEFINITION.sub(lambda found: found[0] if text.count(f"[{found[1]}]") > 1 else "", text)
