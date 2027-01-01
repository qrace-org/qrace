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

import 'dart:io';

import 'package:qrace/qrace.dart';

import 'utils/checks.dart';
import 'utils/circuits.dart';

const _parametricProgram = 'input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;';

Future<void> main() async {
  await test('Registers are added to a circuit of none', () {
    final circuit = QuantumCircuit()
      ..addQuantumRegister(2, 'data')
      ..addQuantumRegister(1, 'ancilla')
      ..addClassicalRegister(1, 'flag');

    expectSame(circuit.qregs, [const Register('data', 2), const Register('ancilla', 1)]);
    expectSame(circuit.cregs, [const Register('flag', 1)]);
    expectSame([circuit.numQubits, circuit.numClbits], [3, 1]);
  });

  await test('A circuit is read from a file', () {
    final path = Platform.script.resolve('../../../examples/bell.qasm').toFilePath();

    expectSame(QuantumCircuit.fromQasmFile(path).countOps(), makeBellPair().countOps());
  });

  await test('A mistake in a program is thrown with its line and column', () async {
    final error = await getThrown<QraceException>(() => QuantumCircuit.fromQasm('qubit q;\n\n  ¤'));

    expectSame([error.kind, error.line, error.column], [ErrorKind.invalidInput, 3, 3]);
    expect(error.message.contains("unexpected character '¤'"), error);
  });

  await test('A gate on a qubit the circuit lacks is refused and leaves it as it was', () async {
    final circuit = QuantumCircuit(2);

    final error = await getThrown<QraceException>(() => circuit.h(2));

    expect(error.message.contains('there is no qubit 2: the circuit has 2'), error);
    expectSame([error.line, circuit.size()], [0, 0]);
  });

  await test('Lists of qubits and bits that differ in length are refused', () async {
    final error = await getThrown<QraceException>(() => QuantumCircuit(2, 2).measure([0, 1], [0]));

    expect(error.message.contains('2 qubits cannot be measured into 1 bits'), error);
  });

  await test('A number below 0 is refused by its name', () async {
    final circuit = QuantumCircuit(2, 2);
    final calls = {
      'numQubits': () => QuantumCircuit(-1),
      'qubits': () => circuit.h(-1),
      'clbit': () => circuit.measure([0], [-1]),
      'numCtrlQubits': () => circuit.control(-1),
      'shots': () => simulate(circuit, shots: -1),
      'counts': () => drawHistogramSvg({'0': -1}),
      'numSolutions': () => optimalNumIterations(numSolutions: -1, numQubits: 2),
    };

    for (final MapEntry(key: name, value: call) in calls.entries) {
      final error = await getThrown<RangeError>(call);
      expect('$error'.replaceAll('_', '').toLowerCase().contains(name.toLowerCase()), '$name: $error');
    }
    expectSame(circuit.size(), 0);
  });

  await test('A text with a zero character is refused', () async {
    await getThrown<ArgumentError>(() => formatQasm('qubit q;\x00 h q;'));
  });

  await test('A circuit lists what it does', () async {
    final circuit = QuantumCircuit.fromQasm(
      'include "stdgates.inc"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];'
      ' c = measure q; d = measure q[0];'
      ' if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }',
    );

    final instructions = circuit.instructions();

    expectSame(
      [for (final each in instructions) each.name],
      ['crx_o0', 'measure', 'measure', 'measure', 'if_else'],
    );
    final [crx, _, measurement, _, branch] = instructions;
    expectSame([...crx.params, ...crx.qubits, ...crx.clbits], [0.5, 1, 0]);
    expect(crx.condition == null, crx.condition);
    expectSame([measurement.qubits.single, measurement.clbits.single], [1, 1]);
    expectSame([...branch.condition!.clbits, ...branch.condition!.values], [0, 1, 2]);
    expectSame(branch.elseBlock.single.name, 'h');
    final inner = branch.ifBlock.last;
    expectSame([...inner.condition!.clbits, ...inner.condition!.values], [2, 1]);
    expectSame(inner.ifBlock.single.params.single, 2.0);
    expect(circuit.instructions().last == branch, 'the same branch differs');
    expect(circuit.instructions().first != branch, 'another instruction is the same');
  });

  await test('A name in an angle is a new parameter of the circuit', () async {
    final circuit = QuantumCircuit(1)
      ..appendExpressions('rx', ['2 * theta'], [0])
      ..appendExpressions('rz', ['theta + phi'], [0]);

    expectSame(circuit.parameters, ['theta', 'phi']);
  });

  await test('A parameter is given a value in a new circuit', () async {
    final circuit = QuantumCircuit.fromQasm(_parametricProgram);

    expectSame(circuit.assignParameters({'phi': 0.5}).parameters, ['theta']);
    expectSame(circuit.parameters, ['theta', 'phi']);
    final error = await getThrown<QraceException>(() => circuit.assignParameters({'lam': 1}));
    expect(error.message.contains("no input named 'lam'"), error);
  });

  await test('A copy is apart from its circuit', () {
    final circuit = makeBellPair();
    final copy = circuit.copy();
    final program = circuit.toQasm();

    circuit.x(0);

    expectSame(copy.toQasm(), program);
  });

  await test('A circuit made of others leaves them as they are', () {
    final circuit = QuantumCircuit(3)..h(0);
    final flip = QuantumCircuit(1)..x(0);

    final composed = circuit.compose(flip.control(), qubits: [2, 0]).compose(flip, qubits: [1]);

    expect(composed.toQasm().contains('h q[0];\ncx q[2], q[0];\nx q[1];'), composed.toQasm());
    expectSame(circuit.compose(circuit).size(), 2);
    expectSame([circuit.size(), flip.numQubits], [1, 1]);
  });

  await test('A circuit that is closed is refused', () async {
    final circuit = QuantumCircuit(1);
    await circuit.close();
    await circuit.close();

    await getThrown<StateError>(() => circuit.h(0));
    await getThrown<StateError>(() => simulate(circuit));
  });

  await test('A program is formatted and converted', () {
    expectSame(formatQasm('qubit   q;h    q;'), 'qubit q;\nh q;\n');
    expectSame(
      convertQasm2('OPENQASM 2.0;\ninclude "qelib1.inc";'),
      'OPENQASM 3.0;\ninclude "stdgates.inc";',
    );
  });

  await test('A circuit is drawn as text, as SVG and as LaTeX', () {
    final circuit = makeBellPair();
    final svg = circuit.drawSvg();

    expect(circuit.draw().contains('q_0: ┤ H ├──■──┤M├───\n'), circuit);
    expectSame('$circuit', circuit.draw());
    expect(svg.startsWith('<svg ') && svg != circuit.drawSvg(theme: Theme.dark));
    expectSame(_getWidth(circuit.drawSvg(scale: 2)), 2 * _getWidth(svg));
    expectSame(r'\begin{quantikz}'.allMatches(circuit.drawLatex(fold: 2)).length, 2);
  });

  await test('Counts are drawn as SVG', () {
    final svg = drawHistogramSvg({'00': 60, '11': 40});

    expect(svg.startsWith('<svg '));
    expectSame(_getWidth(drawHistogramSvg({'00': 60, '11': 40}, scale: 2)), 2 * _getWidth(svg));
  });

  await test('Runs are drawn side by side', () {
    final runs = {
      'ideal': {'00': 60, '11': 40},
      'noisy': {'00': 50, '01': 20, '11': 30},
    };

    final svg = drawHistogramOfRunsSvg(runs, shouldShowProbabilities: true);

    expect(svg.contains('<title>noisy, 01: 0.200</title>'));
  });
}

double _getWidth(String svg) => double.parse(RegExp('width="([0-9.]+)"').firstMatch(svg)![1]!);
