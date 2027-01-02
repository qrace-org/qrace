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

import 'package:qrace_control/qrace_control.dart' show Chip, Twin, Wiring;
import 'package:qrace_tuner/qrace_tuner.dart';

/// Starts a twin of the test chip, whose folder the tests run in.
Future<Twin> startTwin() {
  return Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'), cluster: 'cluster0');
}

/// Opens a session on a cluster at an address.
Future<Session> openSession(
  String address, {
  List<String> qubits = const ['q06'],
  List<String> couplers = const [],
  SpiConfig? spiConfig,
  String? spiPort,
  DeviceState? start,
  String? output,
  Duration timeout = const Duration(seconds: 60),
  Limits? limits,
}) {
  return Session.open(
    qubits: qubits,
    deviceConfig: DeviceConfig.fromFile('device_config.toml'),
    nodeConfig: NodeConfig.fromFile('node_config.toml'),
    hardwareConfig: HardwareConfig.fromFile('hardware.json'),
    clusters: {'cluster0': address},
    couplers: couplers,
    spiConfig: spiConfig,
    spiPort: spiPort,
    start: start,
    output: output,
    timeout: timeout,
    limits: limits,
  );
}

/// Runs a test with a session on a twin of its own.
Future<void> withSession(Future<void> Function(Session session) body) async {
  final twin = await startTwin();
  final session = await openSession(twin.clusterAddress);
  await body(session);
  await session.close();
  await twin.stop();
}
