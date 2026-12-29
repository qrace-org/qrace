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

"""The operations of a schedule: gates, pulse-level operations and control flow.

Each is a frozen class made by keyword, with the fields and the names of qblox-scheduler's, and is
checked by Rust when it is made: a value of the wrong type or an unknown keyword is a `TypeError`,
and a value Rust refuses a `ControlError` of the kind `INVALID_INPUT`. Durations are seconds,
angles and phases degrees, frequencies hertz, and amplitudes fractions of the output's full scale.
A `control.ScheduleBuilder` places them in a schedule::

    from qrace.control import ReferencePoint, ScheduleBuilder
    from qrace.control.operations import X90, Measure, Reset

    builder = ScheduleBuilder(name="ramsey", repetitions=1024)
    builder.add(Reset(qubits=["q0"]))
    builder.add(X90(qubit="q0"), label="first")
    builder.add(X90(qubit="q0"), ref_op="first", ref_pt=ReferencePoint.END, rel_time=200e-9)
    builder.add(Measure(qubits=["q0"]))
    schedule = builder.build()

A `control.Schedule` is an operation too, done as one, and so is a `LoopOperation` or a
`ConditionalOperation` of another operation.
"""

from qrace.control._native import (
    CNOT,
    CZ,
    ConditionalOperation,
    ConditionalReset,
    DRAGPulse,
    GaussPulse,
    H,
    IdlePulse,
    Interpolation,
    IQIntegration,
    LoopOperation,
    LoopStrategy,
    MarkerPulse,
    Measure,
    NumericalPulse,
    RampPulse,
    Reset,
    ResetClockPhase,
    ReadClockPhase,
    SetClockPhaseByReadings,
    ShiftClockPhaseByReadings,
    StretchDelay,
    Synchronize,
    Rxy,
    Rz,
    S,
    SDagger,
    SetClockFrequency,
    SetClockPhase,
    ShiftClockPhase,
    SoftSquarePulse,
    SquarePulse,
    SteppedOperation,
    T,
    TDagger,
    ThresholdedIQIntegration,
    ThresholdedTriggerCount,
    TimeRef,
    TimeSource,
    Timestamp,
    Timetag,
    TimetagTrace,
    Trace,
    TriggerCondition,
    TriggerCount,
    TriggerCountDistribution,
    TriggerOperator,
    VoltageOffset,
    X,
    X90,
    Y,
    Y90,
    Z,
    Z90,
)

__all__ = [
    "CNOT",
    "CZ",
    "ConditionalOperation",
    "ConditionalReset",
    "DRAGPulse",
    "GaussPulse",
    "H",
    "IQIntegration",
    "IdlePulse",
    "Interpolation",
    "LoopOperation",
    "LoopStrategy",
    "MarkerPulse",
    "Measure",
    "NumericalPulse",
    "RampPulse",
    "Reset",
    "ResetClockPhase",
    "ReadClockPhase",
    "SetClockPhaseByReadings",
    "ShiftClockPhaseByReadings",
    "StretchDelay",
    "Synchronize",
    "Rxy",
    "Rz",
    "S",
    "SDagger",
    "SetClockFrequency",
    "SetClockPhase",
    "ShiftClockPhase",
    "SoftSquarePulse",
    "SquarePulse",
    "SteppedOperation",
    "T",
    "TDagger",
    "ThresholdedIQIntegration",
    "ThresholdedTriggerCount",
    "TimeRef",
    "TimeSource",
    "Timestamp",
    "Timetag",
    "TimetagTrace",
    "Trace",
    "TriggerCondition",
    "TriggerCount",
    "TriggerCountDistribution",
    "TriggerOperator",
    "VoltageOffset",
    "X",
    "X90",
    "Y",
    "Y90",
    "Z",
    "Z90",
]
