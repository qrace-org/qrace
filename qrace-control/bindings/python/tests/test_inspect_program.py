"""Reading what a program declares without converting it."""

import pytest
from rfqontrol import ErrorKind, RfqontrolError, inspect_program


def test_it_reports_what_is_declared():
    program = """OPENQASM 3.0;
include "stdgates.inc";
include "mine.inc";
defcalgrammar "openpulse";
const int n = 100000000;
qubit[n] q;
qreg r[2];
bit c;
output bit[3] d;
cal { extern constant(complex, duration) -> waveform; }
defcal measure $3 -> bit { bit m; return m; }
defcal rx(angle[32] theta) a { }
if (true) { bit[5] local; x $7; }
"""

    summary = inspect_program(program, includes={"mine.inc": "creg e[4]; x $9;"})

    qubits = [(one.name, one.size) for one in summary.qubit_registers]
    assert qubits == [("q", 100_000_000), ("r", 2)]
    bits = [(one.name, one.size, one.is_global) for one in summary.bit_registers]
    assert bits == [
        ("e", 4, True),
        ("c", 1, True),
        ("d", 3, True),
        ("m", 1, False),
        ("local", 5, False),
    ]
    assert summary.highest_hardware_qubit == 9
    calibrations = [
        (one.name, one.qubits, one.argument_count, one.has_result)
        for one in summary.calibrations
    ]
    assert calibrations == [("measure", ["$3"], 0, True), ("rx", ["a"], 1, False)]
    assert [(one.name, one.argument_count) for one in summary.externs] == [("constant", 2)]


def test_it_sees_the_hardware_qubits_of_calibrations_and_reports_none_without_any():
    assert inspect_program("cal { barrier $12; }").highest_hardware_qubit == 12
    assert inspect_program("qubit q;").highest_hardware_qubit is None


@pytest.mark.parametrize("program", ["qubit[", "bit[1.5] c;", 'include "none.inc";'])
def test_what_cannot_be_read_is_refused(program):
    with pytest.raises(RfqontrolError) as raised:
        inspect_program(program)

    assert raised.value.kind == ErrorKind.INVALID_INPUT
