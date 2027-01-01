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
import 'dart:convert';

import 'configuration.dart';
import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/enums.dart';
import 'generated/qrace_control/handles.dart' as handles;
import 'generated/qrace_control/structs.dart' as structs;
import 'results.dart';
import 'sequence.dart';

part 'sequencers.dart';

const _defaultTimeout = Duration(seconds: 10);

/// What a cluster says it is. Its serial number and the version of its firmware are null if it does not say.
typedef Identity = ({String manufacturer, String model, String? serial, String? firmwareVersion});

/// A module in a slot of a cluster: what the cluster names it, as `cluster_qcm`, and whether it mixes its
/// signals to radio frequencies itself.
typedef ClusterModule = ({String model, bool isRf});

/// A connection to a Qblox cluster.
///
/// It waits for the instrument off the event loop. Its calls are done one after the other, in the order they are
/// made in. One that takes a timeout waits 10 seconds if it is given none.
final class Cluster {
  Cluster._(this._handle, this._runControl);

  /// Connects to the cluster at an address: `192.168.0.2`, or with a port, `localhost:5025`. [timeout] is how
  /// long to wait for the connection, and for each answer after it.
  static Future<Cluster> connect(String address, {Duration timeout = _defaultTimeout}) async {
    final handle = await layer.qbloxConnect(address, _getMilliseconds(timeout));
    return Cluster._(handle, await layer.qbloxGetRunControl(handle));
  }

  final layer.QbloxCluster _handle;
  final handles.RunControl _runControl;

  /// When the last call that was made is done.
  Future<void> _last = Future.value();

  /// Asks the cluster what it is.
  Future<Identity> getIdentity() {
    return _doInTurn(() async {
      final identity = await layer.qbloxGetIdentity(_handle);
      return (
        manufacturer: identity.manufacturer!,
        model: identity.model!,
        serial: identity.serial,
        firmwareVersion: identity.firmwareVersion,
      );
    });
  }

  /// Asks the cluster for its modules, and gives them by slot.
  Future<Map<int, ClusterModule>> getModules() {
    return _doInTurn(() async {
      final modules = <int, ClusterModule>{};
      final count = await layer.qbloxGetModuleCount(_handle);
      for (var index = 0; index < count; index++) {
        final module = await layer.qbloxGetModule(_handle, index);
        modules[module.slot] = (model: module.model!, isRf: module.isRf);
      }
      return modules;
    });
  }

  /// Sets the cluster up to run instructions: its settings, programs and waveforms.
  Future<void> prepare(ClusterInstructions instructions) {
    return _doInTurn(() => layer.qbloxPrepare(_handle, getInstructionsHandle(instructions)));
  }

  /// Starts instructions the cluster is prepared for, all its sequencers together.
  Future<void> start(ClusterInstructions instructions) {
    return _doInTurn(() => layer.qbloxStart(_handle, getInstructionsHandle(instructions)));
  }

  /// Waits until every sequencer of the instructions has stopped. One that still runs after [timeout], or that
  /// stopped on an error, is a `ControlException`.
  Future<void> waitUntilDone(ClusterInstructions instructions, {Duration timeout = _defaultTimeout}) async {
    final milliseconds = _getMilliseconds(timeout);
    await _doInTurn(() => layer.qbloxWaitDone(_handle, getInstructionsHandle(instructions), milliseconds));
  }

  /// Stops the run that is waited for: every sequencer of the cluster stops, and the call that waits is a
  /// `ControlException` of the kind `stopped`. It does not wait for the calls before it, and the next run is not
  /// stopped.
  void stopRun() => layer.runControlStop(_runControl);

  /// Gives what a run of the instructions measured, once it is done, by the label of the acquisition: a bit of
  /// the program, as `c[0]`.
  Future<Map<String, AcquisitionResult>> getResults(ClusterInstructions instructions) {
    return _doInTurn(() => _readResults(instructions));
  }

  /// Runs instructions from their start to their results: the four steps above, with no other call between them.
  /// [timeout] is that of [waitUntilDone].
  Future<Map<String, AcquisitionResult>> run(
    ClusterInstructions instructions, {
    Duration timeout = _defaultTimeout,
  }) async {
    // Refused before the cluster is touched, and not halfway.
    final milliseconds = _getMilliseconds(timeout);
    final handle = getInstructionsHandle(instructions);
    return _doInTurn(() async {
      await layer.qbloxPrepare(_handle, handle);
      await layer.qbloxStart(_handle, handle);
      await layer.qbloxWaitDone(_handle, handle, milliseconds);
      return _readResults(instructions);
    });
  }

  /// Closes the connection, once the calls before it are done. A call after it is a [StateError]. It is closed
  /// too when nothing holds the cluster any more.
  Future<void> close() => _doInTurn(_handle.close);

  /// Copies what the last run measured out of the library.
  Future<Map<String, AcquisitionResult>> _readResults(ClusterInstructions instructions) async {
    return readResults(await layer.qbloxGetResults(_handle, getInstructionsHandle(instructions)));
  }

  /// Makes a call once the one before it is done, whether that failed or not.
  Future<Result> _doInTurn<Result>(Future<Result> Function() call) {
    final before = _last;
    final done = Completer<void>();
    _last = done.future;
    return before.then((_) => call()).whenComplete(done.complete);
  }
}

/// A time to wait, rounded up to milliseconds, which the library counts in 32 bits.
int _getMilliseconds(Duration timeout) {
  final milliseconds = (timeout.inMicroseconds / Duration.microsecondsPerMillisecond).ceil();
  if (milliseconds <= 0 || milliseconds > 0xFFFFFFFF) {
    throw ArgumentError.value(timeout, 'timeout', 'must be above 0, and 49 days at most');
  }
  return milliseconds;
}
