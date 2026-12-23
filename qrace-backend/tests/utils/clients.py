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
"""Fixtures of the REST API's test clients, one per device"""

import importlib
from pathlib import Path
from typing import (
    Any,
    Generator,
)

import pytest
import toml
from fastapi.testclient import TestClient
from sqlalchemy import create_engine
from sqlmodel import SQLModel

from tests.utils.api import get_test_client
from tests.utils.calibrators import use_fake_calibrator
from tests.utils.env import (
    TEST_BACKEND_SETTINGS_FILE,
    TEST_BOOKING_DB_URL,
    TEST_DEFAULT_PREFIX,
    TEST_DEFAULT_PREFIX_SIM_1Q,
    TEST_DEFAULT_PREFIX_SIM_2Q,
    TEST_SIM_1Q_SEED_FILE,
    TEST_SIM_2Q_SEED_FILE,
    TEST_SIMQ1_BACKEND_SETTINGS_FILE,
    TEST_SIMQ2_BACKEND_SETTINGS_FILE,
    TEST_SYSTEM_SEED_FILE,
)
from tests.utils.executors.durations import use_test_durations


@pytest.fixture
def system_seed_file(tmp_path) -> Generator[str, Any, None]:
    """Returns a path to a temporary copy of the system device's calibration seed file"""
    contents = {}
    with open(TEST_SYSTEM_SEED_FILE, "r") as file:
        contents = toml.load(file)

    new_seed_file = tmp_path / "dummy_calibration.seed.toml"
    with open(new_seed_file, "w") as file:
        toml.dump(contents, file)

    yield str(new_seed_file)

    new_seed_file.unlink(missing_ok=True)


@pytest.fixture
def system_rest_client(
    mocker, mock_mss, system_seed_file, monkeypatch
) -> Generator[TestClient, Any, None]:
    """A test client of the system_test device, which recalibrates with a fake calibrator"""
    monkeypatch.setenv("BCC_DEFAULT_PREFIX", TEST_DEFAULT_PREFIX)
    monkeypatch.setenv("BCC_BACKEND_SETTINGS", TEST_BACKEND_SETTINGS_FILE)
    monkeypatch.setenv("BCC_CALIBRATION_SEED", system_seed_file)
    use_test_durations(mocker)
    use_fake_calibrator(mocker)
    import settings

    importlib.reload(settings)
    import api

    yield get_test_client(api.app)
    _clear_test_db(TEST_BOOKING_DB_URL)


@pytest.fixture
def sim_1q_seed_file() -> Path:
    """The calibration seed of the simulated 1-qubit device, which a test module may
    override, e.g. with a copy for its recalibrations to write to"""
    return Path(TEST_SIM_1Q_SEED_FILE)


@pytest.fixture
def sim_1q_rest_client(
    request, mocker, mock_mss, monkeypatch, sim_1q_seed_file
) -> Generator[TestClient, Any, None]:
    """A test client of the simulated 1-qubit device"""
    monkeypatch.setenv("BCC_DEFAULT_PREFIX", TEST_DEFAULT_PREFIX_SIM_1Q)
    monkeypatch.setenv("BCC_BACKEND_SETTINGS", TEST_SIMQ1_BACKEND_SETTINGS_FILE)
    monkeypatch.setenv("BCC_CALIBRATION_SEED", f"{sim_1q_seed_file}")
    # recalibrated only by the tests that set a calibrator
    monkeypatch.setenv("BCC_CALIBRATOR", "none")
    use_test_durations(mocker)
    import settings

    importlib.reload(settings)
    import api

    yield get_test_client(api.app)
    _clear_test_db(TEST_BOOKING_DB_URL)


@pytest.fixture
def sim_2q_rest_client(
    request, mocker, mock_mss, monkeypatch
) -> Generator[TestClient, Any, None]:
    """A test client of the simulated 2-qubit device"""
    monkeypatch.setenv("BCC_DEFAULT_PREFIX", TEST_DEFAULT_PREFIX_SIM_2Q)
    monkeypatch.setenv("BCC_BACKEND_SETTINGS", TEST_SIMQ2_BACKEND_SETTINGS_FILE)
    monkeypatch.setenv("BCC_CALIBRATION_SEED", TEST_SIM_2Q_SEED_FILE)
    # recalibrated only by the tests that set a calibrator
    monkeypatch.setenv("BCC_CALIBRATOR", "none")
    use_test_durations(mocker)
    import settings

    importlib.reload(settings)
    import api

    yield get_test_client(api.app)
    _clear_test_db(TEST_BOOKING_DB_URL)


def _clear_test_db(url: str = TEST_BOOKING_DB_URL):
    """Clears the test database

    Args:
        url: the database URL for the database
    """
    db = create_engine(url)
    SQLModel.metadata.drop_all(db)
    with db.begin() as connection:
        connection.exec_driver_sql("DROP TABLE IF EXISTS alembic_version")
