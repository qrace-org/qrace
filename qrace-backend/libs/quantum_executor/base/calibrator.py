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
"""The calibrators that recalibrate a device, each on the executors whose hardware it
runs on, and each from its own extra of the backend; free of any control stack"""

import importlib
from abc import ABC, abstractmethod
from dataclasses import dataclass
from os import PathLike
from pathlib import Path
from typing import Any, Generic, Literal, Mapping, Optional, Tuple, TypeVar

import toml

from libs.device_parameters import DeviceCalibration

# the calibrator a device recalibrates with; none never recalibrates it
CalibratorName = Literal["tuner", "bragi", "rfqontrol-tuner", "none"]


@dataclass(frozen=True)
class _Entry:
    """Where a calibrator is, and what it needs

    Attributes:
        module: its module, whose create_calibrator makes it
        extra: the extra of the backend that installs what the module imports
        executors: the types of the executors whose hardware it runs on
    """

    module: str
    extra: str
    executors: Tuple[str, ...]


_CALIBRATORS = {
    "tuner": _Entry(
        "libs.quantum_executor.quantify.calibrators.tuner", "tuner", ("quantify",)
    ),
    "bragi": _Entry(
        "libs.quantum_executor.quantify.calibrators.bragi", "bragi", ("quantify",)
    ),
    "rfqontrol-tuner": _Entry(
        "libs.quantum_executor.rfqontrol.calibrator", "rfqontrol-tuner", ("rfqontrol",)
    ),
}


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


# the hardware of an executor that a calibrator runs on, which the executor gives it
Hardware = TypeVar("Hardware")


class Calibrator(ABC, Generic[Hardware]):
    """Recalibrates a device on the hardware of the executors it runs on"""

    @abstractmethod
    def recalibrate(self, hardware: Hardware) -> DeviceCalibration:
        """Recalibrates the device, from the calibration it has and the calibrator's
        results of the last recalibration

        Args:
            hardware: the executor's hardware to run on, which it leaves open

        Returns:
            the new calibration
        """

    def get_rough_parameters(self, name: str, is_coupler: bool) -> Mapping[str, Any]:
        """Gets the rough parameters of an element of the device, which it takes before
        the calibration, as the calibrator starts from them where the calibration has none

        Args:
            name: the element's name, e.g. q12 or q12_q13
            is_coupler: whether it is a coupler's edge

        Returns:
            its parameters, each {submodule}.{parameter}; none by default
        """
        return {}


def get_calibrator(
    name: CalibratorName, files: CalibrationFiles, executor_type: str
) -> Optional[Calibrator]:
    """Gets the calibrator of the name, which reads the files it needs, for an executor

    Args:
        name: the calibrator's name, as the setting calibrator gives it
        files: the backend's calibration files
        executor_type: the type of the executor it is to run on, as the setting
            executor_type gives it

    Returns:
        the calibrator; none for the name none

    Raises:
        ValueError: the calibrator {name} runs on the {executors} executor, not ...
        ModuleNotFoundError: the calibrator {name} needs tergite-backend[{extra}] ...
        FileNotFoundError: {owner}'s config {file} not found
    """
    if name == "none":
        return None
    entry = _CALIBRATORS[name]
    if executor_type not in entry.executors:
        raise ValueError(
            f"the calibrator {name} runs on the {' or '.join(entry.executors)} "
            f"executor, not {executor_type}; set BCC_CALIBRATOR to one that runs on "
            f"{executor_type}, or to none"
        )
    try:
        module = importlib.import_module(entry.module)
    except ModuleNotFoundError as exp:
        raise ModuleNotFoundError(
            f"the calibrator {name} needs tergite-backend[{entry.extra}], but {exp.name} "
            f"is not installed; install it, or set BCC_CALIBRATOR to another calibrator",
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
