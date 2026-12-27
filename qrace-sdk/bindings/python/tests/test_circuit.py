# This code is part of alqontrol.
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

import pytest
from utils import files
from utils.circuits import make_bell_pair

import alqontrol
from alqontrol import AlqontrolError, Condition, ErrorKind, Instruction, QuantumCircuit, Register

PARAMETRIC_PROGRAM = "input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;"


def test_registers_are_added_to_a_circuit_of_none():
    circuit = QuantumCircuit()
    circuit.add_quantum_register(2, "data").add_quantum_register(1, "ancilla").add_classical_register(1, "flag")

    assert circuit.qregs == [Register("data", 2), Register("ancilla", 1)]
    assert circuit.cregs == [Register("flag", 1)]
    assert (circuit.num_qubits, circuit.num_clbits) == (3, 1)


def test_a_circuit_is_read_from_a_file():
    circuit = QuantumCircuit.from_qasm_file(files.get_path("examples/bell.qasm"))

    assert circuit.count_ops() == make_bell_pair().count_ops()


def test_a_mistake_in_a_program_is_raised_with_its_line_and_column():
    with pytest.raises(AlqontrolError, match="unexpected character '¤'") as caught:
        QuantumCircuit.from_qasm("qubit q;\n\n  ¤")

    error = caught.value
    assert (error.kind, error.line, error.column) == (ErrorKind.INVALID_INPUT, 3, 3)


def test_a_gate_on_a_qubit_the_circuit_lacks_is_refused_and_leaves_it_as_it_was():
    circuit = QuantumCircuit(2)

    with pytest.raises(AlqontrolError, match="there is no qubit 2: the circuit has 2") as caught:
        circuit.h(2)

    assert caught.value.line is None
    assert circuit.size() == 0


def test_qubits_are_one_or_any_collection():
    circuit = QuantumCircuit(3, 3)
    circuit.measure(0, 2).measure(range(2), (1, 0)).delay(1, range(3), "ns").barrier(range(2)).barrier(0, 2)

    assert "c[2] = measure q[0];\nc[1] = measure q[0];\nc[0] = measure q[1];" in circuit.to_qasm()
    assert "barrier q[0], q[1];\nbarrier q[0], q[2];" in circuit.to_qasm()
    assert circuit.size() == 4


def test_lists_of_qubits_and_bits_that_differ_in_length_are_refused():
    with pytest.raises(AlqontrolError, match="2 qubits cannot be measured into 1 bits") as caught:
        QuantumCircuit(2, 2).measure([0, 1], [0])

    assert caught.value.kind is ErrorKind.INVALID_INPUT


def test_a_circuit_lists_what_it_does():
    circuit = QuantumCircuit.from_qasm(
        'include "stdgates.inc"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];'
        " c = measure q; d = measure q[0];"
        " if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }"
    )

    crx, _, measurement, _, branch = circuit.instructions()

    assert crx == Instruction("crx_o0", params=[0.5], qubits=[1, 0], clbits=[])
    assert measurement == Instruction("measure", params=[], qubits=[1], clbits=[1])
    assert branch.condition == Condition(clbits=[0, 1], values=[2])
    assert branch.else_block == [Instruction("h", params=[], qubits=[0], clbits=[])]
    x, inner = branch.if_block
    assert x == Instruction("x", params=[], qubits=[1], clbits=[])
    assert inner.condition == Condition(clbits=[2], values=[1])
    assert inner.if_block == [Instruction("delay", params=[2.0], qubits=[0], clbits=[])]


def test_a_name_in_an_angle_is_a_new_parameter_of_the_circuit():
    circuit = QuantumCircuit(1).rx("2 * theta", 0).u("theta", 0.1, "phi", 0)

    assert circuit.parameters == ["theta", "phi"]
    assert "rx(2 * theta) q[0];\nU(theta, 0.1, phi) q[0];" in circuit.to_qasm()
    with pytest.raises(AlqontrolError, match="'inf' is no angle"):
        circuit.u("theta", float("inf"), 0, 0)


def test_a_parameter_is_given_a_value_in_a_new_circuit():
    circuit = QuantumCircuit.from_qasm(PARAMETRIC_PROGRAM)

    assert circuit.assign_parameters({"phi": 0.5}).parameters == ["theta"]
    assert circuit.parameters == ["theta", "phi"]
    with pytest.raises(AlqontrolError, match="no input named 'lam'"):
        circuit.assign_parameters({"lam": 1})


def test_a_copy_is_apart_from_its_circuit():
    circuit = make_bell_pair()
    copies = [circuit.copy(), copy.copy(circuit), copy.deepcopy(circuit)]
    program = circuit.to_qasm()

    circuit.x(0)

    assert [other.to_qasm() for other in copies] == [program] * 3


def test_a_circuit_made_of_others_leaves_them_as_they_are():
    circuit = QuantumCircuit(3).h(0)
    flip = QuantumCircuit(1).x(0)

    composed = circuit.compose(flip.control(), [2, 0]).compose(flip, 1)

    assert "h q[0];\ncx q[2], q[0];\nx q[1];" in composed.to_qasm()
    assert circuit.compose(circuit).size() == 2
    assert (circuit.size(), flip.num_qubits) == (1, 1)


def test_a_circuit_that_is_closed_is_refused():
    with QuantumCircuit(1) as circuit:
        circuit.h(0)
    circuit.close()

    with pytest.raises(ValueError, match="the QuantumCircuit is closed"):
        circuit.h(0)
    with pytest.raises(ValueError, match="the QuantumCircuit is closed"):
        alqontrol.simulate(circuit)


def test_a_program_is_formatted_and_converted():
    assert alqontrol.format_qasm("qubit   q;h    q;") == "qubit q;\nh q;\n"
    converted = alqontrol.convert_qasm2('OPENQASM 2.0;\ninclude "qelib1.inc";')
    assert converted == 'OPENQASM 3.0;\ninclude "stdgates.inc";'
