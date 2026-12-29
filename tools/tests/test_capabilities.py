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

"""Tests of the check that every language does what a component does."""

from check_capabilities import TEST_PATTERNS, check_capabilities, write_page
from tests.utils.repository import write_files

# A test of the same name, as each language writes it.
TESTS = {
    "cpp": '        {"a CZ is tuned", [] {',
    "csharp": "    public void A_CZ_is_tuned()",
    "dart": "  test('A CZ is tuned', () async {",
    "go": "func TestACZIsTuned(t *testing.T) {",
    "java": "    void a_cz_is_tuned() {",
    "javascript": "test('a CZ is tuned', async () => {",
    "python": "def test_a_cz_is_tuned(twin) -> None:",
    "r": 'test("A CZ is tuned", {',
    "ruby": "  def test_a_cz_is_tuned",
    "swift": '    @Test("A CZ is tuned")',
}

CAPABILITY = '[[qrace-tuner]]\ndoes = "Tune a CZ"\ntest = "a CZ is tuned"\n'


def _write_repository(root, capabilities, tests):
    """Writes a repository of a list of capabilities and one test file in each of some languages."""
    files = {f"qrace-tuner/bindings/{language}/test.x": text for language, text in tests.items()}
    write_files(root, {"capabilities.toml": capabilities, **files})


def test_a_test_of_the_same_name_is_found_in_every_language(tmp_path):
    _write_repository(tmp_path, CAPABILITY, TESTS)
    assert set(TESTS) == set(TEST_PATTERNS)
    assert check_capabilities(tmp_path) == []


def test_a_language_without_the_test_is_said(tmp_path):
    _write_repository(tmp_path, CAPABILITY, TESTS | {"ruby": "  def test_a_qubit_is_tuned"})
    assert check_capabilities(tmp_path) == ['qrace-tuner: ruby has no test "a CZ is tuned", of: Tune a CZ']


def test_a_language_may_name_the_test_otherwise(tmp_path):
    named = CAPABILITY + 'named = { ruby = "a gate is tuned" }\n'
    _write_repository(tmp_path, named, TESTS | {"ruby": "  def test_a_gate_is_tuned"})
    assert check_capabilities(tmp_path) == []


def test_a_name_in_a_file_that_is_no_test_does_not_count(tmp_path):
    _write_repository(tmp_path, CAPABILITY, {language: text for language, text in TESTS.items() if language != "go"})
    write_files(tmp_path, {"qrace-tuner/bindings/go/session.go": TESTS["go"]})
    assert check_capabilities(tmp_path) == ['qrace-tuner: go has no test "a CZ is tuned", of: Tune a CZ']


def test_a_test_that_is_commented_out_does_not_count(tmp_path):
    _write_repository(tmp_path, CAPABILITY, {language: f"// {text.strip()}" for language, text in TESTS.items()})
    assert len(check_capabilities(tmp_path)) == len(TESTS)


def test_a_language_that_is_none_is_said(tmp_path):
    _write_repository(tmp_path, CAPABILITY + 'named = { pyton = "a CZ is tuned" }\n', TESTS)
    assert check_capabilities(tmp_path) == ["qrace-tuner: pyton is no language, of: Tune a CZ"]


def test_an_empty_list_is_said(tmp_path):
    _write_repository(tmp_path, "", TESTS)
    assert check_capabilities(tmp_path) == ["capabilities.toml lists nothing"]


def test_the_documentation_lists_what_each_component_does():
    components = {name: [{"does": f"Use {name}"}] for name in ("qrace-control", "qrace-sdk", "qrace-tuner")}
    page = write_page(components)
    assert "## qrace-tuner: calibration\n\n- Use qrace-tuner\n" in page
