# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Gate-level circuits and jobs, the seed they run on, and the unitaries of the gates of a circuit's schedule"""

import uuid
from typing import Any, Dict, List, Mapping, Optional, Sequence

import numpy as np
import toml

from tests.utils.env import TEST_SYSTEM_SEED_FILE

# frequencies within reach of the dummy hardware config's local oscillators, which the
# test seed's q13 and q14 are not, and a coupler of q12 and q13 whose CZ plays a pulse
REACHABLE_QUBIT_FREQUENCIES = {"q13": 5.2e9, "q14": 4.7e9}
REACHABLE_READOUT_FREQUENCIES = {"q13": 7.2e9, "q14": 7.1e9}
PLAYED_COUPLER = {
    "frequency": 4.0e9,
    "cz_pulse_amplitude": 0.1,
    "cz_pulse_duration_before": 8e-9,
    "cz_pulse_duration_rise": 24e-9,
    "cz_pulse_duration_constant": 200e-9,
}
_IDENTITY = np.eye(2, dtype=complex)
_PAULI_X = np.array([[0, 1], [1, 0]], dtype=complex)
_PAULI_Y = np.array([[0, -1j], [1j, 0]], dtype=complex)
_PAULI_Z = np.array([[1, 0], [0, -1]], dtype=complex)


def get_qasm(body: str, num_clbits: int) -> str:
    """Gets an OpenQASM 3 program of the body, as qiskit 2's qasm3.dumps writes one

    Args:
        body: the program's statements, on physical qubits like $0
        num_clbits: the size of its classical register c

    Returns:
        the program
    """
    clbits = f"bit[{num_clbits}] c;\n" if num_clbits else ""
    return f'OPENQASM 3.0;\ninclude "stdgates.inc";\n{clbits}{body}\n'


def get_circuit(name: str, body: str, num_clbits: int) -> Dict[str, Any]:
    """Gets a circuit of a gate-level job's payload

    Args:
        name: the circuit's name
        body: the OpenQASM 3 statements of the circuit
        num_clbits: the number of its classical bits

    Returns:
        the circuit, as uploaded
    """
    return {
        "name": name,
        "qasm": get_qasm(body, num_clbits),
        "num_clbits": num_clbits,
        "metadata": {},
    }


def get_circuit_job(
    circuits: List[Dict[str, Any]],
    shots: int = 100,
    meas_level: int = 2,
    meas_return: str = "single",
    job_id: Optional[str] = None,
) -> Dict[str, Any]:
    """Gets a gate-level job file, as the SDK uploads it

    Args:
        circuits: the circuits of the job
        shots: the number of shots
        meas_level: 1 for IQ points, 2 for discriminated shots
        meas_return: "single" or "avg"
        job_id: the job's id; a new one if None

    Returns:
        the job file's content
    """
    return {
        "job_id": job_id or f"{uuid.uuid4()}",
        "params": {
            "circuits": circuits,
            "shots": shots,
            "meas_level": meas_level,
            "meas_return": meas_return,
        },
    }


def get_gate_level_seed() -> Dict[str, Any]:
    """Gets the test seed, its qubits' frequencies reachable on the dummy clusters and its
    first coupler, of q12 and q13, calibrated

    Returns:
        the seed, as toml loads it
    """
    seed = toml.load(TEST_SYSTEM_SEED_FILE)
    calibration = seed["calibration_config"]
    for qubit in calibration["qubit"]:
        qubit["frequency"] = REACHABLE_QUBIT_FREQUENCIES.get(
            qubit["id"], qubit["frequency"]
        )
    for resonator in calibration["readout_resonator"]:
        resonator["frequency"] = REACHABLE_READOUT_FREQUENCIES.get(
            resonator["id"], resonator["frequency"]
        )
    calibration["coupler"][0].update(PLAYED_COUPLER)
    return seed


def get_unitary(
    operations: Sequence[Mapping[str, Any]], qubit_names: Sequence[str]
) -> np.ndarray:
    """Gets the unitary of the gates of a schedule, qubit 0 the least significant as in
    qiskit

    Args:
        operations: the operations of rfqontrol's schedule, as its to_dict gives them:
            Rxy, Rz and CZ gates, among idles
        qubit_names: the element name of each qubit, in the order of the qubits

    Returns:
        the unitary of the gates applied in order
    """
    unitary = np.eye(2 ** len(qubit_names), dtype=complex)
    for operation in operations:
        if operation["name"] != "IdlePulse":
            unitary = _get_gate_unitary(operation, list(qubit_names)) @ unitary
    return unitary


def get_operator(
    matrix: np.ndarray, qubits: Sequence[int], num_qubits: int
) -> np.ndarray:
    """Gets the unitary of a gate's matrix on the qubits, the others left alone, qubit 0 the
    least significant as in get_unitary

    Args:
        matrix: the gate's matrix, its first qubit the most significant, as a controlled
            gate is written with its control first
        qubits: the qubits it acts on, in the order of its matrix
        num_qubits: the number of qubits of the circuit

    Returns:
        the unitary
    """
    width = len(qubits)
    unitary = np.zeros((2**num_qubits, 2**num_qubits), dtype=complex)
    for column in range(2**num_qubits):
        sub_column = sum(
            ((column >> qubit) & 1) << (width - 1 - position)
            for position, qubit in enumerate(qubits)
        )
        for sub_row in range(2**width):
            row = column
            for position, qubit in enumerate(qubits):
                bit = (sub_row >> (width - 1 - position)) & 1
                row = (row & ~(1 << qubit)) | (bit << qubit)
            unitary[row, column] += matrix[sub_row, sub_column]
    return unitary


def is_equal_up_to_phase(first: np.ndarray, second: np.ndarray) -> bool:
    """Whether two unitaries differ by a global phase at most

    Args:
        first: one unitary
        second: the other

    Returns:
        True if one is the other times a phase
    """
    overlap = np.trace(first.conj().T @ second)
    if abs(overlap) < 1e-9:
        return False
    phase = overlap / abs(overlap)
    return np.allclose(first * phase, second, atol=1e-9)


def _get_gate_unitary(gate: Mapping[str, Any], qubit_names: List[str]) -> np.ndarray:
    """Gets the unitary of one gate, its angles in degrees, on all the qubits"""
    num_qubits = len(qubit_names)
    if gate["name"] == "CZ":
        control, target = map(qubit_names.index, (gate["qC"], gate["qT"]))
        diagonal = [
            -1 if (index >> control) & 1 and (index >> target) & 1 else 1
            for index in range(2**num_qubits)
        ]
        return np.diag(diagonal).astype(complex)

    theta = np.deg2rad(gate["theta"])
    if gate["name"] == "Rz":
        single = np.diag([np.exp(-0.5j * theta), np.exp(0.5j * theta)])
    elif gate["name"] == "Rxy":
        phi = np.deg2rad(gate["phi"])
        axis = np.cos(phi) * _PAULI_X + np.sin(phi) * _PAULI_Y
        single = np.cos(theta / 2) * _IDENTITY - 1j * np.sin(theta / 2) * axis
    else:
        raise TypeError(f"{gate} has no unitary")
    return _get_unitary_on_qubit(single, qubit_names.index(gate["qubit"]), num_qubits)


def _get_unitary_on_qubit(
    single: np.ndarray, qubit: int, num_qubits: int
) -> np.ndarray:
    """Gets the unitary of a single-qubit unitary on the qubit, the others left alone"""
    factors = [_IDENTITY] * num_qubits
    factors[num_qubits - 1 - qubit] = single
    unitary = factors[0]
    for factor in factors[1:]:
        unitary = np.kron(unitary, factor)
    return unitary
