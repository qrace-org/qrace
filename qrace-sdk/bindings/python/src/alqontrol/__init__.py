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

"""Quantum circuits on OpenQASM 3: built, drawn, simulated and fitted to a device, with Qiskit's names."""

from alqontrol._layer.api import VERSION as __version__
from alqontrol.algorithms import (
    adder,
    efficient_su2,
    grover_operator,
    grover_oracle,
    multiplier,
    optimal_num_iterations,
    phase_estimation,
    prepare_state,
    qaoa_ansatz,
    qft,
    real_amplitudes,
)
from alqontrol.circuit import QuantumCircuit, Register
from alqontrol.counts import draw_histogram_svg, get_counts_of_shots, get_expectation_value_of_counts
from alqontrol.errors import AlqontrolError, ErrorKind
from alqontrol.instructions import Condition, Instruction
from alqontrol.observable import SparsePauliOp
from alqontrol.provider import Backend, Job, JobResult, JobStatus, Provider
from alqontrol.qasm import convert_qasm2, format_qasm
from alqontrol.simulation import (
    LocalNoise,
    NoiseModel,
    Relaxation,
    SimulationResult,
    estimate_expectation_value,
    get_expectation_value,
    get_gradient,
    get_statevector,
    simulate,
)
from alqontrol.statevector import Statevector
from alqontrol.transpiler import FittedCircuit, Target, transpile

__all__ = [
    "AlqontrolError",
    "Backend",
    "Condition",
    "ErrorKind",
    "FittedCircuit",
    "Instruction",
    "Job",
    "JobResult",
    "JobStatus",
    "LocalNoise",
    "NoiseModel",
    "Provider",
    "QuantumCircuit",
    "Register",
    "Relaxation",
    "SimulationResult",
    "SparsePauliOp",
    "Statevector",
    "Target",
    "__version__",
    "adder",
    "convert_qasm2",
    "draw_histogram_svg",
    "efficient_su2",
    "estimate_expectation_value",
    "format_qasm",
    "get_counts_of_shots",
    "get_expectation_value",
    "get_expectation_value_of_counts",
    "get_gradient",
    "get_statevector",
    "grover_operator",
    "grover_oracle",
    "multiplier",
    "optimal_num_iterations",
    "phase_estimation",
    "prepare_state",
    "qaoa_ansatz",
    "qft",
    "real_amplitudes",
    "simulate",
    "transpile",
]
