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
"""The quantify executor's hardware that its calibrators run on, tergite-tuner's and
bragi-quantum's, each from its own extra of the backend"""

from dataclasses import dataclass
from pathlib import Path
from typing import Optional

from qblox_scheduler.backends.qblox_backend import QbloxHardwareCompilationConfig
from qblox_scheduler.device_under_test.quantum_device import QuantumDevice
from qblox_scheduler.instrument_coordinator import InstrumentCoordinator
from tergite_twin import TergiteTwin

from libs.device_parameters import BackendConfig
from libs.quantum_executor.base.calibrator import Calibrator
from libs.quantum_executor.quantify.device import DeviceElements
from libs.quantum_executor.quantify.utils.config import (
    InstrumentConfig,
    QuantifyMetadata,
)


@dataclass(frozen=True)
class CalibrationHardware:
    """The quantify executor's own instruments that a recalibration runs on, which the
    calibrator uses as they are and leaves open

    Attributes:
        backend_config: the backend's config, with the calibration the device has now
        coordinator: the coordinator of the executor's clusters
        cluster_name: the name of the one cluster that the recalibration runs through
        cluster_config: that cluster's entry in the quantify metadata
        metadata: the quantify metadata, which lists the SPI rack, if any
        hardware_config: the hardware compilation config of the clusters
        quantum_device: the quantum device the executor compiles jobs against, whose
            transmons and edges, of the calibrator's classes, the calibrator calibrates
        data_dir: the executor's data folder
        twin: the twin of the simulated chip and its cluster, if the device is simulated
    """

    backend_config: BackendConfig
    coordinator: InstrumentCoordinator
    cluster_name: str
    cluster_config: InstrumentConfig
    metadata: QuantifyMetadata
    hardware_config: QbloxHardwareCompilationConfig
    quantum_device: QuantumDevice
    data_dir: Path
    twin: Optional[TergiteTwin]


class QuantifyCalibrator(Calibrator[CalibrationHardware]):
    """Recalibrates a device on the quantify executor's own instruments"""

    # the classes of the transmons and edges of the device that it calibrates in place
    elements: DeviceElements
