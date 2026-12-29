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

"""The schedules of every operation that the tests of each wrapper build and compare with."""

import os
from pathlib import Path

import pytest
from qrace.control import (
    ReferencePoint,
    Schedule,
    ScheduleBuilder,
    TimingConstraint,
)
from qrace.control.operations import (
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
    ReadClockPhase,
    Reset,
    ResetClockPhase,
    Rxy,
    Rz,
    S,
    SDagger,
    SetClockFrequency,
    SetClockPhase,
    SetClockPhaseByReadings,
    ShiftClockPhase,
    ShiftClockPhaseByReadings,
    SoftSquarePulse,
    SquarePulse,
    SteppedOperation,
    StretchDelay,
    Synchronize,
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

FIXTURES = Path(__file__).resolve().parents[2] / "fixtures"
OVERRIDES = {"amp180": 0.4}


def build_required() -> Schedule:
    """Every operation, with only the arguments it requires."""
    pulse = SquarePulse(amplitude=0.5, duration=2e-8, port="q0:mw")
    port = {"port": "q0:res", "clock": "q0.ro"}
    inner = ScheduleBuilder()
    inner.add(pulse)
    operations = [
        *(gate(qubit="q0") for gate in (X, Y, X90, Y90, Z, Z90, S, SDagger, T, TDagger)),
        H(qubits=["q0"]),
        Reset(qubits=["q0", "q1"]),
        CZ(control="q0", target="q1"),
        CNOT(control="q0", target="q1"),
        Rxy(theta=90, phi=30, qubit="q0"),
        Rz(theta=90, qubit="q0"),
        Measure(qubits=["q0"]),
        ConditionalReset(qubit="q0"),
        IdlePulse(duration=1e-9),
        pulse,
        DRAGPulse(amplitude=0.5, beta=0.1, duration=2e-8, **port),
        GaussPulse(amplitude=0.5, duration=2e-8, port="q0:mw"),
        RampPulse(amplitude=0.5, duration=2e-8, port="q0:mw"),
        SoftSquarePulse(amplitude=0.5, duration=2e-8, port="q0:mw"),
        NumericalPulse(samples=[0, 1j], t_samples=[0, 1e-9], port="q0:mw"),
        VoltageOffset(offset_path_i=0.1, offset_path_q=0.2, port="q0:mw"),
        ShiftClockPhase(phase_shift=90, clock="q0.ro"),
        SetClockPhase(phase=90, clock="q0.ro"),
        ResetClockPhase(clock="q0.ro"),
        SetClockFrequency(clock="q0.ro"),
        ReadClockPhase(clock="q0.ro", reading="a"),
        ShiftClockPhaseByReadings(clock="q0.ro", phase_shift=1, readings={"a": 2}),
        SetClockPhaseByReadings(clock="q0.ro", phase=1, readings={"a": 2}),
        StretchDelay(duration=1e-9, stretches={"a": 2}),
        Synchronize(),
        IQIntegration(acq_label="iq", **port),
        ThresholdedIQIntegration(duration=1e-6, acq_label="thresholded", **port),
        Trace(duration=1e-6, acq_label="trace", **port),
        TriggerCount(duration=1e-6, acq_label="count", **port),
        TriggerCountDistribution(duration=1e-6, acq_label="distribution", **port),
        ThresholdedTriggerCount(duration=1e-6, threshold=2, acq_label="many", **port),
        Timetag(duration=1e-6, port="q0:switch", acq_label="tag"),
        TimetagTrace(duration=1e-6, port="q0:switch", acq_label="tags"),
        MarkerPulse(duration=1e-6, port="q0:switch"),
        Timestamp(port="q0:switch"),
        LoopOperation(body=pulse, repetitions=3),
        LoopOperation(body=SteppedOperation(operation=pulse, step=0.05), repetitions=2),
        ConditionalOperation(body=pulse, feedback_trigger_label="m0"),
    ]
    builder = ScheduleBuilder()
    for operation in [*operations, inner.build()]:
        builder.add(operation)
    return builder.build()


def build_full() -> Schedule:
    """Every operation, with every argument given, none its default."""
    pulse = SquarePulse(
        amplitude=0.1 + 0.2j, duration=2e-8, port="q0:mw", clock="q0.01", phase=45
    )
    # Only the amplitude of a real pulse steps.
    real = SquarePulse(amplitude=0.1, duration=2e-8, port="q0:mw", clock="q0.01", phase=45)
    port = {"port": "q0:res", "clock": "q0.ro"}
    digital = {"port": "q0:switch", "clock": "q0.digital"}
    delays = {"fine_start_delay": 1e-9, "fine_end_delay": 2e-9}
    analog = {"amplitude": 0.7, "duration": 4e-8, "port": "q0:mw", "clock": "q0.01", "phase": 45}
    gates = (X, Y, X90, Y90, Z, Z90, S, SDagger, T, TDagger)
    inner = ScheduleBuilder(name="inner", repetitions=2)
    inner.add(pulse)
    operations = [
        *(gate(qubit="q0", device_overrides=OVERRIDES) for gate in gates),
        H(qubits=["q0"], device_overrides=OVERRIDES),
        Reset(qubits=["q0", "q1"], device_overrides=OVERRIDES),
        CZ(control="q0", target="q1", device_overrides=OVERRIDES),
        CNOT(control="q0", target="q1", device_overrides=OVERRIDES),
        Rxy(theta=90, phi=30, qubit="q0", device_overrides=OVERRIDES),
        Rz(theta=90, qubit="q0", device_overrides=OVERRIDES),
        Measure(
            qubits=["q0", "q1"],
            acq_label="measured",
            acq_protocol="ThresholdedIQIntegration",
            average_segment_repetitions=False,
            feedback_trigger_label="m0",
            device_overrides={"reset_clock_phase": False, "acq_weight_type": "SSB"},
        ),
        ConditionalReset(qubit="q0", acq_label="reset", average_segment_repetitions=False),
        IdlePulse(duration=1e-9),
        pulse,
        DRAGPulse(beta=0.1, sigma=4e-9, **analog),
        GaussPulse(sigma=4e-9, **analog),
        RampPulse(**analog),
        SoftSquarePulse(**analog),
        NumericalPulse(
            samples=[0, 1j],
            t_samples=[0, 1e-9],
            port="q0:mw",
            clock="q0.01",
            amplitude=0.7,
            interpolation=Interpolation.CUBIC,
            phase=45,
        ),
        VoltageOffset(offset_path_i=0.1, offset_path_q=0.2, port="q0:mw", clock="q0.01"),
        ShiftClockPhase(phase_shift=90, clock="q0.ro"),
        SetClockPhase(phase=90, clock="q0.ro"),
        ResetClockPhase(clock="q0.ro"),
        SetClockFrequency(clock="q0.ro", frequency=7e9),
        ReadClockPhase(clock="q0.ro", reading="a"),
        ShiftClockPhaseByReadings(clock="q0.ro", phase_shift=1, readings={"a": 2, "b": 3}),
        SetClockPhaseByReadings(clock="q0.ro", phase=1, readings={"a": 2, "b": 3}),
        StretchDelay(duration=1e-9, stretches={"a": 2, "b": 3}),
        Synchronize(),
        IQIntegration(
            duration=1e-6,
            acq_label="iq",
            weights_a=[0.5, 1.0],
            weights_b=[0.25, 0.75],
            average_segment_repetitions=False,
            **port,
        ),
        ThresholdedIQIntegration(
            duration=1e-6,
            acq_label="thresholded",
            acq_rotation=30,
            acq_threshold=0.5,
            average_segment_repetitions=False,
            feedback_trigger_label="m1",
            **port,
        ),
        Trace(duration=1e-6, acq_label="trace", **port),
        TriggerCount(
            duration=1e-6,
            acq_label="count",
            average_segment_repetitions=False,
            **port,
            **delays,
        ),
        TriggerCountDistribution(duration=1e-6, acq_label="distribution", **port, **delays),
        ThresholdedTriggerCount(
            duration=1e-6,
            threshold=2,
            feedback_trigger_condition=TriggerCondition.LESS_THAN,
            acq_label="many",
            average_segment_repetitions=False,
            feedback_trigger_label="m2",
            **port,
        ),
        Timetag(
            duration=1e-6,
            acq_label="tag",
            average_segment_repetitions=False,
            time_source=TimeSource.LAST,
            time_ref=TimeRef.PORT,
            time_ref_port="q1:switch",
            **digital,
            **delays,
        ),
        TimetagTrace(
            duration=1e-6,
            acq_label="tags",
            time_ref=TimeRef.PORT,
            time_ref_port="q1:switch",
            **digital,
            **delays,
        ),
        MarkerPulse(duration=1e-6, **digital, **delays),
        Timestamp(**digital),
        LoopOperation(body=pulse, repetitions=3, strategy=LoopStrategy.UNROLLED),
        LoopOperation(body=SteppedOperation(operation=real, step=0.05), repetitions=2),
        ConditionalOperation(
            body=pulse,
            feedback_trigger_label="m0",
            other_feedback_trigger_labels=["m1"],
            feedback_trigger_operator=TriggerOperator.AND,
        ),
    ]
    builder = ScheduleBuilder(
        name="every operation",
        repetitions=2,
        clocks={"q0.01": 5.1e9, "q0.ro": 7e9},
        duration=1e-3,
    )
    builder.add(pulse, label="first")
    builder.add(
        pulse,
        label="second",
        rel_time=1e-7,
        ref_op="first",
        ref_pt=ReferencePoint.START,
        ref_pt_new=ReferencePoint.CENTER,
    )
    builder.add(
        pulse,
        timing_constraints=[
            TimingConstraint(
                rel_time=2e-7,
                ref_schedulable="first",
                ref_pt=ReferencePoint.CENTER,
                ref_pt_new=ReferencePoint.END,
            )
        ],
    )
    for operation in [*operations, inner.build()]:
        builder.add(operation)
    return builder.build()


@pytest.mark.parametrize(
    "name, build", [("operations_required", build_required), ("operations_full", build_full)]
)
def test_a_schedule_of_every_operation_is_the_one_in_the_fixture(name, build):
    path = FIXTURES / f"{name}.json"
    schedule = build()
    if os.environ.get("QRACE_CONTROL_UPDATE_FIXTURES"):
        path.write_text(schedule.to_json() + "\n")

    assert Schedule.from_file(path).to_json() == schedule.to_json()
