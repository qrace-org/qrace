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

import math
import resource
import sys
import threading
import time

import pytest
from utils.circuits import make_bell_pair

import alqontrol
from alqontrol import (
    AlqontrolError,
    ErrorKind,
    LocalNoise,
    NoiseModel,
    QuantumCircuit,
    SparsePauliOp,
    Statevector,
    Target,
)

# Its state is expected to measure `cos(a) * cos(b)` of ZZ.
TWO_ANGLES = "input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];"
MIB = 1024 * 1024


def test_a_bell_pair_is_measured_alike_and_a_seed_gives_the_same_counts_again():
    circuit = make_bell_pair()

    result = alqontrol.simulate(circuit, shots=1000)
    counts = result.get_counts()

    assert list(counts) == ["00", "11"]
    assert (sum(counts.values()), result.shots) == (1000, 1000)
    assert alqontrol.simulate(circuit, shots=1000, seed=result.seed).get_counts() == counts


def test_what_is_left_out_is_as_the_library_has_it():
    assert alqontrol.simulate(make_bell_pair()).shots == 1024


def test_any_seed_there_is_can_be_given():
    seed = 2**64 - 1

    assert alqontrol.simulate(make_bell_pair(), seed=seed).seed == seed


@pytest.mark.parametrize(
    ("options", "kind", "words"),
    [
        ({"shots": 0}, ErrorKind.INVALID_INPUT, "needs 1 shot or more"),
        ({"noise": NoiseModel(bit_flip=2)}, ErrorKind.INVALID_INPUT, "from 0 to 1, and not 2"),
        ({"max_qubits": 1}, ErrorKind.UNSUPPORTED, "qubits"),
    ],
)
def test_what_a_simulation_refuses_is_an_error_that_says_why(options, kind, words):
    circuit = QuantumCircuit(2).t(0).cx(0, 1).measure_all()

    with pytest.raises(AlqontrolError, match=words) as caught:
        alqontrol.simulate(circuit, **options)

    assert caught.value.kind is kind


def test_other_threads_use_what_a_long_call_works_on():
    ansatz = alqontrol.real_amplitudes(20, "reverse_linear", 10)
    observable = SparsePauliOp.from_list([("Z" * 20, 1)])
    values = dict.fromkeys(ansatz.parameters, 0.1)
    call = threading.Thread(target=alqontrol.get_gradient, args=(ansatz, values, observable))
    call.start()

    # The call has begun, and is far from its end.
    time.sleep(0.2)
    num_qubits = (ansatz.num_qubits, observable.num_qubits)

    assert call.is_alive()
    assert num_qubits == (20, 20)
    call.join()


def test_a_circuit_may_be_changed_while_a_long_call_works_on_it():
    circuit = make_long_circuit(10)
    observable = SparsePauliOp.from_list([("X" * 20, 1)])
    line = Target(20, [(qubit, qubit + 1) for qubit in range(19)], ["rx", "ry", "rz", "cz"])

    assert_may_be_changed(circuit, lambda: alqontrol.get_statevector(circuit))
    assert_may_be_changed(circuit, lambda: alqontrol.get_expectation_value(circuit, observable))
    circuit.measure_all()
    assert_may_be_changed(circuit, lambda: alqontrol.simulate(circuit))
    long_circuit = make_long_circuit(200)
    assert_may_be_changed(long_circuit, lambda: alqontrol.transpile(long_circuit, line, optimization_level=3))


def test_an_observable_is_estimated_on_noisy_qubits():
    circuit = QuantumCircuit(1).h(0)
    observable = SparsePauliOp.from_list([("X", 1)])

    value = alqontrol.estimate_expectation_value(circuit, observable, shots=10, noise=NoiseModel(phase_flip=1))

    assert value == pytest.approx(-1)


def test_some_gates_and_qubits_have_noise_of_their_own():
    circuit = QuantumCircuit(2).x(0).x(1).cx(0, 1).measure_all()
    flip = LocalNoise(NoiseModel(bit_flip=1), gate="x", qubits=[0])
    pair = LocalNoise(NoiseModel(depolarizing_pair=1), qubits=(1, 0))

    flipped = alqontrol.simulate(circuit, shots=100, noise=NoiseModel(local=[flip]))
    mixed = alqontrol.simulate(circuit, shots=100, noise=NoiseModel(local=[flip, pair]))

    assert flipped.get_counts() == {"10": 100}
    assert len(mixed.get_counts()) == 4


def test_a_state_gives_its_amplitudes_and_probabilities():
    state = alqontrol.get_statevector(QuantumCircuit(2).x(0))

    assert state.num_qubits == 2
    assert state.amplitudes() == [0, 1, 0, 0]
    assert state.amplitude(1) == 1 + 0j
    assert list(state.probabilities()) == [0, 1, 0, 0]
    assert state.probabilities_dict() == {"01": 1}
    with pytest.raises(AlqontrolError, match="there is no amplitude 4: the state has 4"):
        state.amplitude(4)


def test_a_state_goes_on_from_a_label_and_is_measured():
    bell = Statevector.from_label("+0").evolve(QuantumCircuit(2).cx(1, 0))

    counts = bell.sample_counts(1000, seed=7)
    value, after = bell.measure([1], seed=3)

    assert sorted(counts) == ["00", "11"]
    assert sum(counts.values()) == 1000
    assert bell.sample_counts(1000, seed=7) == counts
    assert list(after.probabilities_dict()) == [value * 2]
    assert after.measure()[0] == value * 2
    assert len(bell.probabilities_dict()) == 2
    with pytest.raises(AlqontrolError, match="'0x' has 'x'"):
        Statevector.from_label("0x")


def test_a_state_of_many_qubits_gives_what_fits_in_memory_and_refuses_the_rest():
    state = alqontrol.get_statevector(QuantumCircuit(21).x(20))

    assert state.probabilities().index(1) == 1 << 20
    assert state.amplitude(1 << 20) == 1
    for list_values in [state.amplitudes, state.probabilities_dict]:
        with pytest.raises(AlqontrolError, match="for 20 qubits at most, and the state has 21") as caught:
            list_values()
        assert caught.value.kind is ErrorKind.UNSUPPORTED


def test_the_memory_of_a_state_is_given_back_once_nothing_uses_it():
    circuit = QuantumCircuit(20).h(0)
    alqontrol.get_statevector(circuit)
    start = read_most_memory()

    # Each state takes 16 MiB, so all of them 1600 MiB.
    for _ in range(100):
        alqontrol.get_statevector(circuit)

    assert read_most_memory() - start < 200 * MIB


def test_an_observable_is_asked_of_a_state_and_of_counts():
    state = alqontrol.get_statevector(QuantumCircuit(2).h(0).cx(0, 1))
    observable = SparsePauliOp.from_list([("ZZ", 1), ("XX", 0.5)])
    counts = {"00": 60, "01": 10, "11": 30}

    assert observable.to_list() == [("ZZ", 1), ("XX", 0.5)]
    assert SparsePauliOp(["ZZ", "XX"], [1, 0.5]).to_list() == observable.to_list()
    assert state.expectation_value(observable) == pytest.approx(1.5)
    assert alqontrol.get_expectation_value_of_counts(counts, SparsePauliOp("ZZ")) == pytest.approx(0.8)


def test_a_gradient_has_a_number_a_parameter_in_the_order_of_the_circuit():
    circuit = QuantumCircuit.from_qasm(TWO_ANGLES)
    energy = SparsePauliOp.from_list([("ZZ", 2)])

    gradient = alqontrol.get_gradient(circuit, {"b": 0.3, "a": 0.7}, energy)

    assert gradient == pytest.approx([-2 * math.sin(0.7) * math.cos(0.3), -2 * math.cos(0.7) * math.sin(0.3)])
    with pytest.raises(AlqontrolError) as caught:
        alqontrol.get_gradient(circuit, {"a": 0.7}, energy)
    assert caught.value.kind is ErrorKind.INVALID_INPUT


def test_shots_are_counted_under_the_keys_of_a_simulation():
    circuit = make_bell_pair()

    counts = alqontrol.get_counts_of_shots(circuit, {"c[0]": [0, 1, 1], "c[1]": (0, 1, 0)})
    of_range = alqontrol.get_counts_of_shots(QuantumCircuit(1, 1).measure(0, 0), {"c[0]": range(2)})

    assert counts == {"00": 1, "01": 1, "11": 1}
    assert of_range == {"0": 1, "1": 1}
    with pytest.raises(AlqontrolError, match=r"the bit 'c\[0\]' has the value NaN"):
        alqontrol.get_counts_of_shots(circuit, {"c[0]": [math.nan], "c[1]": [0]})


def make_long_circuit(reps):
    ansatz = alqontrol.real_amplitudes(20, "full", reps)
    return ansatz.assign_parameters(dict.fromkeys(ansatz.parameters, 0.1))


def assert_may_be_changed(circuit, call):
    """Checks that a circuit is changed at once while a call that takes much longer runs on another thread."""
    size = circuit.size()
    thread = threading.Thread(target=call)
    thread.start()
    time.sleep(0.1)

    start = time.monotonic()
    circuit.x(0)
    seconds = time.monotonic() - start

    assert thread.is_alive(), "the call was done before the circuit was changed"
    assert seconds < 0.1, "the change waited for the call"
    assert circuit.size() == size + 1
    thread.join()


def read_most_memory():
    """Reads the most bytes of memory the process has had."""
    most = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    # Linux counts it in KiB.
    return most if sys.platform == "darwin" else most * 1024
