# This code is part of Tergite
#
# (C) Axel Andersson (2022)
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Refactored by Martin Ahindura (2024)
# Refactored by Chalmers Next Labs 2025, 2026

import logging
import logging.handlers
from os.path import abspath, join
from pathlib import Path

from .folders import locate_experiment_container


class ExperimentLogger:
    """Logs an experiment's messages to its folder"""

    def __init__(
        self,
        tuid: str,
        /,
        *,
        datadir: Path,
        formatter=logging.Formatter("%(asctime)s ▪ %(levelname)s ▪ %(message)s"),
    ):
        """Initialize the ExperimentLogger for the ongoing experiment, in the experiment's
        folder in datadir"""
        self.tuid = tuid
        self.formatter = formatter
        self.folder = abspath(locate_experiment_container(self.tuid, datadir=datadir))
        self.logger = self.get_file_logger(__name__, self.folder, self.formatter)
        self.logger.propagate = False

    def warning(self, message, /, **kwargs):
        """Log a message at the warning level.

        Args:
            message: the message to log
            **kwargs: passed on to logging.Logger.warning
        """
        self.logger.warning(message, **kwargs)

    def error(self, message, /, **kwargs):
        """Log a message at the error level.

        Args:
            message: the message to log
            **kwargs: passed on to logging.Logger.error
        """
        self.logger.error(message, **kwargs)

    def info(self, message, /, **kwargs):
        """Log a message at the info level.

        Args:
            message: the message to log
            **kwargs: passed on to logging.Logger.info
        """
        self.logger.info(message, **kwargs)

    @staticmethod
    def get_file_logger(
        module_name: str, output_folder: str, formatter: logging.Formatter, /
    ) -> logging.Logger:
        """Gets the logger of the module name, which logs to log.txt in the experiment's
        output folder alone, with the formatter

        Args:
            module_name: the name of the logger
            output_folder: the experiment's folder, where log.txt is written
            formatter: the formatter of the log records

        Returns:
            the logger, with its previous handlers replaced
        """
        logger = logging.getLogger(module_name)
        logger.setLevel(logging.INFO)
        file_handler = logging.FileHandler(
            join(output_folder, "log.txt"), encoding="utf-8"
        )
        file_handler.setFormatter(formatter)

        if logger.hasHandlers():
            logger.handlers.clear()

        logger.addHandler(file_handler)
        return logger
