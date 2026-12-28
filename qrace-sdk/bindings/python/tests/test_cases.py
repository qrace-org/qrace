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

"""Every case that all languages share comes to what is expected of it."""

import json

import pytest
from utils import files

import alqontrol
from alqontrol import AlqontrolError, NoiseModel, QuantumCircuit, Relaxation, SparsePauliOp, Target

# How far apart two numbers may be that are the same, as their last digits differ between processors.
TOLERANCE = 1e-9
FOLDER = "bindings/cases"
CASES = json.loads(files.read(f"{FOLDER}/cases.json"))
EXPECTED = json.loads(files.read(f"{FOLDER}/expected.json"))


@pytest.mark.parametrize("case", CASES, ids=lambda case: case["name"])
def test_case(case):
    try:
        outcome = get_outcome(case)
    except AlqontrolError as error:
        place = {"line": error.line or 0, "column": error.column or 0}
        outcome = {"error": {"kind": error.kind.value, **place, "message": str(error)}}
    assert_same_values(EXPECTED[case["name"]], outcome, case["name"])


def test_every_expectation_is_of_a_case():
    assert sorted(EXPECTED) == sorted(case["name"] for case in CASES)


def assert_same_values(expected, actual, place):
    """Checks that two values are the same, but for the last digits of their numbers."""
    if isinstance(expected, dict):
        assert sorted(expected) == sorted(actual), place
        for key, value in expected.items():
            assert_same_values(value, actual[key], f"{place}, {key}")
    elif isinstance(expected, list):
        assert len(expected) == len(actual), place
        for index, value in enumerate(expected):
            assert_same_values(value, actual[index], f"{place}, {index}")
    elif isinstance(expected, float):
        assert actual == pytest.approx(expected, rel=0, abs=TOLERANCE), place
    else:
        assert expected == actual, place


def get_outcome(case):
    """Gives all that is known of a case, by name."""
    if "counts" in case:
        return describe_counts(dict(case["counts"]), case)

    unassigned = make_calls(start_circuit(case), case.get("calls", []))
    circuit = unassigned.assign_parameters(case.get("values", {}))
    outcome = write_programs(case)
    if "search" in case:
        outcome["optimal_num_iterations"] = alqontrol.optimal_num_iterations(**case["search"])
    if "calls_on_copy" in case:
        outcome["qasm_of_copy"] = make_calls(unassigned.copy(), case["calls_on_copy"]).to_qasm()
    if "combinations" in case:
        outcome["combinations"] = [combine(unassigned, item).to_qasm() for item in case["combinations"]]
    outcome |= describe_circuit(unassigned)
    if case.get("has_gradient"):
        outcome["gradient"] = alqontrol.get_gradient(unassigned, case["values"], make_observable(case))
    outcome |= draw_circuit(circuit, case) | measure_size(circuit)
    if "run" in case:
        outcome |= run_circuit(circuit, case)
    if case.get("has_state"):
        outcome |= describe_state(circuit, case)
    if case.get("has_expectation_value"):
        outcome["expectation_value"] = alqontrol.get_expectation_value(circuit, make_observable(case))
    if "measured" in case:
        outcome["counts_of_shots"] = list_pairs(alqontrol.get_counts_of_shots(circuit, case["measured"]))
    if "fit" in case:
        outcome["fitted"] = fit_circuit(circuit, case)
    return outcome


def write_programs(case):
    """Writes the program of the case, formatted and as OpenQASM 3, if it is asked for so."""
    outcome = {}
    if case.get("is_formatted"):
        outcome["formatted"] = alqontrol.format_qasm(case["qasm"])
    if case.get("is_converted"):
        outcome["converted"] = alqontrol.convert_qasm2(case["qasm"])
    return outcome


def start_circuit(case):
    if "qasm" in case:
        return QuantumCircuit.from_qasm(case["qasm"])
    if "qasm_file" in case:
        return QuantumCircuit.from_qasm_file(files.get_path(f"{FOLDER}/{case['qasm_file']}"))
    if "algorithm" in case:
        return make_algorithm(case["algorithm"])
    size = case["circuit"]
    return QuantumCircuit(size.get("qubits", 0), size.get("clbits", 0))


def make_algorithm(algorithm):
    options = dict(algorithm)
    name = options.pop("name")
    for key in ["unitary", "oracle", "state_preparation"]:
        if key in options:
            options[key] = QuantumCircuit.from_qasm(options[key])
    if name in ["adder", "multiplier"]:
        options["num_state_qubits"] = options.pop("num_qubits")
    elif name == "phase_estimation":
        options["num_evaluation_qubits"] = options.pop("num_qubits")
    elif name == "qaoa_ansatz":
        options["cost_operator"] = SparsePauliOp.from_list(options["cost_operator"])
    elif name == "prepare_state":
        options["amplitudes"] = [complex(real, imaginary) for real, imaginary in options["amplitudes"]]
    return getattr(alqontrol, name)(**options)


def make_calls(circuit, calls):
    for call in calls:
        make_call(circuit, call)
    return circuit


def make_call(circuit, call):
    method = call["method"]
    params, qubits, clbits = (call.get(key, []) for key in ["params", "qubits", "clbits"])
    if method in ["add_quantum_register", "add_classical_register"]:
        getattr(circuit, method)(call["size"], call["name"])
    elif method == "measure":
        circuit.measure(qubits, clbits)
    elif method == "delay":
        circuit.delay(params[0], qubits, call["unit"])
    elif method == "append":
        circuit.append(call["name"], params, qubits)
    else:
        getattr(circuit, method)(*params, *qubits)


def combine(circuit, combination):
    options = dict(combination)
    method = options.pop("method")
    if method == "compose":
        options["other"] = QuantumCircuit.from_qasm(options.pop("qasm"))
    return getattr(circuit, method)(**options)


def describe_circuit(circuit):
    return {
        "qasm": circuit.to_qasm(),
        "num_qubits": circuit.num_qubits,
        "num_clbits": circuit.num_clbits,
        "qregs": [[register.name, register.size] for register in circuit.qregs],
        "cregs": [[register.name, register.size] for register in circuit.cregs],
        "parameters": circuit.parameters,
    }


def make_observable(case):
    return SparsePauliOp.from_list(case["observable"])


def draw_circuit(circuit, case):
    return {
        "text": circuit.draw(),
        "svg": circuit.draw("svg"),
        "latex": circuit.draw("latex"),
        "drawings": [circuit.draw(**drawing) for drawing in case.get("drawings", [])],
    }


def measure_size(circuit):
    return {"depth": circuit.depth(), "size": circuit.size(), "count_ops": list_pairs(circuit.count_ops())}


def run_circuit(circuit, case):
    options = dict(case["run"])
    if "noise" in options:
        options["noise"] = make_noise(options["noise"])
    result = alqontrol.simulate(circuit, **options)
    return {"shots": result.shots, "seed": result.seed, **describe_counts(result.get_counts(), case)}


def make_noise(chances):
    chances = dict(chances)
    if "relaxation" in chances:
        chances["relaxation"] = Relaxation(**chances["relaxation"])
    return NoiseModel(**chances)


def describe_counts(counts, case):
    histogram = alqontrol.draw_histogram_svg(counts, **case.get("histogram", {}))
    outcome = {"counts": list_pairs(counts), "histogram": histogram}
    if "observable" in case:
        observable = make_observable(case)
        outcome |= describe_observable(observable)
        outcome["expectation_value_of_counts"] = alqontrol.get_expectation_value_of_counts(counts, observable)
    return outcome


def describe_observable(observable):
    terms = [list(term) for term in observable.to_list()]
    return {"observable": terms, "num_qubits_of_observable": observable.num_qubits}


def describe_state(circuit, case):
    state = alqontrol.get_statevector(circuit)
    outcome = {
        "amplitudes": [[amplitude.real, amplitude.imag] for amplitude in state.amplitudes()],
        "probabilities": state.probabilities(),
        "probabilities_dict": list_pairs(state.probabilities_dict()),
    }
    if "observable" in case:
        observable = make_observable(case)
        outcome |= describe_observable(observable)
        outcome["expectation_value_of_state"] = state.expectation_value(observable)
    return outcome


def fit_circuit(circuit, case):
    """Gives what a circuit is once it is fitted, without its program: its last digits differ between processors."""
    fit = case["fit"]
    target = make_target(fit)
    names = ["optimization_level", "initial_layout", "should_reset_qubits"]
    fitted = alqontrol.transpile(circuit, target, **{name: fit[name] for name in names if name in fit})
    outcome = {
        "qubits": target.qubits,
        "coupling_map": [list(pair) for pair in target.coupling_map],
        "initial_layout": fitted.initial_layout,
        "final_layout": fitted.final_layout,
        **measure_size(fitted.circuit),
    }
    if "run" in case:
        outcome |= run_circuit(fitted.circuit, case)
    return outcome


def make_target(fit):
    if "device_config" in fit:
        return Target.from_device_config(files.read(f"{FOLDER}/{fit['device_config']}"))
    return Target(fit["num_qubits"], fit["coupling_map"], fit["basis_gates"])


def list_pairs(counts):
    return [list(pair) for pair in counts.items()]
