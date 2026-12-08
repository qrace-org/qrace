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
"""Tests of the `mss` command line"""

import sys
from unittest.mock import MagicMock

import main
import settings


def test_serve_without_port_uses_config_mss_port(monkeypatch):
    serve = MagicMock()
    monkeypatch.setattr(main, "_serve", serve)
    monkeypatch.setattr(sys, "argv", ["mss", "serve"])

    main.main()

    assert serve.call_args.args[1] == settings.CONFIG.mss_port


def test_serve_with_port_uses_it(monkeypatch):
    serve = MagicMock()
    monkeypatch.setattr(main, "_serve", serve)
    monkeypatch.setattr(sys, "argv", ["mss", "serve", "--port", "9123"])

    main.main()

    assert serve.call_args.args[1] == 9123
