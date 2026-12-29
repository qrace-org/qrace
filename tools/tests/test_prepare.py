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
"""Tests of what prepares the documentation's pages."""

import pytest

from prepare import ROOT, SOURCES, prepare_page

PAGES = {
    ROOT / "ROADMAP.md": "roadmap.md",
    ROOT / "qrace-control/docs/src/design.md": "control/design.md",
    SOURCES / "how-it-works.md": "how-it-works.md",
}


@pytest.mark.parametrize(
    ("source", "place", "written", "expected"),
    [
        ("ROADMAP.md", "roadmap.md", "./qrace-control/docs/src/design.md#scope", "control/design.md#scope"),
        ("qrace-control/docs/src/design.md", "control/design.md", "../../../ROADMAP.md", "../roadmap.md"),
        ("ROADMAP.md", "roadmap.md", "./LICENSE", "https://github.com/qrace-org/qrace/blob/main/LICENSE"),
        ("ROADMAP.md", "roadmap.md", "tools", "https://github.com/qrace-org/qrace/tree/main/tools"),
        ("ROADMAP.md", "roadmap.md", "https://openqasm.com", "https://openqasm.com"),
        ("ROADMAP.md", "roadmap.md", "#later", "#later"),
        ("ROADMAP.md", "roadmap.md", "missing.md", "missing.md"),
    ],
)
def test_a_link_leads_to_a_page_or_to_the_repository(source, place, written, expected):
    page = prepare_page(f"See [this]({written}).", ROOT / source, place, PAGES)
    assert page == f"See [this]({expected})."


def test_code_is_left_as_it_is():
    code = "```c\ncall[0](LICENSE);\n```"
    assert prepare_page(code, ROOT / "ROADMAP.md", "roadmap.md", PAGES) == code


def test_a_drawing_is_put_into_its_page():
    page = prepare_page("![The parts](drawings/system.svg)", SOURCES / "how-it-works.md", "how-it-works.md", PAGES)
    assert page.strip().startswith('<svg class="drawing"')
    assert "\n\n" not in page.strip()
