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

import 'errors.dart';
import 'generated/alqontrol/api.dart' as layer;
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

  final layer.Statevector _handle;

  /// How many qubits the state is of.
  final int numQubits;

  /// Lists the amplitude of each value of the qubits, at the index the value is as a number: bit q of the index
  /// is qubit q. For a state of 20 qubits at most.
  List<Complex> amplitudes() {
    _checkIsListed('amplitudes()');
    return [for (final value in layer.statevectorGetAmplitudes(_handle)) Complex(value.re, value.im)];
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

  /// Gives the memory of the state back now, and not once nothing holds it.
  Future<void> close() => _handle.close();

  /// Refuses a state whose values, each as an object, would fill the memory.
  void _checkIsListed(String method) {
    if (numQubits > _maxListedQubits) {
      throw AlqontrolException(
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
