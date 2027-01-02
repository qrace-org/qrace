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

import 'dart:async';

import 'documents.dart';
import 'generated/qrace_tuner/api.dart' as layer;
import 'run.dart';

/// A node of a tune that starts or has run, for its elements, which are qubits or couplers. Its run is null as it
/// starts.
typedef Progress = ({String node, List<String> elements, NodeRun? run});

/// Is told of each node of a tune as it starts and as it ends.
typedef OnProgress = FutureOr<void> Function(Progress progress);

/// A calibration session: what is known of the chip, and the connections to its instruments.
///
/// It waits for the instruments off the event loop. While a tune runs, another call is a `TunerException`, but for
/// [stop].
final class Session {
  Session._(this._handle);

  /// Connects to each cluster, whose addresses are [clusters], by their names in the hardware configuration, to
  /// tune these [qubits]. The device file numbers them from 0 in this order.
  ///
  /// [nodeConfig] says how nodes are run where their defaults do not do. [couplers], each of two of the qubits,
  /// need [spiConfig], and as [spiPort] the port of the SPI rack: a serial port, or `socket://HOST:PORT`. [start]
  /// is what an earlier session found, to start from. What is measured and found is written to the folder [output],
  /// if there is one. [timeout] is how long a cluster may take to answer, and to run a program beyond how long it
  /// plays. [dependsOn] has the nodes that a node runs after, by its name, in place of its own. [limits] say how far the
  /// session may go; nothing is held back without them.
  static Future<Session> open({
    required List<String> qubits,
    required DeviceConfig deviceConfig,
    required HardwareConfig hardwareConfig,
    required Map<String, String> clusters,
    NodeConfig? nodeConfig,
    List<String> couplers = const [],
    SpiConfig? spiConfig,
    String? spiPort,
    DeviceState? start,
    String? output,
    Duration timeout = const Duration(seconds: 60),
    Map<String, List<String>> dependsOn = const {},
    Limits? limits,
  }) async {
    if ((spiConfig == null) != (spiPort == null)) {
      throw ArgumentError('spiConfig needs the spiPort of its rack, and spiPort its spiConfig');
    }
    final config = layer.sessionConfigNew(qubits, getHandle(deviceConfig), getHandle(hardwareConfig));
    for (final MapEntry(key: name, value: address) in clusters.entries) {
      layer.sessionConfigAddCluster(config, name, address);
    }
    layer.sessionConfigSetCouplers(config, couplers);
    layer.sessionConfigSetTimeout(config, _getMilliseconds(timeout));
    if (nodeConfig != null) {
      layer.sessionConfigSetNodeConfig(config, getHandle(nodeConfig));
    }
    if (spiConfig != null) {
      layer.sessionConfigSetSpi(config, getHandle(spiConfig), spiPort);
    }
    if (start != null) {
      layer.sessionConfigSetStart(config, getHandle(start));
    }
    if (output != null) {
      layer.sessionConfigSetOutput(config, output);
    }
    for (final MapEntry(key: node, value: nodes) in dependsOn.entries) {
      layer.sessionConfigAddDependency(config, node, nodes);
    }
    if (limits != null) {
      layer.sessionConfigSetLimits(config, getHandle(limits));
    }
    return Session._(await layer.open(config));
  }

  final layer.Session _handle;

  /// The tunes that another isolate is starting, which the library cannot stop yet.
  final _starting = <_Start>{};

  bool _isClosed = false;

  /// Runs [target] and the nodes it depends on, for each qubit or coupler that is not calibrated for them yet, and
  /// gives the run of each node that ran, in order. The next node waits for what [onProgress] does. If that throws,
  /// the tune stops once the node in hand has run, which a node is as soon as its start is told.
  Future<List<NodeRun>> tune(String target, {OnProgress? onProgress}) async {
    return _goThrough(_handle, await _start(() => layer.startTune(_handle, target)), onProgress);
  }

  /// Runs nodes in the order given, for every qubit or coupler, whatever they depend on. One that fails a node is
  /// not run for the nodes after it. The rest is as [tune].
  Future<List<NodeRun>> runNodes(List<String> nodes, {OnProgress? onProgress}) async {
    return _goThrough(_handle, await _start(() => layer.startNodes(_handle, nodes)), onProgress);
  }

  /// Runs one node for every qubit, or every coupler, calibrated or not.
  Future<NodeRun> runNode(String node) async => copyRun(await layer.runNode(_handle, node));

  /// Asks a tune to stop before its next node, and a node of couplers before its next current. The call that runs
  /// it then throws a `TunerException` of the kind `stopped`. While nothing runs, it does nothing.
  void stop() {
    for (final start in _starting) {
      start.isStopAsked = true;
    }
    layer.stop(_handle);
  }

  /// Gives what is known of the chip, which a later session may start from.
  Future<DeviceState> getDeviceState() async => makeDeviceState(await layer.getDeviceState(_handle));

  /// Gives the chip as calibrated, as OpenPulse: a program that includes it as `device.inc` runs the calibrated
  /// gates through qrace-control.
  Future<String> getDeviceFile() async => (await layer.getDeviceFile(_handle))!;

  /// Closes the connections, once the calls before it are done. A tune is stopped, as by [stop], and they close as it
  /// ends. A call after this is a [StateError]. They are closed too when nothing holds the session any more.
  Future<void> close() {
    _isClosed = true;
    return _handle.close();
  }

  /// Starts a tune, and stops it at once if that was asked for meanwhile.
  Future<layer.Tune> _start(Future<layer.Tune> Function() startTune) async {
    final start = _Start();
    _starting.add(start);
    try {
      final tune = await startTune();
      // A session that was closed meanwhile has stopped its tune.
      if (start.isStopAsked && !_isClosed) {
        layer.stop(_handle);
      }
      return tune;
    } finally {
      _starting.remove(start);
    }
  }
}

/// A tune on its way.
final class _Start {
  bool isStopAsked = false;
}

/// Goes through a tune to its end, and gives the run of each node that ran.
///
/// It has the session so that Dart does not free it meanwhile, which would stop the tune.
Future<List<NodeRun>> _goThrough(layer.Session session, layer.Tune tune, OnProgress? onProgress) async {
  final runs = <NodeRun>[];
  try {
    while (await layer.tuneAdvance(tune)) {
      final event = layer.tuneGetEvent(tune);
      final run = event.kind == layer.EventKind.finished ? copyRun(layer.tuneGetRun(tune)) : null;
      if (run != null) {
        runs.add(run);
      }
      final elements = [for (final element in event.elements) element!];
      await onProgress?.call((node: event.node!, elements: elements, run: run));
    }
  } finally {
    // What the callback threw goes on once the node in hand has run.
    await layer.tuneEnd(tune);
    await tune.close();
  }
  return runs;
}

/// A time to wait, rounded up to milliseconds.
int _getMilliseconds(Duration timeout) {
  final milliseconds = (timeout.inMicroseconds / Duration.microsecondsPerMillisecond).ceil();
  if (milliseconds <= 0) {
    throw ArgumentError.value(timeout, 'timeout', 'must be above 0');
  }
  return milliseconds;
}
