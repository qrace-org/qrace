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

import 'counts.dart';
import 'errors.dart';
import 'generated/qrace/api.dart' as layer;
import 'instructions.dart';

/// Some qubits, or some bits, under one name: a program calls them that.
final class Register {
  const Register(this.name, this.size);

  final String name;

  /// How many there are of them.
  final int size;

  @override
  bool operator ==(Object other) => other is Register && other.name == name && other.size == size;

  @override
  int get hashCode => Object.hash(name, size);

  @override
  String toString() => 'Register($name, $size)';
}

/// A quantum circuit, built with Qiskit's methods. It is an OpenQASM 3 program underneath.
///
/// A qubit is a number, from 0 in the order the qubits were added, and so is a bit. Angles are in radians. A
/// cascade adds one thing after another: `QuantumCircuit(2)..h(0)..cx(0, 1)`.
final class QuantumCircuit {
  /// Makes a circuit of qubits in a register `q` and bits in a register `c`.
  QuantumCircuit([int numQubits = 0, int numClbits = 0])
    : this._(layer.quantumCircuitNew(numQubits, numClbits));

  /// Reads an OpenQASM 3 program, or an OpenQASM 2 one. All of it is kept.
  QuantumCircuit.fromQasm(String qasm) : this._(layer.quantumCircuitFromQasm(qasm));

  /// Reads the program in a file, with the files it includes, which are read from beside it.
  QuantumCircuit.fromQasmFile(String path) : this._(layer.quantumCircuitFromQasmFile(path));

  QuantumCircuit._(this._handle);

  final layer.QuantumCircuit _handle;

  /// How many qubits there are.
  int get numQubits => layer.quantumCircuitNumQubits(_handle);

  /// How many bits there are.
  int get numClbits => layer.quantumCircuitNumClbits(_handle);

  /// The registers of qubits, in the order of their qubits.
  List<Register> get qregs => List.generate(
    layer.quantumCircuitGetQregCount(_handle),
    (index) => _readRegister(layer.quantumCircuitGetQreg(_handle, index)),
  );

  /// The registers of bits, in the order of their bits.
  List<Register> get cregs => List.generate(
    layer.quantumCircuitGetCregCount(_handle),
    (index) => _readRegister(layer.quantumCircuitGetCreg(_handle, index)),
  );

  /// The names of the parameters that have no value yet: the inputs of the program.
  List<String> get parameters => List.generate(
    layer.quantumCircuitGetParameterCount(_handle),
    (index) => layer.quantumCircuitGetParameter(_handle, index)!,
  );

  /// Adds qubits under a name, numbered after the ones there are.
  void addQuantumRegister(int size, String name) =>
      layer.quantumCircuitAddQuantumRegister(_handle, size, name);

  /// Adds bits under a name, numbered after the ones there are.
  void addClassicalRegister(int size, String name) =>
      layer.quantumCircuitAddClassicalRegister(_handle, size, name);

  /// Applies the Hadamard gate.
  void h(int qubit) => append('h', [], [qubit]);

  /// Applies the Pauli X gate: a bit flip.
  void x(int qubit) => append('x', [], [qubit]);

  /// Applies the Pauli Y gate.
  void y(int qubit) => append('y', [], [qubit]);

  /// Applies the Pauli Z gate: a phase flip.
  void z(int qubit) => append('z', [], [qubit]);

  /// Applies the square root of Z.
  void s(int qubit) => append('s', [], [qubit]);

  /// Applies the inverse of [s].
  void sdg(int qubit) => append('sdg', [], [qubit]);

  /// Applies the square root of [s].
  void t(int qubit) => append('t', [], [qubit]);

  /// Applies the inverse of [t].
  void tdg(int qubit) => append('tdg', [], [qubit]);

  /// Applies the square root of X.
  void sx(int qubit) => append('sx', [], [qubit]);

  /// Applies the gate that does nothing.
  void id(int qubit) => append('id', [], [qubit]);

  /// Applies a phase of [theta] on 1, and none on 0.
  void p(double theta, int qubit) => append('p', [theta], [qubit]);

  /// Rotates by [theta] about the x axis.
  void rx(double theta, int qubit) => append('rx', [theta], [qubit]);

  /// Rotates by [theta] about the y axis.
  void ry(double theta, int qubit) => append('ry', [theta], [qubit]);

  /// Rotates by [phi] about the z axis.
  void rz(double phi, int qubit) => append('rz', [phi], [qubit]);

  /// Applies any gate on one qubit, by its three angles: OpenQASM's `U`.
  void u(double theta, double phi, double lam, int qubit) => append('U', [theta, phi, lam], [qubit]);

  /// Applies X to the target if the control is 1: the CNOT gate.
  void cx(int control, int target) => append('cx', [], [control, target]);

  /// Applies Y to the target if the control is 1.
  void cy(int control, int target) => append('cy', [], [control, target]);

  /// Applies Z to the target if the control is 1.
  void cz(int control, int target) => append('cz', [], [control, target]);

  /// Applies the Hadamard gate to the target if the control is 1.
  void ch(int control, int target) => append('ch', [], [control, target]);

  /// Applies [p] to the target if the control is 1.
  void cp(double theta, int control, int target) => append('cp', [theta], [control, target]);

  /// Applies [rx] to the target if the control is 1.
  void crx(double theta, int control, int target) => append('crx', [theta], [control, target]);

  /// Applies [ry] to the target if the control is 1.
  void cry(double theta, int control, int target) => append('cry', [theta], [control, target]);

  /// Applies [rz] to the target if the control is 1.
  void crz(double theta, int control, int target) => append('crz', [theta], [control, target]);

  /// Applies Qiskit's `u` to the target, with a phase of [gamma] more, if the control is 1.
  void cu(double theta, double phi, double lam, double gamma, int control, int target) =>
      append('cu', [theta, phi, lam, gamma], [control, target]);

  /// Makes two qubits change places.
  void swap(int qubit1, int qubit2) => append('swap', [], [qubit1, qubit2]);

  /// Applies X to the target if both controls are 1: the Toffoli gate.
  void ccx(int control1, int control2, int target) => append('ccx', [], [control1, control2, target]);

  /// Makes two targets change places if the control is 1: the Fredkin gate.
  void cswap(int control, int target1, int target2) => append('cswap', [], [control, target1, target2]);

  /// Applies a gate by its name: any above, another of `stdgates.inc`, or one the program defines.
  void append(String name, List<double> angles, List<int> qubits) =>
      layer.quantumCircuitAppend(_handle, name, angles, qubits);

  /// Applies a gate by its name, with angles written as OpenQASM 3 writes them:
  /// `appendExpressions('rx', ['2 * theta'], [0])`. A name in them that the program does not have is a new parameter of
  /// the circuit.
  void appendExpressions(String name, List<String> angles, List<int> qubits) =>
      layer.quantumCircuitAppendExpressions(_handle, name, angles, qubits);

  /// Measures each qubit into the bit at its place in the other list: `measure([0, 1], [0, 1])`. If one of them
  /// cannot be measured, those before it are.
  void measure(List<int> qubits, List<int> clbits) {
    if (qubits.length != clbits.length) {
      throw QraceException(
        ErrorKind.invalidInput,
        'invalid input: ${qubits.length} qubits cannot be measured into ${clbits.length} bits',
      );
    }
    for (final (index, qubit) in qubits.indexed) {
      layer.quantumCircuitMeasure(_handle, qubit, clbits[index]);
    }
  }

  /// Measures every qubit into a new register of bits, `meas`, after a barrier.
  void measureAll() => layer.quantumCircuitMeasureAll(_handle);

  /// Puts a qubit back to 0.
  void reset(int qubit) => layer.quantumCircuitReset(_handle, qubit);

  /// Puts a barrier on these qubits, or on all of them if none is given.
  void barrier([List<int> qubits = const []]) => layer.quantumCircuitBarrier(_handle, qubits);

  /// Makes each of these qubits wait, or all of them for an empty list. A unit is `ns`, `us`, `ms` or `s`.
  void delay(double duration, List<int> qubits, String unit) =>
      layer.quantumCircuitDelay(_handle, duration, qubits, unit);

  /// Makes a circuit with these parameters given values: `assignParameters({'theta': 0.5})`. The others stay
  /// parameters, and this circuit is not changed.
  QuantumCircuit assignParameters(Map<String, double> values) => QuantumCircuit._(
    layer.quantumCircuitAssignParameters(_handle, values.keys.toList(), values.values.toList()),
  );

  /// Makes a circuit of this one with another after it. Qubit n of the other is the n-th of [qubits], and its bit
  /// n the n-th of [clbits]: `compose(other, qubits: [2, 0])`. With none given, they are the first of this one's.
  QuantumCircuit compose(QuantumCircuit other, {List<int> qubits = const [], List<int> clbits = const []}) =>
      QuantumCircuit._(layer.quantumCircuitCompose(_handle, other._handle, qubits, clbits));

  /// Makes the circuit that undoes this one: the inverse of each gate, the last first.
  QuantumCircuit inverse() => QuantumCircuit._(layer.quantumCircuitInverse(_handle));

  /// Makes the circuit that does what this one does where [numCtrlQubits] more qubits are all 1. They are its
  /// first qubits, in a register `control`.
  QuantumCircuit control([int numCtrlQubits = 1]) =>
      QuantumCircuit._(layer.quantumCircuitControl(_handle, numCtrlQubits));

  /// Makes the circuit that does this one [exponent] times, or its inverse if that is below 0.
  QuantumCircuit power(int exponent) => QuantumCircuit._(layer.quantumCircuitPower(_handle, exponent));

  /// Makes a circuit that is the same: a change to one is no change to the other.
  QuantumCircuit copy() => QuantumCircuit._(layer.quantumCircuitCopy(_handle));

  /// Counts the steps the circuit takes if operations on different qubits are done at once.
  int depth() => layer.quantumCircuitDepth(_handle);

  /// Counts the gates, measurements, resets and delays of the circuit.
  int size() => layer.quantumCircuitSize(_handle);

  /// Counts each operation of the circuit, by name.
  Map<String, int> countOps() => readCounts(layer.quantumCircuitCountOps(_handle));

  /// Lists what the circuit does: its loops are run, and its definitions opened down to the gates.
  List<Instruction> instructions() => readInstructions(layer.quantumCircuitGetInstructions(_handle));

  /// Writes the circuit as the text of an OpenQASM 3 program.
  String toQasm() => layer.quantumCircuitToQasm(_handle)!;

  /// Draws the circuit as text, for a terminal. A line has at most [fold] characters, 80 if left out, and -1 is
  /// for one line, however long.
  String draw({int? fold}) {
    final options = layer.drawOptionsNew();
    if (fold != null) {
      layer.drawOptionsSetFold(options, fold);
    }
    return layer.draw(_handle, options)!;
  }

  /// Draws the circuit as the text of an SVG image, for a page. A row has at most [fold] columns of the circuit,
  /// 25 if left out, and -1 is for one row. It is at most [width] units wide, before the drawing is scaled. [scale]
  /// is how many times its own size it is shown at.
  String drawSvg({int? fold, double? width, double scale = 1, layer.Theme theme = layer.Theme.light}) {
    final options = layer.svgOptionsNew();
    if (fold != null) {
      layer.svgOptionsSetFold(options, fold);
    }
    if (width != null) {
      layer.svgOptionsSetWidth(options, width);
    }
    layer.svgOptionsSetScale(options, scale);
    layer.svgOptionsSetTheme(options, theme);
    return layer.drawSvg(_handle, options)!;
  }

  /// Draws the circuit as LaTeX, for a paper. [fold] is as for [drawSvg].
  String drawLatex({int? fold}) {
    final options = layer.latexOptionsNew();
    if (fold != null) {
      layer.latexOptionsSetFold(options, fold);
    }
    return layer.drawLatex(_handle, options)!;
  }

  /// Draws the circuit as text, so that `print(circuit)` shows it.
  @override
  String toString() => draw();

  /// Gives the memory of the circuit back now, and not once nothing holds it.
  Future<void> close() => _handle.close();
}

/// What the library knows a circuit by.
layer.QuantumCircuit getCircuitHandle(QuantumCircuit circuit) => circuit._handle;

/// Makes a circuit of what the library has for one.
QuantumCircuit makeCircuit(layer.QuantumCircuit handle) => QuantumCircuit._(handle);

/// Does a call that may take long on a copy of a circuit. The library is used through a handle by one call at a
/// time, so that the circuit itself would be refused to others until the call is done.
Future<Result> useCopy<Result>(
  QuantumCircuit circuit,
  Future<Result> Function(layer.QuantumCircuit copy) call,
) async {
  final copy = layer.quantumCircuitCopy(circuit._handle);
  try {
    return await call(copy);
  } finally {
    await copy.close();
  }
}

Register _readRegister(layer.Register register) => Register(register.name!, register.size);
