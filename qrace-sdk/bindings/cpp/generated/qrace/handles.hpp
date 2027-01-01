// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

#pragma once

#include <memory>

#include <qrace.h>

namespace qrace::generated {

struct FreeBackend {
    void operator()(::QraceBackend* pointer) const {
        ::qrace_backend_free(pointer);
    }
};

/// A quantum computer that a server knows.
using Backend = std::unique_ptr<::QraceBackend, FreeBackend>;

struct FreeBackends {
    void operator()(::QraceBackends* pointer) const {
        ::qrace_backends_free(pointer);
    }
};

/// The quantum computers a server knew when it was asked.
using Backends = std::unique_ptr<::QraceBackends, FreeBackends>;

struct FreeBookings {
    void operator()(::QraceBookings* pointer) const {
        ::qrace_bookings_free(pointer);
    }
};

/// The bookings a quantum computer had when it was asked.
using Bookings = std::unique_ptr<::QraceBookings, FreeBookings>;

struct FreeCircuits {
    void operator()(::QraceCircuits* pointer) const {
        ::qrace_circuits_free(pointer);
    }
};

/// Circuits to be sent as one job.
using Circuits = std::unique_ptr<::QraceCircuits, FreeCircuits>;

struct FreeCounts {
    void operator()(::QraceCounts* pointer) const {
        ::qrace_counts_free(pointer);
    }
};

/// A count for each key, in the order of the keys as text: how many shots measured each value
/// of the bits, or how many of each operation a circuit has.
using Counts = std::unique_ptr<::QraceCounts, FreeCounts>;

struct FreeDrawOptions {
    void operator()(::QraceDrawOptions* pointer) const {
        ::qrace_draw_options_free(pointer);
    }
};

/// How a circuit is drawn.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
using DrawOptions = std::unique_ptr<::QraceDrawOptions, FreeDrawOptions>;

struct FreeFittedCircuit {
    void operator()(::QraceFittedCircuit* pointer) const {
        ::qrace_fitted_circuit_free(pointer);
    }
};

/// A circuit fitted to a device, and where its qubits are.
using FittedCircuit = std::unique_ptr<::QraceFittedCircuit, FreeFittedCircuit>;

struct FreeGradient {
    void operator()(::QraceGradient* pointer) const {
        ::qrace_gradient_free(pointer);
    }
};

/// How fast the value of an observable grows with each parameter of a circuit: a number a
/// parameter.
using Gradient = std::unique_ptr<::QraceGradient, FreeGradient>;

struct FreeHistogramOptions {
    void operator()(::QraceHistogramOptions* pointer) const {
        ::qrace_histogram_options_free(pointer);
    }
};

/// How counts are drawn as SVG. Each option is set by a function of its own.
using HistogramOptions = std::unique_ptr<::QraceHistogramOptions, FreeHistogramOptions>;

struct FreeHistogramRuns {
    void operator()(::QraceHistogramRuns* pointer) const {
        ::qrace_histogram_runs_free(pointer);
    }
};

/// What several runs counted, each with its name, to be drawn in one chart.
using HistogramRuns = std::unique_ptr<::QraceHistogramRuns, FreeHistogramRuns>;

struct FreeInstructions {
    void operator()(::QraceInstructions* pointer) const {
        ::qrace_instructions_free(pointer);
    }
};

/// The instructions of a circuit, or of one side of an `if`, in the order they are done.
using Instructions = std::unique_ptr<::QraceInstructions, FreeInstructions>;

struct FreeJob {
    void operator()(::QraceJob* pointer) const {
        ::qrace_job_free(pointer);
    }
};

/// Circuits that were sent to a quantum computer.
using Job = std::unique_ptr<::QraceJob, FreeJob>;

struct FreeJobData {
    void operator()(::QraceJobData* pointer) const {
        ::qrace_job_data_free(pointer);
    }
};

/// All that a job measured, whatever its level: a point in the IQ plane of each shot, or the
/// signal itself.
using JobData = std::unique_ptr<::QraceJobData, FreeJobData>;

struct FreeJobResult {
    void operator()(::QraceJobResult* pointer) const {
        ::qrace_job_result_free(pointer);
    }
};

/// What the circuits of a job measured.
using JobResult = std::unique_ptr<::QraceJobResult, FreeJobResult>;

struct FreeLatexOptions {
    void operator()(::QraceLatexOptions* pointer) const {
        ::qrace_latex_options_free(pointer);
    }
};

/// How a circuit is drawn as LaTeX. Each option is set by a function of its own.
using LatexOptions = std::unique_ptr<::QraceLatexOptions, FreeLatexOptions>;

struct FreeMeasuredBits {
    void operator()(::QraceMeasuredBits* pointer) const {
        ::qrace_measured_bits_free(pointer);
    }
};

/// What each bit of a circuit was measured as in every shot, by the name of the bit.
using MeasuredBits = std::unique_ptr<::QraceMeasuredBits, FreeMeasuredBits>;

struct FreeMeasuredState {
    void operator()(::QraceMeasuredState* pointer) const {
        ::qrace_measured_state_free(pointer);
    }
};

/// What some qubits of a state were measured as, and the state after that.
using MeasuredState = std::unique_ptr<::QraceMeasuredState, FreeMeasuredState>;

struct FreeNoiseModel {
    void operator()(::QraceNoiseModel* pointer) const {
        ::qrace_noise_model_free(pointer);
    }
};

/// How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
/// own.
///
/// A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
using NoiseModel = std::unique_ptr<::QraceNoiseModel, FreeNoiseModel>;

struct FreeProjects {
    void operator()(::QraceProjects* pointer) const {
        ::qrace_projects_free(pointer);
    }
};

/// The projects a user had when the cloud was asked.
using Projects = std::unique_ptr<::QraceProjects, FreeProjects>;

struct FreeProvider {
    void operator()(::QraceProvider* pointer) const {
        ::qrace_provider_free(pointer);
    }
};

/// A server that knows some quantum computers, and the token or the key it is asked with.
using Provider = std::unique_ptr<::QraceProvider, FreeProvider>;

struct FreeQuantumCircuit {
    void operator()(::QraceQuantumCircuit* pointer) const {
        ::qrace_quantum_circuit_free(pointer);
    }
};

/// A quantum circuit: an OpenQASM 3 program, and what is added to it.
///
/// A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
/// of its place among the bits.
using QuantumCircuit = std::unique_ptr<::QraceQuantumCircuit, FreeQuantumCircuit>;

struct FreeRequests {
    void operator()(::QraceRequests* pointer) const {
        ::qrace_requests_free(pointer);
    }
};

/// What a user had asked a cloud for when it was asked.
using Requests = std::unique_ptr<::QraceRequests, FreeRequests>;

struct FreeRunOptions {
    void operator()(::QraceRunOptions* pointer) const {
        ::qrace_run_options_free(pointer);
    }
};

/// How the circuits of a job are run.
using RunOptions = std::unique_ptr<::QraceRunOptions, FreeRunOptions>;

struct FreeSimulationOptions {
    void operator()(::QraceSimulationOptions* pointer) const {
        ::qrace_simulation_options_free(pointer);
    }
};

/// What is asked of a simulation.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
using SimulationOptions = std::unique_ptr<::QraceSimulationOptions, FreeSimulationOptions>;

struct FreeSimulationResult {
    void operator()(::QraceSimulationResult* pointer) const {
        ::qrace_simulation_result_free(pointer);
    }
};

/// What a simulation gives: its counts, and the shots and the seed it ran with.
using SimulationResult = std::unique_ptr<::QraceSimulationResult, FreeSimulationResult>;

struct FreeSparsePauliOp {
    void operator()(::QraceSparsePauliOp* pointer) const {
        ::qrace_sparse_pauli_op_free(pointer);
    }
};

/// A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.
///
/// A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
/// count's key are and as Qiskit writes one.
using SparsePauliOp = std::unique_ptr<::QraceSparsePauliOp, FreeSparsePauliOp>;

struct FreeStatevector {
    void operator()(::QraceStatevector* pointer) const {
        ::qrace_statevector_free(pointer);
    }
};

/// The state of the qubits of a circuit: an amplitude for each value they can have.
using Statevector = std::unique_ptr<::QraceStatevector, FreeStatevector>;

struct FreeSvgOptions {
    void operator()(::QraceSvgOptions* pointer) const {
        ::qrace_svg_options_free(pointer);
    }
};

/// How a circuit is drawn as SVG. Each option is set by a function of its own.
using SvgOptions = std::unique_ptr<::QraceSvgOptions, FreeSvgOptions>;

struct FreeTarget {
    void operator()(::QraceTarget* pointer) const {
        ::qrace_target_free(pointer);
    }
};

/// A device, as the transpiler sees it.
using Target = std::unique_ptr<::QraceTarget, FreeTarget>;

struct FreeTranspileOptions {
    void operator()(::QraceTranspileOptions* pointer) const {
        ::qrace_transpile_options_free(pointer);
    }
};

/// How a circuit is fitted to a device. Each option is set by a function of its own.
using TranspileOptions = std::unique_ptr<::QraceTranspileOptions, FreeTranspileOptions>;

}  // namespace qrace::generated
