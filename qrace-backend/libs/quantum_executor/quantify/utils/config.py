# This code is part of Tergite
#
# (C) Chalmers Next Labs (2025, 2026)
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

import json
import logging
from os import PathLike
from typing import Union

from qblox_scheduler.backends.qblox_backend import QbloxHardwareCompilationConfig

# the instruments' models, which the quantify executor and its calibrators take from here
from libs.quantum_executor.utils.instruments import (  # noqa: F401
    ALLOWED_MODULE_TYPES,
    ALLOWED_TOP_LEVEL_INSTRUMENTS,
    CLUSTER_INSTRUMENT_TYPE,
    CLUSTER_NAME_REGEX,
    SPI_RACK_INSTRUMENT_TYPE,
    InstrumentConfig,
    ModuleConfig,
    QuantifyMetadata,
)

# the quantify config's config_type, which quantify-scheduler took as the class's import path
QBLOX_CONFIG_TYPE = QbloxHardwareCompilationConfig.__name__


def load_quantify_config(
    file_path: Union[PathLike, str],
) -> QbloxHardwareCompilationConfig:
    """Loads the quantify config json file to QbloxHardwareCompilationConfig; a config_type
    of quantify-scheduler's, the class's import path, is taken as qblox-scheduler's bare
    class name, with a warning

    Args:
        file_path: path to the quantify config json file

    Returns:
        the QbloxHardwareCompilationConfig got from the quantify json file
    """
    with open(file_path) as file:
        config = json.load(file)

    config_type = str(config.get("config_type", ""))
    if config_type.endswith(f".{QBLOX_CONFIG_TYPE}"):
        logging.warning(
            f"the quantify config's config_type {config_type!r} is deprecated; "
            f"use {QBLOX_CONFIG_TYPE!r}"
        )
        config["config_type"] = QBLOX_CONFIG_TYPE
    return QbloxHardwareCompilationConfig.model_validate(config)
