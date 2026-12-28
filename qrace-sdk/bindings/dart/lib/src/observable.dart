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

import 'generated/alqontrol/api.dart' as layer;

/// A sum of Pauli strings, each times a number: what is asked of a state or of counts.
final class SparsePauliOp {
  /// Makes the sum of Pauli strings, each with the number it is multiplied by:
  /// `SparsePauliOp.fromList([('ZZ', 1), ('XX', 0.5)])`. A string has a letter a qubit, `I`, `X`, `Y` or `Z`, and
  /// qubit 0 is the last.
  SparsePauliOp.fromList(List<(String, double)> list)
    : _handle = layer.sparsePauliOpFromList(
        [for (final (label, _) in list) label],
        [for (final (_, coefficient) in list) coefficient],
      );

  final layer.SparsePauliOp _handle;

  /// How many qubits the observable is on.
  int get numQubits => layer.sparsePauliOpNumQubits(_handle);

  /// Lists the Pauli strings with their numbers, as [SparsePauliOp.fromList] takes them.
  List<(String, double)> toList() => List.generate(layer.sparsePauliOpGetTermCount(_handle), (index) {
    final term = layer.sparsePauliOpGetTerm(_handle, index);
    return (term.label!, term.coefficient);
  });

  /// Gives the memory of the observable back now, and not once nothing holds it.
  Future<void> close() => _handle.close();
}

/// What the library knows an observable by.
layer.SparsePauliOp getObservableHandle(SparsePauliOp observable) => observable._handle;
