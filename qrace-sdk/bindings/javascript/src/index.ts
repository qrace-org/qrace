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

// A program that does not name the types of `using` gets them with the package.
/// <reference lib="esnext.disposable" preserve="true" />

/** Quantum circuits as OpenQASM 3 programs: built, drawn, simulated and run on quantum computers. */

export { type Angle, QuantumCircuit, type Register } from './circuit.js';
export type { Condition, Instruction } from './instructions.js';
export {
  adder,
  efficientSu2,
  groverOperator,
  groverOracle,
  multiplier,
  optimalNumIterations,
  phaseEstimation,
  prepareState,
  qaoaAnsatz,
  qft,
  realAmplitudes,
  type Entanglement,
} from './algorithms.js';
export { simulate, SimulationResult, type SimulationOptions } from './simulation.js';
export type { LocalNoise, NoiseModel, Relaxation } from './noise.js';
export type { Counts } from './counts.js';
export { getStatevector, Statevector, type Complex } from './statevector.js';
export { getGradient } from './gradient.js';
export { Target, transpile } from './transpile.js';
export type { FittedCircuit, TranspileOptions } from './transpile.js';
export { getCountsOfShots, type MeasuredBits } from './measured.js';
export {
  SparsePauliOp,
  estimateExpectationValue,
  getExpectationValue,
  getExpectationValueOfCounts,
} from './observables.js';
export { drawHistogramOfRunsSvg, drawHistogramSvg } from './drawing.js';
export type {
  DrawOptions,
  HistogramOptions,
  LatexOptions,
  SvgOptions,
  Theme,
} from './drawing.js';
export { convertQasm2, formatQasm } from './qasm.js';
export {
  Backend,
  isFinalStatus,
  Job,
  JobData,
  JobResult,
  Measurement,
  Provider,
} from './provider.js';
export type {
  JobStatus,
  MeasLevel,
  MeasReturnType,
  ResultOptions,
  RunOptions,
  WaitOptions,
} from './provider.js';
export type { Booking, BookingRules } from './booking.js';
export type { Project, Request, RequestStatus } from './project.js';
export { QraceError, type ErrorKind } from './errors.js';
export { version } from './native.js';
