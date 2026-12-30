# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Tests that the example config, which the Quick Start and the packages copy, is valid"""

from pathlib import Path

from utils.config import AppConfig

_EXAMPLE_CONFIG_FILE = Path(__file__).parents[1] / "mss-config.example.toml"


def test_example_config_parses():
    config = AppConfig.parse_toml(_EXAMPLE_CONFIG_FILE)
    assert config.export is None
