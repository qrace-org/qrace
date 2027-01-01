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

/// Builds, draws and simulates quantum circuits with Qiskit's names, and fits them to a device.
library;

export 'src/algorithms.dart';
export 'src/booking.dart' show Booking, BookingRules;
export 'src/circuit.dart' show QuantumCircuit, Register;
export 'src/counts.dart'
    show drawHistogramOfRunsSvg, drawHistogramSvg, getCountsOfShots, getExpectationValueOfCounts;
export 'src/errors.dart' show QraceException, ErrorKind;
export 'src/generated/qrace/enums.dart'
    show Entanglement, JobStatus, MeasLevel, MeasReturnType, RequestStatus, Theme;
export 'src/instructions.dart' show Condition, Instruction;
export 'src/observable.dart' show SparsePauliOp;
export 'src/project.dart' show Project, Request;
export 'src/provider.dart';
export 'src/qasm.dart';
export 'src/simulation.dart';
export 'src/statevector.dart' show Complex, Statevector;
export 'src/transpiler.dart' show FittedCircuit, Target, transpile;
