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

// Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it reads are in
// crates/twin/twin/examples/data, and are looked for where it is run.

import 'package:qrace_control/qrace_control.dart';

const program = '''
  include "stdgates.inc";
  qubit[2] q;
  bit[2] c;
  reset q;
  h q[0];
  cx q[0], q[1];
  c = measure q;
''';

Future<void> main() async {
  final device = DeviceConfig.fromFile('device.json');
  final hardware = HardwareConfig.fromFile('hardware.json');
  final compiled = await compile(program, device: device, hardware: hardware, repetitions: 200);

  final twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'), seed: 7);
  final cluster = await Cluster.connect(twin.clusterAddress);
  final results = await cluster.run(compiled.clusters['cluster']!);
  for (final MapEntry(key: bit, value: result) in results.entries) {
    if (result.values case Thresholded(:final bits)) {
      final ones = bits.where((bit) => bit == 1).length;
      print('$bit was 1 in $ones of ${result.repetitions} runs');
    }
  }
  await cluster.close();
  await twin.stop();
}
