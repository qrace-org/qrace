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

import 'dart:ffi';

import 'native.dart' as native;
import 'runtime.dart';

/// A quantum computer that a server knows.
final class Backend extends NativeHandle {
  Backend(int address) : super(address, _finalizer, native.backendFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_backend_free'));
}

/// The quantum computers a server knew when it was asked.
final class Backends extends NativeHandle {
  Backends(int address) : super(address, _finalizer, native.backendsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_backends_free'));
}

/// The bookings a quantum computer had when it was asked.
final class Bookings extends NativeHandle {
  Bookings(int address) : super(address, _finalizer, native.bookingsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_bookings_free'));
}

/// Circuits to be sent as one job.
final class Circuits extends NativeHandle {
  Circuits(int address) : super(address, _finalizer, native.circuitsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_circuits_free'));
}

/// A count for each key, in the order of the keys as text: how many shots measured each value
/// of the bits, or how many of each operation a circuit has.
final class Counts extends NativeHandle {
  Counts(int address) : super(address, _finalizer, native.countsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_counts_free'));
}

/// How a circuit is drawn.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
final class DrawOptions extends NativeHandle {
  DrawOptions(int address) : super(address, _finalizer, native.drawOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_draw_options_free'));
}

/// A circuit fitted to a device, and where its qubits are.
final class FittedCircuit extends NativeHandle {
  FittedCircuit(int address) : super(address, _finalizer, native.fittedCircuitFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_fitted_circuit_free'));
}

/// How fast the value of an observable grows with each parameter of a circuit: a number a
/// parameter.
final class Gradient extends NativeHandle {
  Gradient(int address) : super(address, _finalizer, native.gradientFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_gradient_free'));
}

/// How counts are drawn as SVG. Each option is set by a function of its own.
final class HistogramOptions extends NativeHandle {
  HistogramOptions(int address) : super(address, _finalizer, native.histogramOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_histogram_options_free'));
}

/// What several runs counted, each with its name, to be drawn in one chart.
final class HistogramRuns extends NativeHandle {
  HistogramRuns(int address) : super(address, _finalizer, native.histogramRunsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_histogram_runs_free'));
}

/// The instructions of a circuit, or of one side of an `if`, in the order they are done.
final class Instructions extends NativeHandle {
  Instructions(int address) : super(address, _finalizer, native.instructionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_instructions_free'));
}

/// Circuits that were sent to a quantum computer.
final class Job extends NativeHandle {
  Job(int address) : super(address, _finalizer, native.jobFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_job_free'));
}

/// All that a job measured, whatever its level: a point in the IQ plane of each shot, or the
/// signal itself.
final class JobData extends NativeHandle {
  JobData(int address) : super(address, _finalizer, native.jobDataFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_job_data_free'));
}

/// What the circuits of a job measured.
final class JobResult extends NativeHandle {
  JobResult(int address) : super(address, _finalizer, native.jobResultFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_job_result_free'));
}

/// How a circuit is drawn as LaTeX. Each option is set by a function of its own.
final class LatexOptions extends NativeHandle {
  LatexOptions(int address) : super(address, _finalizer, native.latexOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_latex_options_free'));
}

/// What each bit of a circuit was measured as in every shot, by the name of the bit.
final class MeasuredBits extends NativeHandle {
  MeasuredBits(int address) : super(address, _finalizer, native.measuredBitsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_measured_bits_free'));
}

/// What some qubits of a state were measured as, and the state after that.
final class MeasuredState extends NativeHandle {
  MeasuredState(int address) : super(address, _finalizer, native.measuredStateFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_measured_state_free'));
}

/// How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
/// own.
///
/// A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
final class NoiseModel extends NativeHandle {
  NoiseModel(int address) : super(address, _finalizer, native.noiseModelFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_noise_model_free'));
}

/// The projects a user had when the cloud was asked.
final class Projects extends NativeHandle {
  Projects(int address) : super(address, _finalizer, native.projectsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_projects_free'));
}

/// A server that knows some quantum computers, and the token or the key it is asked with.
final class Provider extends NativeHandle {
  Provider(int address) : super(address, _finalizer, native.providerFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_provider_free'));
}

/// A quantum circuit: an OpenQASM 3 program, and what is added to it.
///
/// A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
/// of its place among the bits.
final class QuantumCircuit extends NativeHandle {
  QuantumCircuit(int address) : super(address, _finalizer, native.quantumCircuitFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_quantum_circuit_free'));
}

/// What a user had asked a cloud for when it was asked.
final class Requests extends NativeHandle {
  Requests(int address) : super(address, _finalizer, native.requestsFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_requests_free'));
}

/// How the circuits of a job are run.
final class RunOptions extends NativeHandle {
  RunOptions(int address) : super(address, _finalizer, native.runOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_run_options_free'));
}

/// What is asked of a simulation.
///
/// Each option is set by a function of its own, so that an option added later is one more
/// function, and a caller of the ones there are is not changed.
final class SimulationOptions extends NativeHandle {
  SimulationOptions(int address) : super(address, _finalizer, native.simulationOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_simulation_options_free'));
}

/// What a simulation gives: its counts, and the shots and the seed it ran with.
final class SimulationResult extends NativeHandle {
  SimulationResult(int address) : super(address, _finalizer, native.simulationResultFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_simulation_result_free'));
}

/// A sum of Pauli strings, each with a number: `ZZ + 0.5 * XI`.
///
/// A string has a letter a qubit, `I`, `X`, `Y` or `Z`, with qubit 0 last, as the bits of a
/// count's key are and as Qiskit writes one.
final class SparsePauliOp extends NativeHandle {
  SparsePauliOp(int address) : super(address, _finalizer, native.sparsePauliOpFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_sparse_pauli_op_free'));
}

/// The state of the qubits of a circuit: an amplitude for each value they can have.
final class Statevector extends NativeHandle {
  Statevector(int address) : super(address, _finalizer, native.statevectorFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_statevector_free'));
}

/// How a circuit is drawn as SVG. Each option is set by a function of its own.
final class SvgOptions extends NativeHandle {
  SvgOptions(int address) : super(address, _finalizer, native.svgOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_svg_options_free'));
}

/// A device, as the transpiler sees it.
final class Target extends NativeHandle {
  Target(int address) : super(address, _finalizer, native.targetFree, isShared: true);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_target_free'));
}

/// How a circuit is fitted to a device. Each option is set by a function of its own.
final class TranspileOptions extends NativeHandle {
  TranspileOptions(int address) : super(address, _finalizer, native.transpileOptionsFree, isShared: false);

  static final _finalizer = NativeFinalizer(library.lookup('qrace_transpile_options_free'));
}

