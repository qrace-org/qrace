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

"""Turns OpenQASM 3 programs into instructions for radio frequency controllers, and runs them.

`compile` takes a program, a device configuration and a hardware configuration to instructions
for a Qblox cluster, which a `qrace.control.qblox.Cluster` runs. Each stage is a function of its own:
`convert_to_schedule`, `compile_to_device` and `qrace.control.qblox.compile`.

A schedule is also built in code: a `ScheduleBuilder` places the operations of
`qrace.control.operations`, each against another, and builds a `Schedule`.

Every type here is qrace-control's own Rust type. What is made or read is checked there, so a value
of the wrong type or an unknown keyword is a `TypeError`, and a value out of range, or anything
wrong in what is read, is a `ControlError` of the kind `INVALID_INPUT`.
"""

from qrace.control._native import (
    DeviceConfig,
    ErrorKind,
    OutputResult,
    inspect_program,
    ExternSummary,
    CalibrationSummary,
    RegisterSummary,
    ProgramSummary,
    CalibrationBlock,
    OutputType,
    ReferencePoint,
    ControlError,
    Schedule,
    ScheduleBuilder,
    SchedulingStrategy,
    TimingConstraint,
    compile_to_device,
    compute_outputs,
    convert_to_schedule,
)
from qrace.control._native import compile_program as compile

__all__ = [
    "DeviceConfig",
    "ErrorKind",
    "OutputResult",
    "inspect_program",
    "ExternSummary",
    "CalibrationSummary",
    "RegisterSummary",
    "ProgramSummary",
    "CalibrationBlock",
    "OutputType",
    "ReferencePoint",
    "ControlError",
    "Schedule",
    "ScheduleBuilder",
    "SchedulingStrategy",
    "TimingConstraint",
    "compile",
    "compile_to_device",
    "compute_outputs",
    "convert_to_schedule",
]
