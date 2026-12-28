// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

#pragma once

#include <memory>

#include <alqontrol.h>

namespace alqontrol::generated {

struct FreeBackend {
    void operator()(::AlqBackend* pointer) const {
        ::alq_backend_free(pointer);
    }
};

/// A quantum computer that a server knows.
using Backend = std::unique_ptr<::AlqBackend, FreeBackend>;

struct FreeBackends {
    void operator()(::AlqBackends* pointer) const {
        ::alq_backends_free(pointer);
    }
};

/// The quantum computers a server knew when it was asked.
using Backends = std::unique_ptr<::AlqBackends, FreeBackends>;

struct FreeCircuits {
    void operator()(::AlqCircuits* pointer) const {
        ::alq_circuits_free(pointer);
    }
};

/// Circuits to be sent as one job.
using Circuits = std::unique_ptr<::AlqCircuits, FreeCircuits>;

struct FreeCounts {
    void operator()(::AlqCounts* pointer) const {
        ::alq_counts_free(pointer);
    }
};

/// A count for each key, in the order of the keys as text: how many shots measured each value
/// of the bits, or how many of each operation a circuit has.
using Counts = std::unique_ptr<::AlqCounts, FreeCounts>;

struct FreeDrawOptions {
    void operator()(::AlqDrawOptions* pointer) const {
        ::alq_draw_options_free(pointer);
    }
};

/// How a circuit is drawn.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
using DrawOptions = std::unique_ptr<::AlqDrawOptions, FreeDrawOptions>;

struct FreeFittedCircuit {
    void operator()(::AlqFittedCircuit* pointer) const {
        ::alq_fitted_circuit_free(pointer);
    }
};

/// A circuit fitted to a device, and where its qubits are.
using FittedCircuit = std::unique_ptr<::AlqFittedCircuit, FreeFittedCircuit>;

struct FreeGradient {
    void operator()(::AlqGradient* pointer) const {
        ::alq_gradient_free(pointer);
    }
};

/// How fast the value of an observable grows with each parameter of a circuit: a number a
/// parameter.
using Gradient = std::unique_ptr<::AlqGradient, FreeGradient>;

struct FreeHistogramOptions {
    void operator()(::AlqHistogramOptions* pointer) const {
        ::alq_histogram_options_free(pointer);
    }
};

/// How counts are drawn as SVG. Each option is set by a function of its own.
using HistogramOptions = std::unique_ptr<::AlqHistogramOptions, FreeHistogramOptions>;

struct FreeInstructions {
    void operator()(::AlqInstructions* pointer) const {
        ::alq_instructions_free(pointer);
    }
};

/// The instructions of a circuit, or of one side of an `if`, in the order they are done.
using Instructions = std::unique_ptr<::AlqInstructions, FreeInstructions>;

struct FreeJob {
    void operator()(::AlqJob* pointer) const {
        ::alq_job_free(pointer);
    }
};

/// Circuits that were sent to a quantum computer.
using Job = std::unique_ptr<::AlqJob, FreeJob>;

struct FreeJobResult {
    void operator()(::AlqJobResult* pointer) const {
        ::alq_job_result_free(pointer);
    }
};

/// What the circuits of a job measured.
using JobResult = std::unique_ptr<::AlqJobResult, FreeJobResult>;

struct FreeLatexOptions {
    void operator()(::AlqLatexOptions* pointer) const {
        ::alq_latex_options_free(pointer);
    }
};

/// How a circuit is drawn as LaTeX. Each option is set by a function of its own.
using LatexOptions = std::unique_ptr<::AlqLatexOptions, FreeLatexOptions>;

struct FreeMeasuredBits {
    void operator()(::AlqMeasuredBits* pointer) const {
        ::alq_measured_bits_free(pointer);
    }
};

/// What each bit of a circuit was measured as in every shot, by the name of the bit.
using MeasuredBits = std::unique_ptr<::AlqMeasuredBits, FreeMeasuredBits>;

struct FreeMeasuredState {
    void operator()(::AlqMeasuredState* pointer) const {
        ::alq_measured_state_free(pointer);
    }
};

/// What some qubits of a state were measured as, and the state after that.
using MeasuredState = std::unique_ptr<::AlqMeasuredState, FreeMeasuredState>;

struct FreeNoiseModel {
    void operator()(::AlqNoiseModel* pointer) const {
        ::alq_noise_model_free(pointer);
    }
};

/// How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
/// own.
///
/// A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
using NoiseModel = std::unique_ptr<::AlqNoiseModel, FreeNoiseModel>;

struct FreeProvider {
    void operator()(::AlqProvider* pointer) const {
        ::alq_provider_free(pointer);
    }
};

/// A server that knows some quantum computers, and the token or the key it is asked with.
using Provider = std::unique_ptr<::AlqProvider, FreeProvider>;

struct FreeQuantumCircuit {
    void operator()(::AlqQuantumCircuit* pointer) const {
        ::alq_quantum_circuit_free(pointer);
    }
};

/// A quantum circuit: an OpenQASM 3 program, and what is added to it.
///
/// A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
/// of its place among the bits.
using QuantumCircuit = std::unique_ptr<::AlqQuantumCircuit, FreeQuantumCircuit>;

struct FreeRunOptions {
    void operator()(::AlqRunOptions* pointer) const {
        ::alq_run_options_free(pointer);
    }
};

/// How the circuits of a job are run.
using RunOptions = std::unique_ptr<::AlqRunOptions, FreeRunOptions>;

struct FreeSimulationOptions {
    void operator()(::AlqSimulationOptions* pointer) const {
        ::alq_simulation_options_free(pointer);
    }
};

/// What is asked of a simulation.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
using SimulationOptions = std::unique_ptr<::AlqSimulationOptions, FreeSimulationOptions>;

struct FreeSimulationResult {
    void operator()(::AlqSimulationResult* pointer) const {
        ::alq_simulation_result_free(pointer);
    }
};

/// What a simulation gives: its counts, and the shots and the seed it ran with.
using SimulationResult = std::unique_ptr<::AlqSimulationResult, FreeSimulationResult>;

struct FreeSparsePauliOp {
    void operator()(::AlqSparsePauliOp* pointer) const {
        ::alq_sparse_pauli_op_free(pointer);
    }
};

/// A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.
///
/// A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
/// count's key are and as Qiskit writes one.
using SparsePauliOp = std::unique_ptr<::AlqSparsePauliOp, FreeSparsePauliOp>;

struct FreeStatevector {
    void operator()(::AlqStatevector* pointer) const {
        ::alq_statevector_free(pointer);
    }
};

/// The state of the qubits of a circuit: an amplitude for each value they can have.
using Statevector = std::unique_ptr<::AlqStatevector, FreeStatevector>;

struct FreeSvgOptions {
    void operator()(::AlqSvgOptions* pointer) const {
        ::alq_svg_options_free(pointer);
    }
};

/// How a circuit is drawn as SVG. Each option is set by a function of its own.
using SvgOptions = std::unique_ptr<::AlqSvgOptions, FreeSvgOptions>;

struct FreeTarget {
    void operator()(::AlqTarget* pointer) const {
        ::alq_target_free(pointer);
    }
};

/// A device, as the transpiler sees it.
using Target = std::unique_ptr<::AlqTarget, FreeTarget>;

struct FreeTranspileOptions {
    void operator()(::AlqTranspileOptions* pointer) const {
        ::alq_transpile_options_free(pointer);
    }
};

/// How a circuit is fitted to a device. Each option is set by a function of its own.
using TranspileOptions = std::unique_ptr<::AlqTranspileOptions, FreeTranspileOptions>;

}  // namespace alqontrol::generated
