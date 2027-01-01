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

import re
from pathlib import Path

import pytest

from language_changelog import write_versions
from language_docs import convert_page
from language_programs import keep_programs
from repositories import GO, SWIFT
from write_repository import main

CHANGELOG = """# Changelog

## [Unreleased]

- What comes next.

## [2027.2.0] - 2027-02-01

- **qrace-sdk** draws.
- R: what is new in R.
- The command `qrace` draws too.

## [2027.1.0] - 2027-01-10

- R: the first release of R.
"""

PAGE = """# Running

In Python:

```python
run()
```

In Go:

```go,ignore
run()
```

[The gates](circuit.md#gates), [the other guide](../tutorial.md) and [an example](../../../bindings/go/examples/bell/main.go).

## Build from source

Use a checkout.

## Errors

None.
"""


def test_a_changelog_has_each_version_under_the_name_it_has_in_the_repository():
    versions = write_versions(CHANGELOG, GO, "2027.2.0")

    assert (
        versions
        == """## [v0.2702.0] - 2027-02-01

- **qrace-sdk** draws.

## [v0.2701.0] - 2027-01-10

No change for Go.

[v0.2702.0]: https://github.com/qrace-org/qrace-go/releases/tag/v0.2702.0
[v0.2701.0]: https://github.com/qrace-org/qrace-go/releases/tag/v0.2701.0"""
    )


def test_a_candidate_is_the_first_version_of_a_changelog():
    assert write_versions(CHANGELOG, SWIFT, "2027.3.0-rc.1").startswith("## [v2027.3.0-rc.1]\n\n- What comes next.\n")


def test_a_page_has_the_programs_of_its_language_alone():
    assert (
        convert_page(PAGE, "qrace-sdk/docs/src/reference/go.md", GO, "2027.2.0")
        == """# Running

In Go:

```go
run()
```

[The gates](https://qrace-org.github.io/qrace/latest/sdk/reference/circuit.html#gates), [the other guide](tutorial.md) and \
[an example](../examples/bell/main.go).

## Errors

None.
"""
    )


def test_of_a_program_in_many_languages_one_is_kept_with_what_introduces_it():
    page = "It is:\n\n```python\na\n```\n\n```swift\nb\n```\n\nDone.\n"
    assert keep_programs(page, "swift") == "It is:\n\n```swift\nb\n```\n\nDone.\n"


def test_the_recorded_dataset_is_where_the_page_says(tmp_path):
    main("swift", str(tmp_path))
    [path] = re.findall(r'let folder = "(.*)"', (tmp_path / "docs/tuner.md").read_text())
    assert (tmp_path / "Examples/data/two_transmons" / path / "dataset.json").is_file()


@pytest.mark.parametrize("language", ["go", "swift"])
def test_what_a_repository_says_stands_without_qrace(language, tmp_path):
    assert main(language, str(tmp_path)) == 0

    texts = {file: file.read_text() for file in tmp_path.rglob("*") if file.suffix in (".md", ".go", ".swift")}
    for file, text in texts.items():
        assert not re.search(r"(?<!/)\b(bindings|crates)/|@version@|@tag@", _drop_source_lines(text)), file
        for target in re.findall(r"\]\((\.[^)#]*|[\w-]+\.md)", text):
            assert _is_there(file.parent / target, tmp_path), f"{file} links to {target}"


def _drop_source_lines(text: str) -> str:
    """Drops what says where a file comes from, and addresses on GitHub."""
    return re.sub(r"<!-- Made from .* -->|\[[^\]]*\]\(https://github.com[^)]*\)|https://github.com\S*", "", text)


def _is_there(file: Path, root: Path) -> bool:
    """Says whether a file is there, or comes with the packages."""
    name = file.resolve().relative_to(root.resolve()).as_posix()
    return file.exists() or name in ("LICENSE", "NOTICE", "sdk", "control", "tuner") or name.startswith("Sources/")
