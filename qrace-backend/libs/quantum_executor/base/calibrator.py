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
"""The calibrator that recalibrates a device, from its own extra of the backend; free of
the control stack, which only the calibrator's module imports"""

import importlib
from abc import ABC, abstractmethod
from dataclasses import dataclass
from os import PathLike
from pathlib import Path
from typing import Generic, Literal, Optional, TypeVar

import toml

from libs.device_parameters import DeviceCalibration

# the calibrator a device recalibrates with; none never recalibrates it
CalibratorName = Literal["rfqontrol-tuner", "none"]
_CALIBRATOR_MODULE = "libs.quantum_executor.rfqontrol.calibrator"


@dataclass(frozen=True)
class CalibrationFiles:
    """The backend's calibration files, which a calibrator reads those of it needs from

    Attributes:
        seed_file: the calibration seed, the calibration the device starts with, beside
            which a calibrator keeps its results of the last recalibration
        device_config: the device's rough parameters, which a recalibration starts from
            where the calibration has none
        spi_config: the SPI rack's DAC of each coupler
        node_config: the calibrator's settings of each node
    """

    seed_file: Path
    device_config: Path
    spi_config: Path
    node_config: Path


# the executor's hardware that a calibrator runs on, which the executor gives it
Hardware = TypeVar("Hardware")


class Calibrator(ABC, Generic[Hardware]):
    """Recalibrates a device on an executor's hardware"""

    @abstractmethod
    def recalibrate(self, hardware: Hardware) -> DeviceCalibration:
        """Recalibrates the device, from the calibration it has and the calibrator's
        results of the last recalibration

        Args:
            hardware: the executor's hardware to run on, which it leaves open

        Returns:
            the new calibration
        """


def get_calibrator(
    name: CalibratorName, files: CalibrationFiles
) -> Optional[Calibrator]:
    """Gets the calibrator of the name, which reads the files it needs

    Args:
        name: the calibrator's name, as the setting calibrator gives it
        files: the backend's calibration files

    Returns:
        the calibrator; none for the name none

    Raises:
        ModuleNotFoundError: the calibrator {name} needs tergite-backend[{name}] ...
        FileNotFoundError: {owner}'s config {file} not found
    """
    if name == "none":
        return None
    try:
        module = importlib.import_module(_CALIBRATOR_MODULE)
    except ModuleNotFoundError as exp:
        raise ModuleNotFoundError(
            f"the calibrator {name} needs tergite-backend[{name}], but {exp.name} "
            f"is not installed; install it, or set BCC_CALIBRATOR to none",
            name=exp.name,
        ) from exp
    return module.create_calibrator(files)


def check_files_exist(owner: str, *files: Path | PathLike[str]) -> None:
    """Checks that the calibration files a calibrator reads exist

    Args:
        owner: whose configs they are, e.g. tergite-tuner
        files: the files

    Raises:
        FileNotFoundError: {owner}'s config {file} not found
    """
    for file in files:
        if not Path(file).exists():
            raise FileNotFoundError(f"{owner}'s config {file} not found")


def save_calibration_seed(calibration: DeviceCalibration, file: Path) -> None:
    """Writes the calibration to the seed file, which the backend config is read with

    Args:
        calibration: the device's calibration
        file: the seed file
    """
    seed = {
        "calibration_config": calibration.to_calibration_config().model_dump(
            mode="json"
        )
    }
    with open(file, "w") as seed_file:
        toml.dump(seed, seed_file)
