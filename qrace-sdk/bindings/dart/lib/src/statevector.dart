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

import 'circuit.dart';
import 'counts.dart';
import 'errors.dart';
import 'generated/qrace/api.dart' as layer;
import 'observable.dart';

/// The most qubits a state may have for a list of an object for each value: about a million.
const _maxListedQubits = 20;

/// A complex number, which Dart has none of its own of.
final class Complex {
  const Complex(this.real, [this.imaginary = 0]);

  final double real;
  final double imaginary;

  @override
  bool operator ==(Object other) => other is Complex && other.real == real && other.imaginary == imaginary;

  @override
  int get hashCode => Object.hash(real, imaginary);

  @override
  String toString() => '$real ${imaginary.isNegative ? '-' : '+'} ${imaginary.abs()}i';
}

/// The state of some qubits, which `getStatevector` gives.
final class Statevector {
  Statevector._(this._handle) : numQubits = layer.statevectorNumQubits(_handle);

  /// Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of a 1, and `r` and
  /// `l` for those with an `s` after the `h`.
  factory Statevector.fromLabel(String label) => Statevector._(layer.statevectorFromLabel(label));

  final layer.Statevector _handle;

  /// How many qubits the state is of.
  final int numQubits;

  /// Lists the amplitude of each value of the qubits, at the index the value is as a number: bit q of the index
  /// is qubit q. For a state of 20 qubits at most.
  List<Complex> amplitudes() {
    _checkIsListed('amplitudes()');
    return readComplexNumbers(layer.statevectorGetAmplitudes(_handle));
  }

  /// Gives one amplitude: the one at [index] of [amplitudes], for a state of any size.
  Complex amplitude(int index) {
    final value = layer.statevectorGetAmplitude(_handle, index);
    return Complex(value.re, value.im);
  }

  /// Lists how likely each value of the qubits is to be measured, at the index its amplitude has.
  List<double> probabilities() => layer.statevectorGetProbabilities(_handle);

  /// Gives how likely each value of the qubits is to be measured, by the value as a key of counts writes it:
  /// qubit 0 last. A value that is never measured is left out. For a state of 20 qubits at most.
  Map<String, double> probabilitiesDict() {
    _checkIsListed('probabilitiesDict()');
    return {
      for (final (index, probability) in probabilities().indexed)
        if (probability > 0) _writeKey(index): probability,
    };
  }

  /// Gives what the state is expected to measure of an observable: its mean over many shots.
  double expectationValue(SparsePauliOp observable) =>
      layer.statevectorExpectationValue(_handle, getObservableHandle(observable));

  /// Gives the state that a circuit leaves of this one, which stays as it is. It is worked out off the event loop.
  ///
  /// The circuit is on as many qubits, and neither measures nor resets one.
  Future<Statevector> evolve(QuantumCircuit circuit) async =>
      Statevector._(await useCopy(circuit, (copy) => layer.statevectorEvolve(_handle, copy)));

  /// Measures every qubit of [shots] copies of the state, and counts what they were, off the event loop.
  ///
  /// The same [seed] gives the same counts.
  Future<Map<String, int>> sampleCounts(int shots, {int? seed}) async {
    RangeError.checkNotNegative(shots, 'shots');
    return readCounts(await layer.statevectorSampleCounts(_handle, shots, seed));
  }

  /// Measures some [qubits], or every one if none is named, off the event loop. Gives what they were and the state
  /// after that, and leaves this one as it is.
  ///
  /// The value is written as a key of counts is: the first of [qubits] last. The same [seed] gives the same value.
  Future<({String value, Statevector state})> measure({List<int> qubits = const [], int? seed}) async {
    for (final qubit in qubits) {
      RangeError.checkNotNegative(qubit, 'qubits');
    }
    final measured = await layer.statevectorMeasure(_handle, qubits, seed);
    final value = layer.measuredStateGetValue(measured)!;
    final state = Statevector._(layer.measuredStateGetStatevector(measured));
    await measured.close();
    return (value: value, state: state);
  }

  /// Gives the memory of the state back now, and not once nothing holds it.
  Future<void> close() => _handle.close();

  /// Refuses a state whose values, each as an object, would fill the memory.
  void _checkIsListed(String method) {
    if (numQubits > _maxListedQubits) {
      throw QraceException(
        ErrorKind.unsupported,
        'unsupported: $method is for $_maxListedQubits qubits at most, and the state has $numQubits: '
        'use probabilities(), or amplitude(index) for one',
      );
    }
  }

  /// Writes a value of the qubits as a key of counts.
  String _writeKey(int value) => value.toRadixString(2).padLeft(numQubits, '0');
}

/// Makes a state of what the library has for one.
Statevector makeStatevector(layer.Statevector handle) => Statevector._(handle);

/// Makes complex numbers of what the library has for them.
List<Complex> readComplexNumbers(List<layer.Complex> numbers) => [
  for (final number in numbers) Complex(number.re, number.im),
];
