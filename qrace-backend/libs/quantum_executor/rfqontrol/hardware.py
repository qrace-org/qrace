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
"""The rfqontrol executor's hardware that its calibrator runs on"""

from dataclasses import dataclass
from pathlib import Path
from typing import Mapping, Optional

from rfqontrol.qblox import HardwareConfig

from libs.device_parameters import BackendConfig


@dataclass(frozen=True)
class CalibrationHardware:
    """The rfqontrol executor's instruments, or its twin's, that a recalibration runs on

    Attributes:
        backend_config: the backend's config, with the calibration the device has now
        hardware_config: the hardware config the executor compiles for
        clusters: each cluster's address, by the name the hardware config gives it
        spi_port: the SPI rack's port, a serial port or socket://HOST:PORT, if there is
            a rack that sets the couplers' currents
        data_dir: the executor's data folder
        timeout: how long, in seconds, a cluster may take to answer, beyond how long its
            program plays; none for the tuner's own
    """

    backend_config: BackendConfig
    hardware_config: HardwareConfig
    clusters: Mapping[str, str]
    spi_port: Optional[str]
    data_dir: Path
    timeout: Optional[float] = None
