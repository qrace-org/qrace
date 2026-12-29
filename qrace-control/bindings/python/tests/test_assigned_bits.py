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

"""Which bits a converted program gives values other than by measuring into them."""

import pytest
from qrace.control import convert_to_schedule

_HEADER = 'OPENQASM 3.0;\ninclude "stdgates.inc";\ndefcalgrammar "openpulse";\n'


@pytest.mark.parametrize(
    "body, assigned",
    [
        ("bit c; c = measure $0;", []),
        ("bit c; c = 1;", ["c"]),
        ("bit[2] c; c[0] = measure $0; c[1] = c[0];", ["c[1]"]),
        ('bit[3] c; c = "101";', ["c[0]", "c[1]", "c[2]"]),
        ("bit[3] c; let a = c[1:2]; a[1] = 1;", ["c[2]"]),
        ("bit c; c = measure $0; c ^= 1;", ["c"]),
        ('bit[2] c = "00"; c <<= 1;', ["c[0]", "c[1]"]),
        ("bit c; bit d; d = measure $0; c = d;", ["c"]),
        ("bit c; cal { c = 1; }", ["c"]),
        ("bit c; if (true) { c = 0; }", ["c"]),
        ("def f() -> bit { bit b = 1; return b; } bit c; c = f();", ["c"]),
        ("def f(qubit q) -> bit { return measure q; } bit c; c = f($0);", []),
    ],
)
def test_assignments_are_listed_by_the_bits_they_are_to(body, assigned):
    schedule = convert_to_schedule(_HEADER + body)

    assert schedule.assigned_bits == assigned


def test_declared_values_are_listed_apart():
    schedule = convert_to_schedule(_HEADER + 'bit a = 1; bit[2] b = "10"; bit c;')

    assert schedule.initialized_bits == ["a", "b[0]", "b[1]"]
    assert schedule.assigned_bits == []
