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

"""Checks that every language does what capabilities.toml says a component does: that it has the test that shows it.

uv run --project tools tools/check_capabilities.py            checks the tests, and the documentation's list
uv run --project tools tools/check_capabilities.py --write    writes that list again
"""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# The list of capabilities in the documentation, which docs/src/languages.md includes.
PAGE = "docs/src/capabilities.md"

COMPONENT_NAMES = {
    "qrace-sdk": "qrace-sdk: circuits",
    "qrace-control": "qrace-control and qrace-twin: pulses",
    "qrace-tuner": "qrace-tuner: calibration",
    "qrace-cloud": "qrace-cloud: devices shared over the internet",
}

# How each language writes a test: the first group that matches is its name.
TEST_PATTERNS = {
    "cpp": r'^\s*\{"([^"]+)",\s',
    "csharp": r"^\s*public (?:async Task|void) (\w+)\(",
    "dart": r"""^\s*(?:await )?test\(\s*(?:'((?:[^'\\]|\\.)+)'|"([^"]+)")""",
    "go": r"^func Test(\w+)\(",
    "java": r"^\s*(?:public )?void (\w+)\(\)",
    "javascript": r"""^\s*(?:await )?test\((?:'((?:[^'\\]|\\.)+)'|"([^"]+)")""",
    "python": r"^def test_(\w+)\(",
    "r": r'^test\("([^"]+)"',
    "ruby": r"^\s*def test_(\w+)",
    "swift": r'^\s*@Test\("([^"]+)"',
}


def main() -> int:
    """Prints which language lacks the test of what, and fails if any does or if the documentation's list is another."""
    components = tomllib.loads((ROOT / "capabilities.toml").read_text())
    if components.keys() != COMPONENT_NAMES.keys():
        print(f"capabilities.toml has {sorted(components)}, and the documentation {sorted(COMPONENT_NAMES)}")
        return 1
    page = write_page(components)
    if "--write" in sys.argv[1:]:
        (ROOT / PAGE).write_text(page)
    if (ROOT / PAGE).read_text() != page:
        print(f"{PAGE} is out of date: write it again with --write")
        return 1
    problems = check_capabilities(ROOT)
    for problem in problems:
        print(problem)
    print(f"{len(problems)} capabilities without a test in a language")
    return 1 if problems else 0


def check_capabilities(root: Path) -> list[str]:
    """Checks the languages of every component under a folder.

    Args:
        root: The folder of the repository, with capabilities.toml in it.

    Returns:
        What is wrong, a line each.
    """
    components = tomllib.loads((root / "capabilities.toml").read_text())
    problems = []
    if not components:
        problems.append("capabilities.toml lists nothing")
    for component, capabilities in components.items():
        for capability in capabilities:
            for language in capability.get("named", {}).keys() - TEST_PATTERNS.keys():
                problems.append(f"{component}: {language} is no language, of: {capability['does']}")
        for language in TEST_PATTERNS:
            tests = _collect_tests(root, component, language)
            for capability in capabilities:
                name = capability.get("named", {}).get(language, capability["test"])
                if _simplify(name) not in tests:
                    problems.append(f'{component}: {language} has no test "{name}", of: {capability["does"]}')
    return problems


def write_page(components: dict[str, list[dict]]) -> str:
    """Lists what each component does, for the documentation.

    Args:
        components: The capabilities of each component, as capabilities.toml has them.

    Returns:
        The list, in Markdown.
    """
    lines = [
        "<!-- Written by tools/check_capabilities.py from capabilities.toml: do not change it here. -->",
        "",
        "Each of the ten languages does all of the following, and a test in each language shows it.",
    ]
    for component, name in COMPONENT_NAMES.items():
        lines += ["", f"## {name}", ""]
        lines += [f"- {capability['does']}" for capability in components[component]]
    return "\n".join(lines) + "\n"


def _collect_tests(root: Path, component: str, language: str) -> set[str]:
    """Gathers the simplified names of a component's tests in a language."""
    folder = f"{component}/bindings/{language}"
    command = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", folder]
    listed = subprocess.run(command, cwd=root, check=True, capture_output=True, text=True).stdout
    paths = [root / name for name in listed.split("\0") if "test" in name.lower()]
    pattern = re.compile(TEST_PATTERNS[language], re.MULTILINE)
    return {
        _simplify(match[match.lastindex])
        for path in paths
        if path.is_file()
        for match in pattern.finditer(path.read_text(errors="ignore"))
    }


def _simplify(name: str) -> str:
    """Leaves of a name what every language can write: `A_CZ_is_tuned`, `ACZIsTuned` and "a CZ is tuned" are one."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


if __name__ == "__main__":
    sys.exit(main())
