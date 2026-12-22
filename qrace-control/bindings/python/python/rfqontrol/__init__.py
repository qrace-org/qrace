# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Turns OpenQASM 3 programs into instructions for radio frequency controllers, and runs them.

`compile` takes a program, a device configuration and a hardware configuration
to instructions for a Qblox cluster, which a `rfqontrol.qblox.Cluster` runs. Each stage is a
function of its own: `parse`, `convert_to_schedule`, `compile_to_device` and
`rfqontrol.qblox.compile`. A device configuration and a schedule are types of their own,
`DeviceConfig` and `Schedule`, made by reading a dict, JSON, YAML or a file, and refused where they
are read if they are not what they say.
"""

from rfqontrol._native import (
    DeviceConfig,
    ErrorKind,
    RfqontrolError,
    Schedule,
    compile_to_device,
    convert_to_schedule,
    parse,
)
from rfqontrol._native import compile_program as compile

__all__ = [
    "DeviceConfig",
    "ErrorKind",
    "RfqontrolError",
    "Schedule",
    "compile",
    "compile_to_device",
    "convert_to_schedule",
    "parse",
]
