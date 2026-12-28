// This code is part of rfqontrol-tuner.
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

import 'package:rfqontrol/rfqontrol.dart' show Chip, Twin, Wiring;
import 'package:rfqontrol_tuner/rfqontrol_tuner.dart';

/// Tunes a qubit of a chip on rfqontrol's twin, and prints what each node found. It is run in the folder of a test
/// chip, crates/tuner/tests/chips/two_transmons.
Future<void> main() async {
  final twin = await Twin.start(
    Chip.fromFile('chip.toml'),
    Wiring.fromFile('wiring.toml'),
    cluster: 'cluster0',
  );
  try {
    await tuneQubit(twin.clusterAddress);
  } finally {
    await twin.stop();
  }
}

Future<void> tuneQubit(String clusterAddress) async {
  final session = await Session.open(
    qubits: ['q06'],
    deviceConfig: DeviceConfig.fromFile('device_config.toml'),
    nodeConfig: NodeConfig.fromFile('node_config.toml'),
    hardwareConfig: HardwareConfig.fromFile('hardware.json'),
    clusters: {'cluster0': clusterAddress},
  );
  try {
    await session.tune('rabi_oscillations', onProgress: printProgress);
    print(await session.getDeviceFile());
  } finally {
    await session.close();
  }
}

/// Prints what a node found of the qubit, or why it is not calibrated, once it has run.
void printProgress(Progress progress) {
  final run = progress.run;
  if (run == null) {
    return;
  }
  for (final fits in run.fits.values) {
    fits.forEach((name, fit) => print('${run.node}: $name = ${fit.value}'));
  }
  run.failures.forEach((qubit, error) => print('${run.node} failed for $qubit: ${error.message}'));
}
