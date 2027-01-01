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

"""Quantum circuits on OpenQASM 3: built, drawn, simulated and fitted to a device, with Qiskit's names."""

from pkgutil import extend_path

# qrace.control, qrace.twin and qrace.tuner may be installed in other folders than this one.
__path__ = extend_path(__path__, __name__)

from qrace._layer.api import VERSION as __version__
from qrace.algorithms import (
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
from qrace.booking import Booking, BookingRules
from qrace.circuit import QuantumCircuit, Register
from qrace.counts import (
    draw_histogram_of_runs_svg,
    draw_histogram_svg,
    get_counts_of_shots,
    get_expectation_value_of_counts,
)
from qrace.errors import ErrorKind, QraceError
from qrace.instructions import Condition, Instruction
from qrace.observable import SparsePauliOp
from qrace.project import Project, Request, RequestStatus
from qrace.provider import (
    Backend,
    Job,
    JobData,
    JobResult,
    JobStatus,
    MeasLevel,
    MeasReturnType,
    Measurement,
    Provider,
)
from qrace.qasm import convert_qasm2, format_qasm
from qrace.simulation import (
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
from qrace.statevector import Statevector
from qrace.transpiler import FittedCircuit, Target, transpile

__all__ = [
    "Backend",
    "Booking",
    "BookingRules",
    "Condition",
    "ErrorKind",
    "FittedCircuit",
    "Instruction",
    "Job",
    "JobData",
    "JobResult",
    "JobStatus",
    "LocalNoise",
    "MeasLevel",
    "MeasReturnType",
    "Measurement",
    "NoiseModel",
    "Project",
    "Provider",
    "QraceError",
    "QuantumCircuit",
    "Register",
    "Relaxation",
    "Request",
    "RequestStatus",
    "SimulationResult",
    "SparsePauliOp",
    "Statevector",
    "Target",
    "__version__",
    "adder",
    "convert_qasm2",
    "draw_histogram_of_runs_svg",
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
