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

import 'circuit.dart';
import 'generated/alqontrol/api.dart' as layer;
import 'observable.dart';
import 'statevector.dart';

/// Makes the quantum Fourier transform. Its `inverse()` undoes it.
QuantumCircuit qft(int numQubits) => makeCircuit(layer.qft(numQubits));

/// Makes the circuit that finds how far [unitary] turns the phase of a state. The first [numEvaluationQubits]
/// qubits are measured afterwards: the number they make, of 2 to the power of how many they are, is the part of a
/// whole turn. The qubits of the unitary follow them.
QuantumCircuit phaseEstimation(int numEvaluationQubits, QuantumCircuit unitary) =>
    makeCircuit(layer.phaseEstimation(numEvaluationQubits, getCircuitHandle(unitary)));

/// Makes what marks the values a search looks for, each written as a key of counts is, qubit 0 last:
/// `groverOracle(['011'])`.
QuantumCircuit groverOracle(List<String> markedStates) => makeCircuit(layer.groverOracle(markedStates));

/// Makes one step of Grover's search. The search starts from what [statePreparation] makes of qubits at 0, or from
/// every value alike if there is none.
QuantumCircuit groverOperator(QuantumCircuit oracle, {QuantumCircuit? statePreparation}) {
  final start = statePreparation == null ? null : getCircuitHandle(statePreparation);
  return makeCircuit(layer.groverOperator(getCircuitHandle(oracle), start));
}

/// Works out how many steps of a search make a marked value most likely, where [numSolutions] of the values of
/// [numQubits] qubits are marked and the search starts from every value alike.
int optimalNumIterations({required int numSolutions, required int numQubits}) =>
    layer.optimalNumIterations(RangeError.checkNotNegative(numSolutions, 'numSolutions'), numQubits);

/// Makes an ansatz for VQE, of real amplitudes: `ry` on each qubit, [reps] times followed by a layer of `cx` and
/// `ry` again. Its parameters are `theta_0` and on.
QuantumCircuit realAmplitudes(
  int numQubits, {
  layer.Entanglement entanglement = layer.Entanglement.reverseLinear,
  int reps = 3,
}) => makeCircuit(layer.realAmplitudes(numQubits, entanglement, reps));

/// Makes an ansatz as [realAmplitudes] does, with an `rz` on each qubit after each layer of `ry`.
QuantumCircuit efficientSu2(
  int numQubits, {
  layer.Entanglement entanglement = layer.Entanglement.reverseLinear,
  int reps = 3,
}) => makeCircuit(layer.efficientSu2(numQubits, entanglement, reps));

/// Makes the ansatz of QAOA for a cost to make the least. Its parameters are `beta_0` and on, and then `gamma_0`
/// and on, [reps] of each.
QuantumCircuit qaoaAnsatz(SparsePauliOp costOperator, {int reps = 1}) =>
    makeCircuit(layer.qaoaAnsatz(getObservableHandle(costOperator), reps));

/// Makes the sum of two numbers: `b` becomes `a + b`. The registers are `a` and `b`, of [numStateQubits] each,
/// `carry` and `helper`, of one each.
QuantumCircuit adder(int numStateQubits) => makeCircuit(layer.adder(numStateQubits));

/// Makes the product of two numbers: `product` becomes `a * b`. The registers are `a` and `b`, of [numStateQubits]
/// each, `product`, twice as long, and `helper`, of one.
QuantumCircuit multiplier(int numStateQubits) => makeCircuit(layer.multiplier(numStateQubits));

/// Makes a given state of qubits at 0: `prepareState([Complex(0.6), Complex(0, 0.8)])`. It has an amplitude for
/// each value of the qubits, as `Statevector.amplitudes` gives them.
QuantumCircuit prepareState(List<Complex> amplitudes) => makeCircuit(
  layer.prepareState([
    for (final amplitude in amplitudes) layer.Complex(re: amplitude.real, im: amplitude.imaginary),
  ]),
);
