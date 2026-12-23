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

"""What a refused program is refused for, in parts."""

import pytest
from rfqontrol import (
    DeviceConfig,
    RfqontrolError,
    compile_to_device,
    convert_to_schedule,
    errors,
    inspect_program,
)
from test_backend_corpus import _DEVICES

_HEADER = 'OPENQASM 3.0;\ninclude "stdgates.inc";\ndefcalgrammar "openpulse";\n'
_FAULT = errors.ValueFault

_CASES = [
    ("qubit[2] q; cz q[0], q[0];", errors.RepeatedQubit("cz", "q0")),
    ("qubit[3] q; ccx q[0], q[1], q[0];", errors.RepeatedQubit("ccx", "q0")),
    ("qubit q; rx q;", errors.GateArity("rx", 1, 1, 0, 1)),
    ("qubit q; ctrl @ x q;", errors.GateArity("x", 0, 2, 0, 1)),
    ("qubit[2] q; x q[0], q[1];", errors.GateArity("x", 0, 1, 0, 2)),
    ("qubit q; cz q;", errors.GateArity("cz", 0, 2, 0, 1)),
    ("qubit q; cp(1) q;", errors.GateArity("cp", 1, 2, 1, 1)),
    ("qubit q; cz(1) q, q;", errors.GateArity("cz", 0, 2, 1, 2)),
    ("qubit q; gate g(a) b { rx(a) b; } g q;", errors.GateArity("g", 1, 1, 0, 1)),
    ("qubit q; gate g a { rx a; } g q;", errors.GateArity("rx", 1, 1, 0, 1)),
    ("defcal d $0 { } d $0, $1;", errors.GateArity("d", 0, 1, 0, 2)),
    ("defcal d(angle a) $0 { } d $0;", errors.GateArity("d", 1, 1, 0, 1)),
    ("defcal d $0 { } d $1;", errors.NoCalibration("d", ("q1",))),
    ("qubit q; hh q;", errors.UnknownGate("hh")),
    ("qubit q; rx(1/0) q;", errors.Computation(_FAULT.DIVISION_BY_ZERO, "rx")),
    ("qubit q; rx(1.0/0.0) q;", errors.Computation(_FAULT.NOT_FINITE, "rx")),
    ("qubit q; rx(1 % 0) q;", errors.Computation(_FAULT.DIVISION_BY_ZERO, "rx")),
    ("qubit q; rx(9223372036854775807 + 1) q;", errors.Computation(_FAULT.OVERFLOW, "rx")),
    ("qubit q; rx(sqrt(-1.0)) q;", errors.Computation(_FAULT.NOT_FINITE, "rx")),
    ("qubit q; rx(log(0.0)) q;", errors.Computation(_FAULT.NOT_FINITE, "rx")),
    ("qubit q; inv @ rx(1/0) q;", errors.Computation(_FAULT.DIVISION_BY_ZERO, None)),
    ("const int n = 1/0;", errors.Computation(_FAULT.DIVISION_BY_ZERO, None)),
    ("qubit q; rx(theta) q;", errors.UnknownValue("theta", "rx", None, False)),
    ("qubit q; bit c; c = measure q; rx(c) q;", errors.MeasuredValue("c", "rx")),
    ("cal { waveform w = constant(1.0); }", errors.ArgumentCount("constant", (2,), 1)),
    ("cal { waveform w = drag(1.0, 8ns); }", errors.ArgumentCount("drag", (4,), 2)),
    ("cal { waveform w = blob(1.0); }", errors.UnknownWaveform("blob")),
    ("cal { waveform w = constant(1.0, 0ns); }", errors.EmptyWaveform()),
    ("cal { waveform w = constant(1.0, 2); }", errors.NotADuration()),
    ("cal { play(f, constant(1.0, 8ns)); }", errors.UnknownFrame("f")),
    ("cal { blob(1.0); }", errors.UnknownFunction("blob")),
    ("extern parity(bit[2]) -> bit;", errors.UnknownExtern("parity")),
    ("qubit[2] q; x q[2];", errors.IndexOutOfRange("q", False, 2, 2, False)),
    ("bit[2] c; qubit q; c[-3] = measure q;", errors.IndexOutOfRange("c", True, 2, -3, False)),
    ("x nothing;", errors.UndeclaredQubit("nothing")),
    ("qubit q; c = measure q;", errors.UndeclaredBit("c", False)),
    ("input float a;", errors.MissingInput("a")),
    ('include "none.inc";', errors.MissingInclude("none.inc")),
    ('defcalgrammar "other";', errors.UnknownGrammar("other")),
    ("qubit[2] q; bit c; c = measure q;", errors.MeasurementSize(2, 1)),
    ("qubit q; rx(sin(1, 2)) q;", errors.NotANumber("rx")),
    ("qubit q; rx(foo(1)) q;", errors.NotANumber("rx")),
    ("qubit q; rx(1ns) q;", errors.NotANumber("rx")),
    ("qubit q; x q[0];", errors.NotARegister("q", False, False)),
    ("bit c; c[0] = measure $0;", errors.NotARegister("c", True, False)),
    ("qubit[2] a; qubit[3] b; cz a, b;", errors.RegisterSizesDiffer("cz", (2, 3))),
    (
        "qubit[2] a; qubit[3] b; gate g x, y { cz x, y; } g a, b;",
        errors.RegisterSizesDiffer("g", (2, 3)),
    ),
]

# Refusals of what is in calibrations, for a device that publishes its frames.
_PULSE_CASES = [
    (
        "cal { set_frequency(q12_drive, -1.0); }",
        errors.NegativeFrequency("q12_drive", -1.0),
    ),
    ("ccx $0, $0, $1;", errors.RepeatedQubit("ccx", "q12")),
    ("gate g a, b { cz a, b; } g $0, $0;", errors.RepeatedQubit("g", "q12")),
    ("cal { play(q12_drive, w); }", errors.NotAWaveform("name", "w")),
    ("cal { play(q12_drive, 8ns); }", errors.NotAWaveform("duration", None)),
    (
        "cal { capture_v0(q12_readout, 1us); }",
        errors.DiscardedCapture("capture_v0"),
    ),
    (
        "bit c; cal { c = capture_v0(q12_readout, 1us); }",
        errors.UnsupportedCapture("capture_v0"),
    ),
    (
        "bit c; cal { c = play(q12_drive, constant(0.1, 8ns)); }",
        errors.NotACapture("play"),
    ),
    (
        "cal { play(q12_drive, constant(amp, 8ns)); }",
        errors.UnknownValue("amp", None, "constant", False),
    ),
    (
        "cal { play(q12_drive, constant(0.1, len)); }",
        errors.UnknownValue("len", None, "constant", True),
    ),
    (
        "cal { shift_phase(q12_drive, ang); }",
        errors.UnknownValue("ang", None, "shift_phase", False),
    ),
    ("delay[len] $0;", errors.UnknownValue("len", None, None, True)),
    (
        "cal { c = capture_v1(q12_readout, 1us); }",
        errors.UndeclaredBit("c", True),
    ),
    (
        "bit[2] c; cal { c = capture_v1(q12_readout, 1us); }",
        errors.CaptureTarget("c", 2),
    ),
    (
        "bit[3] c; cal { c[0:1] = capture_v1(q12_readout, 1us); }",
        errors.CaptureTarget("c", 2),
    ),
    (
        "bit[2] c; cal { c[2] = capture_v1(q12_readout, 1us); }",
        errors.IndexOutOfRange("c", True, 2, 2, True),
    ),
    (
        "bit c; cal { c[1] = capture_v1(q12_readout, 1us); }",
        errors.NotARegister("c", True, True),
    ),
    (
        "cal { play(q12_drive, constant(0.1, 8ns)); } c = measure $0;",
        errors.UndeclaredBit("c", False),
    ),
]


@pytest.mark.parametrize(
    "body, expected", _PULSE_CASES, ids=[case[0] for case in _PULSE_CASES]
)
def test_a_refusal_on_a_device_says_what_it_is_about(body, expected):
    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(_HEADER + body, device=_DEVICES[0])

    assert raised.value.detail == expected


@pytest.mark.parametrize("body, expected", _CASES, ids=[case[0] for case in _CASES])
def test_a_refusal_says_what_it_is_about(body, expected):
    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(_HEADER + body)

    assert raised.value.detail == expected
    assert str(raised.value).endswith(raised.value.reason)


def test_an_uncoupled_pair_is_a_detail():
    fields = _DEVICES[0].to_dict()
    del fields["program_rules"]
    fields["edges"] = {}
    device = DeviceConfig.from_dict(fields)
    schedule = convert_to_schedule(_HEADER + "cz $12, $13;")

    with pytest.raises(RfqontrolError) as raised:
        compile_to_device(schedule, device)

    assert raised.value.detail == errors.UncoupledQubits("CZ", ("q12", "q13"))


def test_the_operations_allowed_are_a_detail():
    program = "qubit q; x q; x q;"

    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(_HEADER + program, max_operations=1)

    assert raised.value.detail == errors.TooManyOperations(1)


def test_how_deep_a_program_nests_is_a_detail():
    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(_HEADER + "def f() { if (true) { f(); } } f();")

    assert raised.value.detail == errors.TooDeep(64)


def test_how_long_a_program_takes_to_convert_is_bounded():
    program = "for int i in [0:999999] { for int j in [0:999999] { break; } }"

    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(_HEADER + program)

    assert raised.value.detail == errors.TooMuchWork(10_000_000)


@pytest.mark.parametrize(
    "program, expected",
    [
        ("qubit[1.5] q;", errors.RegisterSize("q", "1.5")),
        ("bit[2 - 3] c;", errors.RegisterSize("c", "2 - 3")),
        ("bit[1/0] c;", errors.Computation(_FAULT.DIVISION_BY_ZERO, None)),
        ("const int n = 1/0; bit[n] c;", errors.Computation(_FAULT.DIVISION_BY_ZERO, None)),
        ('include "none.inc";', errors.MissingInclude("none.inc")),
    ],
)
def test_inspecting_refuses_in_parts_too(program, expected):
    with pytest.raises(RfqontrolError) as raised:
        inspect_program(program)

    assert raised.value.detail == expected


def test_an_error_without_parts_has_no_detail():
    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule("qubit[")

    assert raised.value.detail is None
    assert raised.value.reason
    assert (raised.value.line, raised.value.column) == (1, 7)


def test_a_qubit_the_device_has_none_of_is_a_detail():
    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(_HEADER + "x $7;", device=_DEVICES[0])

    assert raised.value.detail == errors.QubitNotOnDevice(7, 2)
