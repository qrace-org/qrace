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
"""What a device with `program_rules` makes of programs that a program writer cannot"""

import pytest

from qrace.control import (
    DeviceConfig,
    ControlError,
    compile_to_device,
    convert_to_schedule,
    errors,
)

from test_backend_corpus import _DEVICES

_HEADER = 'OPENQASM 3.0;\ninclude "stdgates.inc";\n'


def _get_played(body, **options):
    device = _DEVICES[0]
    schedule = convert_to_schedule(
        _HEADER + body, time_step=1e-9, device=device, **options
    )
    timed = compile_to_device(schedule, device)
    return [
        (round(operation.time, 12), operation.to_dict()["name"])
        for operation in timed.operations
        if operation.to_dict()["name"] != "IdlePulse"
    ]


@pytest.mark.parametrize(
    "body, written_out",
    [
        ("for int i in [0:2] { x $0; }", "x $0; x $0; x $0;"),
        ("int i = 0; while (i < 2) { x $0; i += 1; }", "x $0; x $0;"),
        ("switch (1) { case 1 { x $0; } default { y $0; } }", "x $0;"),
        ("def f(qubit q) { x q; } f($1);", "x $1;"),
        ("gate g a { h a; } g $0;", "h $0;"),
        ("inv @ s $0;", "sdg $0;"),
    ],
)
def test_it_plays_what_is_written_out(body, written_out):
    assert _get_played(body) == _get_played(written_out)


def test_an_input_is_a_value_of_the_conversion():
    body = "input float angle_of_x; rx(angle_of_x) $0;"

    assert _get_played(body, inputs={"angle_of_x": 0.5}) == _get_played("rx(0.5) $0;")


def test_a_qubit_that_the_device_does_not_have_is_refused():
    with pytest.raises(ControlError, match="uses qubit 7"):
        _get_played("x $7;")


def test_a_branch_on_a_numbered_acquisition_is_refused():
    with pytest.raises(ControlError, match="needs the measurement to be thresholded"):
        _get_played("bit c; c = measure $0; if (c) { x $1; }")


def test_the_calibrations_are_timed_by_their_longest_frame():
    body = """defcalgrammar "openpulse";
bit c;
defcal x $1 { play(q13_drive, constant(0.1, 13ns)); shift_phase(q13_drive, 1.0); }
cal {
    play(q12_drive, constant(0.1, 16ns));
    delay[10ns] q13_drive;
    barrier q12_drive, q13_drive;
    play(q13_drive, constant(0.1, 3ns));
    c = capture_v1(q12_readout, 101ns);
}
x $1;
x $0;
"""
    schedule = convert_to_schedule(_HEADER + body, time_step=1e-9, device=_DEVICES[0])

    blocks = [(b.gate, b.qubits, round(b.duration * 1e9, 3)) for b in schedule.calibration_blocks]
    assert blocks == [(None, [], 101.0), ("x", ["q13"], 13.0)]


def test_a_calibration_says_which_frames_it_uses():
    body = """defcalgrammar "openpulse";
cal { delay[10ns] q13_drive; barrier q12_drive, q13_drive; }
cal { play(q12_readout, constant(0.1, 16ns)); }
"""
    schedule = convert_to_schedule(_HEADER + body, time_step=1e-9, device=_DEVICES[0])

    frames = [block.frames for block in schedule.calibration_blocks]
    assert frames == [["q13_drive", "q12_drive"], ["q12_readout"]]


def test_a_program_that_writes_out_too_much_is_refused():
    program = _HEADER + "bit c;\nfor int i in [1:1000000] { x $0; c = measure $0; }"

    with pytest.raises(ControlError, match="more than 1000 operations"):
        convert_to_schedule(program, device=_DEVICES[0], max_operations=1000)


def _get_scalar_device():
    fields = _DEVICES[0].to_dict()
    fields["program_rules"]["scalar_index"] = True
    return DeviceConfig.from_dict(fields)


@pytest.mark.parametrize(
    "indexed, plain",
    [
        ("qubit q; bit c; x q[0]; c[0] = measure q[-1];", "qubit q; bit c; x q; c = measure q;"),
        ("qubit q; reset q[0]; barrier q[-1]; delay[8ns] q[0]; h q[1 - 1];",
         "qubit q; reset q; barrier q; delay[8ns] q; h q;"),
        ("qubit a; qubit b; bit c; cz a[0], b[0]; measure b[0] -> c[-1];",
         "qubit a; qubit b; bit c; cz a, b; measure b -> c;"),
        ("bit c; cal { c[0] = capture_v1(q12_readout, 1us); }",
         "bit c; cal { c = capture_v1(q12_readout, 1us); }"),
    ],
)
def test_a_scalar_is_indexed_as_a_register_of_one(indexed, plain):
    device = _get_scalar_device()
    header = 'OPENQASM 3.0;\ninclude "stdgates.inc";\ndefcalgrammar "openpulse";\n'

    schedules = [
        convert_to_schedule(header + body, time_step=1e-9, device=device)
        for body in (indexed, plain)
    ]

    timed = [compile_to_device(schedule, device) for schedule in schedules]
    assert [op.to_dict() for op in timed[0].operations] == [
        op.to_dict() for op in timed[1].operations
    ]
    assert list(schedules[0].acquisitions) == list(schedules[1].acquisitions)


@pytest.mark.parametrize(
    "body",
    [
        "qubit q; x q[1];",
        "qubit q; x q[-2];",
        "qubit q; x q[0:0];",
        "qubit q; x q[{0}];",
        "bit c; c[1] = measure $0;",
    ],
)
def test_no_other_index_of_a_scalar_is_taken(body):
    with pytest.raises(ControlError) as raised:
        convert_to_schedule('OPENQASM 3.0;\ninclude "stdgates.inc";\n' + body,
                            device=_get_scalar_device())

    assert isinstance(raised.value.detail, errors.NotARegister)
