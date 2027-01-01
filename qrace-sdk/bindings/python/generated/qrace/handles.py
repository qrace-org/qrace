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
#
# Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

"""The handles of the C ABI."""

from . import native
from .runtime import NativeHandle


class Backend(NativeHandle):
    """A quantum computer that a server knows."""

    FREE = native.qrace_backend_free
    IS_SHARED = True


class Backends(NativeHandle):
    """The quantum computers a server knew when it was asked."""

    FREE = native.qrace_backends_free
    IS_SHARED = True


class Bookings(NativeHandle):
    """The bookings a quantum computer had when it was asked."""

    FREE = native.qrace_bookings_free
    IS_SHARED = True


class Circuits(NativeHandle):
    """Circuits to be sent as one job."""

    FREE = native.qrace_circuits_free
    IS_SHARED = False


class Counts(NativeHandle):
    """A count for each key, in the order of the keys as text: how many shots measured each value
    of the bits, or how many of each operation a circuit has.
    """

    FREE = native.qrace_counts_free
    IS_SHARED = True


class DrawOptions(NativeHandle):
    """How a circuit is drawn.

    Each option is set by a function of its own, so that an option added later is one more
    function, and a caller of the ones there are is not changed.
    """

    FREE = native.qrace_draw_options_free
    IS_SHARED = False


class FittedCircuit(NativeHandle):
    """A circuit fitted to a device, and where its qubits are."""

    FREE = native.qrace_fitted_circuit_free
    IS_SHARED = True


class Gradient(NativeHandle):
    """How fast the value of an observable grows with each parameter of a circuit: a number a
    parameter.
    """

    FREE = native.qrace_gradient_free
    IS_SHARED = True


class HistogramOptions(NativeHandle):
    """How counts are drawn as SVG. Each option is set by a function of its own."""

    FREE = native.qrace_histogram_options_free
    IS_SHARED = False


class HistogramRuns(NativeHandle):
    """What several runs counted, each with its name, to be drawn in one chart."""

    FREE = native.qrace_histogram_runs_free
    IS_SHARED = False


class Instructions(NativeHandle):
    """The instructions of a circuit, or of one side of an `if`, in the order they are done."""

    FREE = native.qrace_instructions_free
    IS_SHARED = False


class Job(NativeHandle):
    """Circuits that were sent to a quantum computer."""

    FREE = native.qrace_job_free
    IS_SHARED = True


class JobData(NativeHandle):
    """All that a job measured, whatever its level: a point in the IQ plane of each shot, or the
    signal itself.
    """

    FREE = native.qrace_job_data_free
    IS_SHARED = True


class JobResult(NativeHandle):
    """What the circuits of a job measured."""

    FREE = native.qrace_job_result_free
    IS_SHARED = True


class LatexOptions(NativeHandle):
    """How a circuit is drawn as LaTeX. Each option is set by a function of its own."""

    FREE = native.qrace_latex_options_free
    IS_SHARED = False


class MeasuredBits(NativeHandle):
    """What each bit of a circuit was measured as in every shot, by the name of the bit."""

    FREE = native.qrace_measured_bits_free
    IS_SHARED = False


class MeasuredState(NativeHandle):
    """What some qubits of a state were measured as, and the state after that."""

    FREE = native.qrace_measured_state_free
    IS_SHARED = True


class NoiseModel(NativeHandle):
    """How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
    own.

    A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
    """

    FREE = native.qrace_noise_model_free
    IS_SHARED = False


class Projects(NativeHandle):
    """The projects a user had when the cloud was asked."""

    FREE = native.qrace_projects_free
    IS_SHARED = True


class Provider(NativeHandle):
    """A server that knows some quantum computers, and the token or the key it is asked with."""

    FREE = native.qrace_provider_free
    IS_SHARED = True


class QuantumCircuit(NativeHandle):
    """A quantum circuit: an OpenQASM 3 program, and what is added to it.

    A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
    of its place among the bits.
    """

    FREE = native.qrace_quantum_circuit_free
    IS_SHARED = False


class Requests(NativeHandle):
    """What a user had asked a cloud for when it was asked."""

    FREE = native.qrace_requests_free
    IS_SHARED = True


class RunOptions(NativeHandle):
    """How the circuits of a job are run."""

    FREE = native.qrace_run_options_free
    IS_SHARED = False


class SimulationOptions(NativeHandle):
    """What is asked of a simulation.

    Each option is set by a function of its own, so that an option added later is one more
    function, and a caller of the ones there are is not changed.
    """

    FREE = native.qrace_simulation_options_free
    IS_SHARED = False


class SimulationResult(NativeHandle):
    """What a simulation gives: its counts, and the shots and the seed it ran with."""

    FREE = native.qrace_simulation_result_free
    IS_SHARED = True


class SparsePauliOp(NativeHandle):
    """A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.

    A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
    count's key are and as Qiskit writes one.
    """

    FREE = native.qrace_sparse_pauli_op_free
    IS_SHARED = True


class Statevector(NativeHandle):
    """The state of the qubits of a circuit: an amplitude for each value they can have."""

    FREE = native.qrace_statevector_free
    IS_SHARED = True


class SvgOptions(NativeHandle):
    """How a circuit is drawn as SVG. Each option is set by a function of its own."""

    FREE = native.qrace_svg_options_free
    IS_SHARED = False


class Target(NativeHandle):
    """A device, as the transpiler sees it."""

    FREE = native.qrace_target_free
    IS_SHARED = True


class TranspileOptions(NativeHandle):
    """How a circuit is fitted to a device. Each option is set by a function of its own."""

    FREE = native.qrace_transpile_options_free
    IS_SHARED = False
