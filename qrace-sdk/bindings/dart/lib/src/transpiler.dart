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

/// A device, as a circuit is fitted to it: its qubits, its gates and which qubits are coupled.
final class Target {
  /// Makes a device of qubits counted from 0: `Target(3, [(0, 1), (1, 2)], ['rx', 'ry', 'rz', 'cz'])`.
  ///
  /// [couplingMap] has the pairs of qubits a gate can be on, either way round, and [basisGates] the gates of the
  /// device, by the names `stdgates.inc` has for them.
  Target(int numQubits, List<(int, int)> couplingMap, List<String> basisGates)
    : _handle = layer.targetNew(numQubits, [
        for (final (qubit1, qubit2) in couplingMap) layer.Coupling(qubit1: qubit1, qubit2: qubit2),
      ], basisGates);

  /// Makes the device a device configuration of rfqontrol describes, from the text of its JSON or YAML file.
  /// Qubits and couplings that are not calibrated are left out.
  Target.fromDeviceConfig(String text) : _handle = layer.targetFromDeviceConfig(text);

  Target._(this._handle);

  final layer.Target _handle;

  /// The numbers of its qubits. One may be missing, as that of a qubit out of use.
  List<int> get qubits => layer.targetGetQubits(_handle);

  /// The pairs of qubits a gate can be on, either way round.
  List<(int, int)> get couplingMap => List.generate(layer.targetGetCouplingCount(_handle), (index) {
    final coupling = layer.targetGetCoupling(_handle, index);
    return (coupling.qubit1, coupling.qubit2);
  });

  /// Gives the memory of the target back now, and not once nothing holds it.
  Future<void> close() => _handle.close();
}

/// A circuit fitted to a target.
/// A target of a handle of the generated layer.
Target makeTarget(layer.Target handle) => Target._(handle);

final class FittedCircuit {
  const FittedCircuit._(this.circuit, this.initialLayout, this.finalLayout);

  /// The circuit, on the qubits of the target, which it names as hardware qubits: `$3`.
  final QuantumCircuit circuit;

  /// The qubit of the target that each qubit of the circuit starts on.
  final List<int> initialLayout;

  /// The one it is on at the end, which differs where qubits were swapped to meet.
  final List<int> finalLayout;
}

/// Fits a circuit to a device: gives one that does the same with the gates of the target only, on qubits it
/// couples. It is worked out off the event loop.
///
/// [optimizationLevel] is how much is done to make the circuit short, from 0 to 3. [initialLayout] is the qubit of
/// the target each qubit of the circuit starts on: chosen if left out. Unless [shouldResetQubits], the circuit does
/// not start by resetting the qubits it uses, which a device starts a shot with as the last one left them.
Future<FittedCircuit> transpile(
  QuantumCircuit circuit,
  Target target, {
  int optimizationLevel = 2,
  List<int>? initialLayout,
  bool shouldResetQubits = true,
}) async {
  final options = layer.transpileOptionsNew();
  layer.transpileOptionsSetOptimizationLevel(options, optimizationLevel);
  if (initialLayout != null) {
    layer.transpileOptionsSetInitialLayout(options, initialLayout);
  }
  layer.transpileOptionsSetShouldResetQubits(options, shouldResetQubits);

  final fitted = await useCopy(circuit, (copy) => layer.transpile(copy, target._handle, options));
  return FittedCircuit._(
    makeCircuit(layer.fittedCircuitGetCircuit(fitted)),
    layer.fittedCircuitGetInitialLayout(fitted),
    layer.fittedCircuitGetFinalLayout(fitted),
  );
}
