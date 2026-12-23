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
"""A calibrator that finds a fixed calibration at once, for tests of what the backend
does with a recalibration's results"""

from pytest_mock import MockerFixture

from libs.device_parameters import BackendConfig, DeviceCalibration
from libs.quantum_executor.base.calibrator import Calibrator
from tests.utils.env import TEST_BACKEND_SETTINGS_FILE
from tests.utils.fixtures import get_fixture_path


class FakeCalibrator(Calibrator):
    """Finds the calibration of expected_recalibration.seed.toml"""

    def recalibrate(self, hardware) -> DeviceCalibration:
        """Gets the calibration of expected_recalibration.seed.toml

        Args:
            hardware: the executor's hardware, which it does not run on

        Returns:
            the calibration
        """
        config = BackendConfig.from_toml(
            TEST_BACKEND_SETTINGS_FILE,
            seed_file=get_fixture_path("expected_recalibration.seed.toml"),
        )
        return DeviceCalibration.from_config(config)


def use_fake_calibrator(mocker: MockerFixture) -> None:
    """Makes the executors built from now on recalibrate with a FakeCalibrator

    Args:
        mocker: the mocker that patches the executor
    """
    mocker.patch(
        "libs.quantum_executor.rfqontrol.executor.get_calibrator",
        return_value=FakeCalibrator(),
    )
