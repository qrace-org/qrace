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
import 'counts.dart';
import 'generated/alqontrol/api.dart' as layer;
import 'observable.dart';
import 'statevector.dart';

/// How a qubit loses its state as time passes.
final class Relaxation {
  const Relaxation({required this.t1, required this.t2, required this.gateSeconds});

  /// How many seconds a qubit at 1 takes to fall to 0.
  final double t1;

  /// How many seconds the phase of a qubit takes to fade: at most twice [t1].
  final double t2;

  /// How many seconds a gate takes.
  final double gateSeconds;
}

/// What goes wrong with the qubits, and how often. Each is a chance from 0 to 1.
final class NoiseModel {
  const NoiseModel({
    this.bitFlip = 0,
    this.phaseFlip = 0,
    this.depolarizing = 0,
    this.depolarizingTwoQubit = 0,
    this.depolarizingPair = 0,
    this.readout0As1 = 0,
    this.readout1As0 = 0,
    this.relaxation,
    this.local = const [],
  });

  /// That a gate flips a qubit it is on.
  final double bitFlip;

  /// That a gate flips the phase of a qubit it is on.
  final double phaseFlip;

  /// That a gate on one qubit is followed by an X, a Y or a Z, each as likely.
  final double depolarizing;

  /// The same for each qubit of a gate on more.
  final double depolarizingTwoQubit;

  /// That a gate on two qubits is followed by an error on the pair, each of the 15 as likely.
  final double depolarizingPair;

  /// That a qubit at 0 is read as 1.
  final double readout0As1;

  /// That a qubit at 1 is read as 0.
  final double readout1As0;

  /// How a qubit loses its state as time passes, if it does.
  final Relaxation? relaxation;

  /// The gates and qubits with noise of their own. Of several that fit, the last counts.
  final List<LocalNoise> local;
}

/// The noise of some gates or qubits, in place of that of the model it is in.
final class LocalNoise {
  const LocalNoise(this.noise, {this.gate, this.qubits = const []});

  /// What goes wrong with them. It has no [NoiseModel.local] of its own.
  final NoiseModel noise;

  /// The name of the gates it is for, such as `cx`: every gate if left out, and qubits that wait or are read.
  final String? gate;

  /// None for every qubit, one for that qubit, and several for the gates on exactly those.
  final List<int> qubits;
}

/// What a simulation measured.
final class SimulationResult {
  SimulationResult._(this.shots, this.seed, this._counts);

  /// How many times the circuit was run.
  final int shots;

  /// What the random numbers started from: given again, it gives the same counts again.
  final int seed;

  final Map<String, int> _counts;

  /// Gives how many shots measured each value of the bits, in the order of the values. A key has a character a
  /// bit, the first bit last: a circuit that flips qubit 0 of two and measures both counts `01`.
  Map<String, int> getCounts() => Map.of(_counts);
}

/// Runs a circuit [shots] times and counts what its bits were at the end of each, off the event loop.
///
/// The same [seed] gives the same counts. [maxQubits] is the most qubits a circuit may use, unless its gates are
/// Clifford gates alone: 28 if left out, whose state takes 4 GiB. Without [noise], gates and measurements are
/// exact.
Future<SimulationResult> simulate(
  QuantumCircuit circuit, {
  int shots = 1024,
  int? seed,
  int? maxQubits,
  NoiseModel? noise,
}) async {
  final options = _writeOptions(shots, seed, maxQubits, noise);
  return _readResult(await useCopy(circuit, (copy) => layer.simulate(copy, options)));
}

/// Gives the state a circuit that neither measures nor resets leaves, with exact gates: 28 qubits at most. It is
/// worked out off the event loop.
Future<Statevector> getStatevector(QuantumCircuit circuit) async =>
    makeStatevector(await useCopy(circuit, layer.getStatevector));

/// Works out what an observable is expected to measure of the state a circuit leaves: its mean over many shots,
/// exactly, and off the event loop.
///
/// The circuit neither measures nor resets, and uses 28 qubits at most, or 10,000 if its gates are Clifford gates
/// alone, as `h`, `s` and `cx` are.
Future<double> getExpectationValue(QuantumCircuit circuit, SparsePauliOp observable) =>
    useCopy(circuit, (copy) => layer.getExpectationValue(copy, getObservableHandle(observable)));

/// Works out what an observable is expected to measure on noisy qubits, off the event loop: the mean of what the
/// state of each shot is expected to, which is as close as the [shots] are many.
///
/// The circuit may measure and reset as it goes, and what it leaves is then the state after that. The same [seed]
/// gives the same value, and [maxQubits] is as [simulate] has it.
Future<double> estimateExpectationValue(
  QuantumCircuit circuit,
  SparsePauliOp observable, {
  int shots = 1024,
  int? seed,
  int? maxQubits,
  NoiseModel? noise,
}) async {
  final options = _writeOptions(shots, seed, maxQubits, noise);
  return useCopy(
    circuit,
    (copy) => layer.estimateExpectationValue(copy, getObservableHandle(observable), options),
  );
}

/// Works out how fast the value of an observable that a circuit is expected to measure grows with each of its
/// parameters, where they have these [values]: a number a parameter, in the order of `circuit.parameters`.
///
/// The circuit neither measures nor resets, and is run once forward and once back however many parameters it has,
/// off the event loop.
Future<List<double>> getGradient(
  QuantumCircuit circuit,
  Map<String, double> values,
  SparsePauliOp observable,
) async {
  final gradient = await useCopy(
    circuit,
    (copy) => layer.getGradient(
      copy,
      values.keys.toList(),
      values.values.toList(),
      getObservableHandle(observable),
    ),
  );
  return layer.gradientGetValues(gradient);
}

SimulationResult _readResult(layer.SimulationResult result) => SimulationResult._(
  layer.simulationResultGetShots(result),
  layer.simulationResultGetSeed(result),
  readCounts(layer.simulationResultGetCounts(result)),
);

/// Makes what the library has for a noise model.
layer.NoiseModel _writeNoise(NoiseModel noise) {
  final model = layer.noiseModelNew();
  layer.noiseModelSetBitFlip(model, noise.bitFlip);
  layer.noiseModelSetPhaseFlip(model, noise.phaseFlip);
  layer.noiseModelSetDepolarizing(model, noise.depolarizing);
  layer.noiseModelSetDepolarizingTwoQubit(model, noise.depolarizingTwoQubit);
  layer.noiseModelSetDepolarizingPair(model, noise.depolarizingPair);
  layer.noiseModelSetReadout0As1(model, noise.readout0As1);
  layer.noiseModelSetReadout1As0(model, noise.readout1As0);
  final relaxation = noise.relaxation;
  if (relaxation != null) {
    layer.noiseModelSetRelaxation(model, relaxation.t1, relaxation.t2, relaxation.gateSeconds);
  }
  for (final local in noise.local) {
    for (final qubit in local.qubits) {
      RangeError.checkNotNegative(qubit, 'qubits');
    }
    layer.noiseModelAddLocal(model, local.gate, local.qubits, _writeNoise(local.noise));
  }
  return model;
}

layer.SimulationOptions _writeOptions(int shots, int? seed, int? maxQubits, NoiseModel? noise) {
  final options = layer.simulationOptionsNew();
  layer.simulationOptionsSetShots(options, RangeError.checkNotNegative(shots, 'shots'));
  if (seed != null) {
    layer.simulationOptionsSetSeed(options, seed);
  }
  if (maxQubits != null) {
    layer.simulationOptionsSetMaxQubits(options, maxQubits);
  }
  if (noise != null) {
    layer.simulationOptionsSetNoise(options, _writeNoise(noise));
  }
  return options;
}
