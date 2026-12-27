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

/// One thing a circuit does.
final class Instruction {
  Instruction._(layer.Instructions instructions, int index)
    : name = layer.instructionsGetName(instructions, index)!,
      params = layer.instructionsGetParams(instructions, index),
      qubits = layer.instructionsGetQubits(instructions, index),
      clbits = layer.instructionsGetClbits(instructions, index),
      condition = _readCondition(instructions, index),
      ifBlock = readInstructions(layer.instructionsGetIfBlock(instructions, index)),
      elseBlock = readInstructions(layer.instructionsGetElseBlock(instructions, index));

  /// The name of a gate, or `gphase`, `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`.
  final String name;

  /// The angles in radians, the seconds of a delay, or the 0 or 1 that a bit is set to.
  final List<double> params;

  /// The qubits it is on: the controls of a gate and then its targets.
  final List<int> qubits;

  /// The bits it writes, after those that an `if_else` reads.
  final List<int> clbits;

  /// What an `if_else` is decided by, and null for any other instruction.
  final Condition? condition;

  /// What an `if_else` does if its condition holds.
  final List<Instruction> ifBlock;

  /// What it does if not.
  final List<Instruction> elseBlock;

  @override
  bool operator ==(Object other) =>
      other is Instruction &&
      other.name == name &&
      _areEqual(other.params, params) &&
      _areEqual(other.qubits, qubits) &&
      _areEqual(other.clbits, clbits) &&
      other.condition == condition &&
      _areEqual(other.ifBlock, ifBlock) &&
      _areEqual(other.elseBlock, elseBlock);

  @override
  int get hashCode =>
      Object.hash(name, Object.hashAll(params), Object.hashAll(qubits), Object.hashAll(clbits));

  @override
  String toString() {
    final branch = condition == null ? '' : ', $condition, $ifBlock, $elseBlock';
    return 'Instruction($name, $params, $qubits, $clbits$branch)';
  }
}

/// What an `if_else` asks of bits: whether the number they make is one of some.
final class Condition {
  const Condition._(this.clbits, this.values);

  /// The bits, the first of them the lowest bit of the number.
  final List<int> clbits;

  /// The numbers it holds for.
  final List<int> values;

  @override
  bool operator ==(Object other) =>
      other is Condition && _areEqual(other.clbits, clbits) && _areEqual(other.values, values);

  @override
  int get hashCode => Object.hash(Object.hashAll(clbits), Object.hashAll(values));

  @override
  String toString() => 'Condition($clbits, $values)';
}

/// Copies instructions out of the library, and frees what it has for them.
List<Instruction> readInstructions(layer.Instructions instructions) {
  try {
    return List.generate(
      layer.instructionsGetCount(instructions),
      (index) => Instruction._(instructions, index),
    );
  } finally {
    instructions.close();
  }
}

Condition? _readCondition(layer.Instructions instructions, int index) {
  final clbits = layer.instructionsGetConditionClbits(instructions, index);
  return clbits.isEmpty
      ? null
      : Condition._(clbits, layer.instructionsGetConditionValues(instructions, index));
}

/// Whether two lists have the same members: `==` asks whether they are one list.
bool _areEqual(List<Object> left, List<Object> right) {
  if (left.length != right.length) {
    return false;
  }
  for (var index = 0; index < left.length; index++) {
    if (left[index] != right[index]) {
      return false;
    }
  }
  return true;
}
