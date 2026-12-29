# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Makes the typed configurations and schedules of the tests from the dicts and texts they write."""

import json
from typing import Any

from qrace.control import DeviceConfig, Schedule
from qrace.control.qblox import HardwareConfig, TimedSchedule


def as_device(value: Any) -> DeviceConfig:
    if isinstance(value, dict):
        return DeviceConfig.from_dict(value)
    if value.lstrip().startswith("{"):
        return DeviceConfig.from_json(value)
    return DeviceConfig.from_yaml(value)


def as_hardware(value: Any) -> HardwareConfig:
    if isinstance(value, dict):
        return HardwareConfig.from_dict(value)
    if value.lstrip().startswith("{"):
        return HardwareConfig.from_json(value)
    return HardwareConfig.from_yaml(value)


def as_schedule(value: Any) -> Schedule:
    return Schedule.from_dict(value) if isinstance(value, dict) else Schedule.from_json(value)


def as_timed(value: Any) -> TimedSchedule:
    return TimedSchedule.from_dict(value) if isinstance(value, dict) else TimedSchedule.from_json(value)


def dumps(value: Any) -> str:
    return json.dumps(value)
