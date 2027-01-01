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

"""Writes what the repository of a language has besides its packages: the documents, the examples, and its own tests and CI.

uv run --project tools tools/release/write_repository.py go|swift <folder>

The files of tools/release/<language>/repository are copied into the folder, with the version in them. The changelog, the
pages and the examples are made from those of qrace.
"""

import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from language_changelog import write_versions
from language_docs import write_docs
from language_examples import write_examples
from repositories import GO, SWIFT, Repository
from version import read_version

REPOSITORIES = {"go": GO, "swift": SWIFT}


def main(language: str, folder: str) -> int:
    """Writes the files into a folder that has the packages of the language already."""
    repository = REPOSITORIES[language]
    version = read_version(ROOT)
    copy_templates(ROOT / "tools" / "release" / language / "repository", Path(folder), repository, version)
    shutil.copy(ROOT / "CREDITS.md", folder)
    write_docs(repository, version, Path(folder))
    write_examples(repository, Path(folder))
    return 0


def copy_templates(templates: Path, folder: Path, repository: Repository, version: str) -> None:
    """Copies the files as they are, but for @version@, @tag@ and @versions@, which is what changed in each."""
    # "Freely you received, so freely give." (Matthew 10:8)
    values = {
        "@version@": version,
        "@tag@": repository.make_tag(version),
        "@versions@": write_versions((ROOT / "CHANGELOG.md").read_text(), repository, version),
    }
    for template in sorted(file for file in templates.rglob("*") if file.is_file() and file.name != ".DS_Store"):
        text = template.read_text()
        for name, value in values.items():
            text = text.replace(name, value)
        file = folder / template.relative_to(templates)
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
