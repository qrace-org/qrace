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

import copy
import json
import math
import pickle
from pathlib import Path

import pytest
from helpers import as_device
from rfqontrol import (
    ErrorKind,
    ReferencePoint,
    RfqontrolError,
    Schedule,
    ScheduleBuilder,
    TimingConstraint,
    compile_to_device,
)
from rfqontrol.operations import (
    CZ,
    ConditionalOperation,
    DRAGPulse,
    H,
    IdlePulse,
    Interpolation,
    LoopOperation,
    LoopStrategy,
    Measure,
    NumericalPulse,
    Reset,
    Rxy,
    Rz,
    SetClockPhase,
    ReadClockPhase,
    SetClockPhaseByReadings,
    ShiftClockPhaseByReadings,
    StretchDelay,
    Synchronize,
    SquarePulse,
    SteppedOperation,
    ThresholdedIQIntegration,
    Timetag,
    TimeRef,
    TriggerOperator,
    X,
    X90,
)

DATA = Path(__file__).resolve().parents[3] / "crates/interface/rust/examples/data"
GATES = json.loads((DATA / "gates.json").read_text())
DEVICE_YAML = (DATA / "device_config.yaml").read_text()


def assert_invalid(error: pytest.ExceptionInfo[RfqontrolError], *parts: str) -> None:
    assert error.value.kind is ErrorKind.INVALID_INPUT
    for part in parts:
        assert part in str(error.value)


def test_an_operation_is_made_by_keyword_with_the_defaults_of_qblox_scheduler():
    pulse = SquarePulse(amplitude=0.5, duration=20e-9, port="q0:mw")

    assert pulse.amplitude == 0.5 + 0j
    assert pulse.clock == "cl0.baseband"
    assert pulse.phase == 0.0
    assert pulse.to_dict() == {
        "amplitude": 0.5 + 0j,
        "duration": 20e-9,
        "port": "q0:mw",
        "clock": "cl0.baseband",
        "phase": 0.0,
    }
    assert Timetag(duration=1e-6, port="q0:switch", acq_label="t").clock == "digital"
    assert NumericalPulse(samples=[0, 1j], t_samples=[0, 1e-9], port="p").interpolation is (
        Interpolation.LINEAR
    )


def test_an_operation_is_frozen_comparable_and_pickled():
    gate = Rxy(theta=90, phi=0, qubit="q0", device_overrides={"amp180": 0.4})

    assert gate == Rxy(theta=90.0, phi=0.0, qubit="q0", device_overrides={"amp180": 0.4})
    assert hash(gate) == hash(copy.deepcopy(gate))
    assert pickle.loads(pickle.dumps(gate)) == gate
    assert gate.replace(theta=180).theta == 180
    assert repr(X(qubit="q0")) == "X(qubit='q0', device_overrides={})"
    with pytest.raises(AttributeError):
        gate.theta = 0  # type: ignore[misc]


def test_a_value_of_the_wrong_type_or_an_unknown_keyword_is_a_type_error():
    with pytest.raises(TypeError, match="duration"):
        IdlePulse(duration="long")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="unexpected keyword argument 'qubits'"):
        X(qubits=["q0"])  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="missing required keyword argument 'port'"):
        SquarePulse(amplitude=0.5, duration=20e-9)  # type: ignore[call-arg]
    with pytest.raises(TypeError, match="TimeRef"):
        Timetag(duration=1e-6, port="p", acq_label="t", time_ref="start")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="an operation"):
        LoopOperation(body="X q0", repetitions=2)  # type: ignore[arg-type]


@pytest.mark.parametrize(
    ("make", "parts"),
    [
        (lambda: IdlePulse(duration=-1e-9), ["IdlePulse", "zero or more"]),
        (lambda: IdlePulse(duration=math.nan), ["'duration'", "not a number"]),
        (lambda: SquarePulse(amplitude=0.5, duration=2e-8, port=""), ["empty 'port'"]),
        (lambda: DRAGPulse(amplitude=0.5, beta=0, duration=2e-8, port="p", clock=""), ["'clock'"]),
        (lambda: X90(qubit=""), ["empty name"]),
        (lambda: CZ(control="q0", target="q0"), ["'q0' twice"]),
        (lambda: Rxy(theta=math.inf, phi=0, qubit="q0"), ["'theta'"]),
        (lambda: Measure(qubits=[]), ["no qubits"]),
        (lambda: LoopOperation(body=X(qubit="q0"), repetitions=0), ["at least once"]),
        (
            lambda: ConditionalOperation(body=X(qubit="q0"), feedback_trigger_label=""),
            ["no 'feedback_trigger_label'"],
        ),
        (
            lambda: Timetag(duration=1e-6, port="p", acq_label="t", time_ref=TimeRef.PORT),
            ["'time_ref_port'"],
        ),
        (
            lambda: NumericalPulse(samples=[0, 1], t_samples=[0], port="p"),
            ["2 samples and 1 times"],
        ),
    ],
)
def test_a_value_rust_refuses_is_invalid_input(make, parts):
    with pytest.raises(RfqontrolError) as error:
        make()
    assert_invalid(error, *parts)


def test_a_loop_and_a_conditional_hold_an_operation():
    body = X(qubit="q0")
    loop = LoopOperation(body=body, repetitions=3, strategy=LoopStrategy.REALTIME)
    conditional = ConditionalOperation(
        body=loop,
        feedback_trigger_label="m0",
        other_feedback_trigger_labels=["m1"],
        feedback_trigger_operator=TriggerOperator.AND,
    )

    assert conditional.body == loop
    assert conditional.body.body == body
    assert conditional.other_feedback_trigger_labels == ("m1",)
    assert conditional.to_dict()["body"]["name"] == "LoopOperation"
    assert ConditionalOperation.from_dict(conditional.to_dict()) == conditional


def test_a_stepped_operation_holds_a_pulse():
    pulse = SquarePulse(amplitude=0.1, duration=2e-8, port="q0:mw", clock="q0.01")
    stepped = SteppedOperation(operation=pulse, step=0.05)
    loop = LoopOperation(body=stepped, repetitions=4, strategy=LoopStrategy.REALTIME)

    assert stepped.operation == pulse
    assert loop.body == stepped
    assert LoopOperation.from_dict(loop.to_dict()) == loop
    with pytest.raises(TypeError, match="a pulse operation"):
        SteppedOperation(operation=X(qubit="q0"), step=0.1)  # type: ignore[arg-type]
    with pytest.raises(RfqontrolError) as error:
        SteppedOperation(operation=pulse, step=math.inf)
    assert_invalid(error, "step")


def test_a_schedule_built_in_code_is_the_one_read_from_json():
    built = ScheduleBuilder(name=GATES["name"], repetitions=GATES["repetitions"])
    built.add(Reset(qubits=["q0"]))
    built.add(H(qubits=["q0"]))
    built.add(Rz(theta=90, qubit="q0"))
    built.add(X90(qubit="q0"))
    built.add(Measure(qubits=["q0"], acq_label="q0"))

    assert built.build() == Schedule.from_dict(GATES)
    assert len(built) == 5


def test_operations_are_placed_against_each_other():
    builder = ScheduleBuilder(name="placed", repetitions=2, clocks={"q0.01": 5.1e9})
    builder.add(Reset(qubits=["q0"]), label="reset")
    builder.add(X90(qubit="q0"), label="first")
    builder.add(IdlePulse(duration=1e-7), ref_op="reset", ref_pt=ReferencePoint.START)
    builder.add(
        X90(qubit="q0"),
        rel_time=2e-7,
        ref_op="first",
        ref_pt=ReferencePoint.END,
        ref_pt_new=ReferencePoint.START,
        timing_constraints=[TimingConstraint(rel_time=1e-6, ref_schedulable="reset")],
    )
    builder.add(SetClockPhase(phase=90, clock="q0.01"))
    schedule = builder.build().to_dict()

    assert schedule["clocks"] == {"q0.01": 5.1e9}
    assert schedule["operations"][2]["ref_op"] == "reset"
    assert schedule["operations"][2]["ref_pt"] == "start"
    assert schedule["operations"][3]["rel_time"] == 2e-7
    assert schedule["operations"][3]["timing_constraints"] == [
        {"rel_time": 1e-6, "ref_schedulable": "reset"}
    ]
    timed = compile_to_device(builder.build(), as_device(DEVICE_YAML))
    assert timed.repetitions == 2


def test_a_schedule_is_an_operation_of_another():
    inner = ScheduleBuilder(name="inner")
    inner.add(X(qubit="q0"))
    outer = ScheduleBuilder(name="outer")
    outer.add(inner.build())
    outer.add(LoopOperation(body=inner.build(), repetitions=2))

    operations = outer.build().to_dict()["operations"]
    assert operations[0]["name"] == "Schedule"
    assert operations[0]["schedule"]["name"] == "inner"
    assert operations[1]["body"]["name"] == "Schedule"
    assert LoopOperation(body=inner.build(), repetitions=2).body == inner.build()


def test_a_placement_rust_refuses_is_invalid_input():
    builder = ScheduleBuilder(name="test")
    builder.add(X(qubit="q0"), label="x")
    with pytest.raises(RfqontrolError) as error:
        builder.add(X(qubit="q0"), label="x")
    assert_invalid(error, "label 'x' already")
    with pytest.raises(RfqontrolError) as error:
        builder.add(X(qubit="q0"), rel_time=math.nan)
    assert_invalid(error, "must be a number")
    with pytest.raises(RfqontrolError) as error:
        builder.add(X(qubit="q0"), label="")
    assert_invalid(error, "empty label")
    with pytest.raises(TypeError, match="ReferencePoint"):
        builder.add(X(qubit="q0"), ref_pt="end")  # type: ignore[arg-type]
    with pytest.raises(TypeError, match="an operation"):
        builder.add({"name": "X", "qubit": "q0"})  # type: ignore[arg-type]
    with pytest.raises(RfqontrolError) as error:
        TimingConstraint(rel_time=math.inf)
    assert_invalid(error, "must be a number")
    assert len(builder) == 1


def test_a_schedule_is_checked_when_it_is_built():
    builder = ScheduleBuilder(name="test")
    builder.add(X(qubit="q0"), ref_op="later")
    with pytest.raises(RfqontrolError) as error:
        builder.build()
    assert_invalid(error, "'later'", "the schedule 'test'")
    measurement = ThresholdedIQIntegration(port="q0:res", clock="q0.ro", duration=1e-6, acq_label="m")
    builder.add(measurement, label="later")
    assert len(builder.build().to_dict()["operations"]) == 2
    with pytest.raises(RfqontrolError) as error:
        ScheduleBuilder(repetitions=0)
    assert_invalid(error, "at least once")
    with pytest.raises(RfqontrolError) as error:
        ScheduleBuilder(duration=-1.0)
    assert_invalid(error, "0 or more")


def test_a_schedule_read_from_a_dict_has_its_operations_checked():
    text = {"name": "test", "operations": [{"name": "X", "qubit": ""}]}
    with pytest.raises(RfqontrolError) as error:
        Schedule.from_dict(text)
    assert_invalid(error, "operation 0 of the schedule 'test'", "empty name")


def test_what_is_left_for_compiling_goes_through_a_schedule():
    operations = [
        StretchDelay(duration=20e-9, stretches={"a": 2.0}),
        Synchronize(),
        ReadClockPhase(clock="q0.01", reading="r"),
        ShiftClockPhaseByReadings(clock="q0.01", phase_shift=90, readings={"r": 0.5}),
        SetClockPhaseByReadings(clock="q0.01", phase=0, readings={"r": 1.0}),
    ]
    builder = ScheduleBuilder()
    for operation in operations:
        builder.add(operation)
    schedule = builder.build()

    again = Schedule.from_json(schedule.to_json())
    written = json.loads(again.to_json())["operations"]
    assert [item["name"] for item in written] == [type(operation).__name__ for operation in operations]
    assert [type(operation).from_dict({k: v for k, v in item.items() if k != "name"}) for operation, item in zip(operations, written)] == operations
