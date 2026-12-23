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
"""What a device with `program_rules` makes of programs that a program writer cannot"""

import pytest

from rfqontrol import RfqontrolError, compile_to_device, convert_to_schedule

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
    with pytest.raises(RfqontrolError, match="uses qubit 7"):
        _get_played("x $7;")


def test_a_branch_on_a_numbered_acquisition_is_refused():
    with pytest.raises(RfqontrolError, match="ThresholdedIQIntegration"):
        _get_played("bit c; c = measure $0; if (c) { x $1; }")
