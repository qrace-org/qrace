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

"""An argument that cannot be right is refused by its name, before the library is called."""

import pytest
from utils.circuits import make_bell_pair

import alqontrol
from alqontrol import NoiseModel, QuantumCircuit, SparsePauliOp, Target


@pytest.mark.parametrize(
    ("name", "call"),
    [
        ("num_qubits", lambda _: QuantumCircuit(-1)),
        ("qubits", lambda circuit: circuit.h(-1)),
        ("clbit", lambda circuit: circuit.measure(0, -1)),
        ("qubits", lambda circuit: circuit.barrier(0, -1)),
        ("num_ctrl_qubits", lambda circuit: circuit.control(-1)),
        ("shots", lambda circuit: alqontrol.simulate(circuit, shots=-1)),
        ("num_state_qubits", lambda _: alqontrol.adder(-1)),
    ],
)
def test_a_number_below_0_is_refused(name, call):
    circuit = QuantumCircuit(2, 2)

    with pytest.raises(OverflowError, match=f"`{name}` must be from 0 to"):
        call(circuit)

    assert circuit.size() == 0


@pytest.mark.parametrize("qubit", [None, 0.5, "1"])
def test_what_is_no_whole_number_is_no_qubit(qubit):
    circuit = QuantumCircuit(2, 2)

    with pytest.raises(TypeError, match="`qubits` must be an int"):
        circuit.h(qubit)
    with pytest.raises(TypeError, match="`qubit` must be an int"):
        circuit.measure(qubit, 0)

    assert circuit.size() == 0


def test_a_text_is_no_number():
    circuit = QuantumCircuit(1)

    with pytest.raises(TypeError, match="`params` must be a number, not NoneType"):
        circuit.rx(None, 0)
    with pytest.raises(TypeError, match="`params` must be a number, not bytes"):
        circuit.u("theta", b"1", 0, 0)
    with pytest.raises(TypeError, match="`scale` must be a number, not str"):
        circuit.draw("svg", scale="2")


def test_a_name_that_is_not_known_is_refused_with_those_that_are():
    circuit = make_bell_pair()

    with pytest.raises(ValueError, match="`theme` must be one of 'light', 'dark', not 'blue'"):
        circuit.draw("svg", theme="blue")
    with pytest.raises(ValueError, match="`entanglement` must be one of 'reverse_linear', 'linear'"):
        alqontrol.real_amplitudes(2, "ring")
    with pytest.raises(ValueError, match="'text', 'svg' or 'latex', not as 'png'"):
        circuit.draw("png")
    with pytest.raises(ValueError, match="`scale` and `theme` are for an SVG drawing only"):
        circuit.draw(scale=2)


def test_noise_is_a_model_and_nothing_else():
    circuit = make_bell_pair()

    with pytest.raises(TypeError, match="`noise` must be a NoiseModel, not dict"):
        alqontrol.simulate(circuit, noise={"bit_flip": 0.1})
    with pytest.raises(TypeError, match="`chance` must be a number, not str"):
        alqontrol.simulate(circuit, noise=NoiseModel(bit_flip="0.1"))


@pytest.mark.parametrize("coupling_map", [[[1]], [(0, 1, 2)], [0, 1], ["01"]])
def test_a_coupling_that_is_no_pair_is_refused(coupling_map):
    with pytest.raises(ValueError, match="a coupling is a pair of qubits"):
        Target(3, coupling_map, ["rz"])


@pytest.mark.parametrize("terms", [[("ZZ", 1, 5)], [("ZZ",)], ["ZZ"]])
def test_a_term_that_is_no_pair_is_refused(terms):
    with pytest.raises(ValueError, match="a term is a Pauli string and its number"):
        SparsePauliOp.from_list(terms)


def test_one_text_is_no_list_of_them():
    with pytest.raises(TypeError, match="`marked_states` must be a list"):
        alqontrol.grover_oracle("011")
    with pytest.raises(TypeError, match="`basis_gates` must be a list"):
        Target(1, [], "rz")


def test_a_text_with_a_zero_character_is_refused():
    with pytest.raises(ValueError, match="zero byte"):
        alqontrol.format_qasm("qubit q;\0 h q;")


@pytest.mark.parametrize(
    ("name", "call"),
    [
        ("qubits", lambda circuit: circuit.measure({1, 0}, [0, 1])),
        ("clbits", lambda circuit: circuit.measure([0, 1], {1: 0, 0: 1})),
        ("qubits", lambda circuit: circuit.append("cx", [], {1, 0})),
        ("qubits", lambda circuit: circuit.compose(make_bell_pair(), {1: 0, 0: 1})),
        ("initial_layout", lambda circuit: alqontrol.transpile(circuit, make_line(), initial_layout={1, 0})),
        ("paulis", lambda _: SparsePauliOp({"ZZ": 1, "XX": 0.5})),
        ("coeffs", lambda _: SparsePauliOp(["ZZ", "XX"], {2, 1})),
        ("terms", lambda _: SparsePauliOp.from_list({"ZZ": 1, "XX": 0.5})),
        ("amplitudes", lambda _: alqontrol.prepare_state({1, 0})),
    ],
)
def test_a_collection_without_an_order_is_refused_where_the_order_counts(name, call):
    circuit = QuantumCircuit(2, 2)

    with pytest.raises(TypeError, match=f"`{name}` must be a list of values"):
        call(circuit)

    assert circuit.size() == 0


def test_the_keys_values_and_items_of_a_dict_have_its_order():
    terms = {"ZZ": 1, "XX": 0.5}
    bits = {1: 0, 0: 1}
    circuit = QuantumCircuit(2, 2)

    circuit.measure(bits.keys(), bits.values())

    assert circuit.to_qasm().endswith("c[0] = measure q[1];\nc[1] = measure q[0];\n")
    assert SparsePauliOp.from_list(terms.items()).to_list() == [("ZZ", 1), ("XX", 0.5)]
    assert SparsePauliOp(terms.keys(), terms.values()).to_list() == [("ZZ", 1), ("XX", 0.5)]


@pytest.mark.parametrize(
    "call",
    [
        lambda circuit: circuit.assign_parameters([0.5]),
        lambda circuit: alqontrol.get_gradient(circuit, [0.5], SparsePauliOp("ZZ")),
        lambda _: alqontrol.draw_histogram_svg([1, 2]),
    ],
)
def test_values_that_have_no_names_are_refused(call):
    with pytest.raises(TypeError, match="must be a dict, of values by their names, not list"):
        call(QuantumCircuit(2))


def test_an_amplitude_and_a_relaxation_of_another_type_are_refused():
    with pytest.raises(TypeError, match="`amplitudes` must be a Complex, not str"):
        alqontrol.prepare_state(["1", "0"])
    with pytest.raises(TypeError, match="`relaxation` must be a Relaxation, not tuple"):
        alqontrol.simulate(make_bell_pair(), noise=NoiseModel(relaxation=(1, 1, 1)))


def make_line() -> Target:
    return Target(2, [(0, 1)], ["rx", "ry", "rz", "cz"])
