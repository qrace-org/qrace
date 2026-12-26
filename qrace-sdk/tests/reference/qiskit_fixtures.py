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

"""Writes what Qiskit works out for some circuits, for alqontrol's simulator to be compared with.

    uv run --python 3.13 --with qiskit==2.6.1 tests/reference/qiskit_fixtures.py

Each circuit is made with Qiskit and written as OpenQASM 3 by it. The fixtures have that program,
with the exact state it leaves, or with how likely each result is on noisy qubits.
"""

import json
import math
from pathlib import Path

import numpy as np
from qiskit import QuantumCircuit, qasm3
from qiskit.circuit.library import RYGate, get_standard_gate_name_mapping
from qiskit.circuit.random import random_circuit
from qiskit.quantum_info import DensityMatrix, Kraus, Statevector, SuperOp

REPOSITORY = Path(__file__).resolve().parents[2]
FIXTURES = REPOSITORY / "crates/simulation/simulator/tests/fixtures"
NUM_RANDOM_CIRCUITS = 40
# What is no gate, or is no unitary.
NOT_GATES = {"measure", "reset", "delay", "global_phase"}
DECIMALS = 12

X = np.array([[0, 1], [1, 0]])
Y = np.array([[0, -1j], [1j, 0]])
Z = np.array([[1, 0], [0, -1]])

NOISES = {
    "bit_flip": {"bit_flip": 0.05},
    "phase_flip": {"phase_flip": 0.08},
    "depolarizing": {"depolarizing": 0.06},
    "depolarizing_two_qubit": {"depolarizing_two_qubit": 0.1},
    "relaxation": {"t1": 50e-6, "t2": 30e-6, "gate_seconds": 2e-6},
    "relaxation_as_slow_as_can_be": {"t1": 20e-6, "t2": 40e-6, "gate_seconds": 1e-6},
    "readout": {"readout_0_as_1": 0.05, "readout_1_as_0": 0.2},
    "all": {
        "bit_flip": 0.01,
        "phase_flip": 0.02,
        "depolarizing": 0.03,
        "depolarizing_two_qubit": 0.04,
        "t1": 60e-6,
        "t2": 70e-6,
        "gate_seconds": 1e-6,
        "readout_0_as_1": 0.02,
        "readout_1_as_0": 0.03,
    },
}


def main() -> None:
    """Writes both files of fixtures."""
    random = np.random.default_rng(2026)
    write_fixtures("qiskit_states.json", get_state_cases(random))
    write_fixtures("qiskit_noise.json", get_noise_cases())


def write_fixtures(name: str, cases: list[dict]) -> None:
    """Writes some cases to a file, each on a line of its own."""
    lines = ",\n".join(json.dumps(case) for case in cases)
    (FIXTURES / name).write_text(f"[\n{lines}\n]\n")


def get_state_cases(random: np.random.Generator) -> list[dict]:
    """Gives a circuit for each standard gate of Qiskit, and some random ones."""
    cases = []
    for name in sorted(get_standard_gate_name_mapping()):
        if name not in NOT_GATES:
            cases.append(get_state_case(name, get_gate_circuit(name, random)))
    for seed in range(NUM_RANDOM_CIRCUITS):
        circuit = random_circuit(num_qubits=4, depth=8, max_operands=4, seed=seed)
        cases.append(get_state_case(f"random_{seed}", circuit))
    cases.append(get_open_control_case())
    return cases


def get_gate_circuit(name: str, random: np.random.Generator) -> QuantumCircuit:
    """Gives a circuit with one gate, on qubits in a state that shows all it does."""
    standard_gate = get_standard_gate_name_mapping()[name]
    angles = [round(angle, 3) for angle in random.uniform(-6, 6, len(standard_gate.params))]
    gate = type(standard_gate)(*angles) if angles else standard_gate
    circuit = QuantumCircuit(gate.num_qubits)
    for qubit in range(gate.num_qubits):
        circuit.ry(0.7 + 0.4 * qubit, qubit)
        circuit.rz(0.3 - 0.5 * qubit, qubit)
    # The last qubit first, so that a gate that mixes up its qubits is found out.
    circuit.append(gate, list(reversed(range(gate.num_qubits))))
    return circuit


def get_open_control_case() -> dict:
    """Gives a gate that is done where one control is at 0 and another at 1.

    Qiskit writes an open control as a gate between two of `x`, so the program is written by hand.
    """
    circuit = QuantumCircuit(3)
    circuit.ry(0.7, 0)
    circuit.ry(1.1, 1)
    circuit.ry(1.5, 2)
    program = qasm3.dumps(circuit) + "negctrl @ ctrl @ ry(0.9) q[0], q[2], q[1];\n"
    # The first control is the last digit: 0 for qubit 0, and 1 for qubit 2.
    circuit.append(RYGate(0.9).control(2, ctrl_state="10"), [0, 2, 1])
    return get_state_case("open_control", circuit) | {"program": program}


def get_state_case(name: str, circuit: QuantumCircuit) -> dict:
    """Gives the program of a circuit and the state it leaves."""
    amplitudes = Statevector(circuit).data
    pairs = [[round(a.real, DECIMALS), round(a.imag, DECIMALS)] for a in amplitudes]
    return {"name": name, "program": qasm3.dumps(circuit), "amplitudes": pairs}


def get_noise_cases() -> list[dict]:
    """Gives one circuit under each kind of noise."""
    circuit = get_uneven_circuit()
    measured = circuit.copy()
    measured.measure_all()
    cases = []
    for name, noise in NOISES.items():
        cases.append(
            {
                "name": name,
                "program": qasm3.dumps(measured),
                "noise": noise,
                "probabilities": get_noisy_probabilities(circuit, noise),
            }
        )
    return cases


def get_uneven_circuit() -> QuantumCircuit:
    """Gives a circuit whose values are not as likely as one another, so that each error shows."""
    circuit = QuantumCircuit(3)
    circuit.ry(0.9, 0)
    circuit.ry(1.2, 1)
    circuit.cx(0, 1)
    circuit.delay(10, 1, unit="us")
    circuit.ry(-0.8, 1)
    circuit.rx(0.7, 2)
    circuit.cx(1, 2)
    circuit.ry(1.1, 0)
    circuit.sx(2)
    return circuit


def get_noisy_probabilities(circuit: QuantumCircuit, noise: dict) -> list[float]:
    """Gives how likely each value of the qubits is, where each gate has an error after it."""
    state = DensityMatrix.from_label("0" * circuit.num_qubits)
    for instruction in circuit.data:
        qubits = [circuit.find_bit(qubit).index for qubit in instruction.qubits]
        if instruction.name == "delay":
            seconds = instruction.operation.duration * 1e-6
            channels = [get_relaxation(noise, seconds)]
        else:
            state = state.evolve(instruction.operation, qubits)
            channels = get_gate_errors(noise, len(qubits))
        for channel in channels:
            for qubit in qubits:
                state = state.evolve(channel, [qubit])
    probabilities = state.probabilities()
    for qubit in range(circuit.num_qubits):
        probabilities = misread(probabilities, qubit, noise)
    return [round(float(probability), DECIMALS) for probability in probabilities]


def get_gate_errors(noise: dict, num_qubits: int) -> list[SuperOp]:
    """Gives what may go wrong with each qubit of a gate, in turn."""
    strength = "depolarizing" if num_qubits == 1 else "depolarizing_two_qubit"
    depolarizing = noise.get(strength, 0) / 3
    return [
        get_pauli_error([(X, noise.get("bit_flip", 0))]),
        get_pauli_error([(Z, noise.get("phase_flip", 0))]),
        get_pauli_error([(X, depolarizing), (Y, depolarizing), (Z, depolarizing)]),
        get_relaxation(noise, noise.get("gate_seconds", 0)),
    ]


def get_pauli_error(errors: list[tuple[np.ndarray, float]]) -> SuperOp:
    """Gives the channel that applies each matrix with its chance."""
    no_error = 1 - sum(chance for _, chance in errors)
    operators = [math.sqrt(no_error) * np.eye(2)]
    operators += [math.sqrt(chance) * matrix for matrix, chance in errors]
    return SuperOp(Kraus(operators))


def get_relaxation(noise: dict, seconds: float) -> SuperOp:
    """Gives the channel by which a qubit falls to 0 as T1 says, and its phase fades as T2 says."""
    if "t1" not in noise:
        return SuperOp(np.eye(4))
    still_one = math.exp(-seconds / noise["t1"])
    still_in_phase = math.exp(-seconds / noise["t2"])
    # On the density matrix as a column: 00, 10, 01 and 11.
    return SuperOp(
        np.array(
            [
                [1, 0, 0, 1 - still_one],
                [0, still_in_phase, 0, 0],
                [0, 0, still_in_phase, 0],
                [0, 0, 0, still_one],
            ]
        )
    )


def misread(probabilities: np.ndarray, qubit: int, noise: dict) -> np.ndarray:
    """Gives the probabilities of what is read, where one qubit may be read wrongly."""
    read = np.zeros_like(probabilities)
    for value, probability in enumerate(probabilities):
        is_one = value >> qubit & 1
        chance = noise.get("readout_1_as_0" if is_one else "readout_0_as_1", 0)
        read[value] += (1 - chance) * probability
        read[value ^ 1 << qubit] += chance * probability
    return read


if __name__ == "__main__":
    main()
