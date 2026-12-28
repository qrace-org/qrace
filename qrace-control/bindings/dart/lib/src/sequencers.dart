// This code is part of rfqontrol.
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

part of 'cluster.dart';

/// What a sequencer says of itself: its status and state, its exit code, the flags it has raised, and its log.
typedef SequencerStatus = ({
  SequencerStatuses status,
  SequencerStates state,
  int exitCode,
  List<String> infoFlags,
  List<String> warnFlags,
  List<String> errFlags,
  String log,
});

/// What a sequencer acquired under one name: the [index] its program knows it by, and both halves of it.
typedef Acquisition = ({int index, Scope scope, Bins bins});

/// The raw input of both paths.
typedef Scope = ({ScopePath path0, ScopePath path1});

typedef ScopePath = ({List<double> data, bool isOutOfRange, int avgCnt});

/// A value for each bin. A bin nothing was acquired into is NaN, with an `avgCnt` of 0.
typedef Bins = ({List<double> path0, List<double> path1, List<double> threshold, List<int> avgCnt});

/// The outputs of a module that each path of a sequencer is connected to.
typedef ChannelMap = ({List<int> path0, List<int> path1});

/// What the sequencers of a cluster do one by one, and the settings of its modules.
extension Sequencers on Cluster {
  /// Throws the errors the cluster has queued, if it has any.
  Future<void> checkErrorQueue() => _doInTurn(() => layer.qbloxCheckErrorQueue(_handle));

  /// Replaces the sequence of a sequencer.
  Future<void> uploadSequence(int slot, int sequencer, Sequence sequence) async {
    final handle = makeSequenceHandle(sequence);
    try {
      await _doInTurn(() => layer.qbloxUploadSequence(_handle, slot, sequencer, handle));
    } finally {
      await handle.close();
    }
  }

  Future<void> armSequencer(int slot, int sequencer) =>
      _doInTurn(() => layer.qbloxArmSequencer(_handle, slot, sequencer));

  Future<void> startSequencer(int slot, int sequencer) =>
      _doInTurn(() => layer.qbloxStartSequencer(_handle, slot, sequencer));

  Future<void> stopSequencer(int slot, int sequencer) =>
      _doInTurn(() => layer.qbloxStopSequencer(_handle, slot, sequencer));

  Future<void> startAllSequencers() => _doInTurn(() => layer.qbloxStartAllSequencers(_handle));

  Future<void> stopAllSequencers() => _doInTurn(() => layer.qbloxStopAllSequencers(_handle));

  /// Arms the sequencers of instructions the cluster is prepared for.
  Future<void> arm(ClusterInstructions instructions) =>
      _doInTurn(() => layer.qbloxArm(_handle, getInstructionsHandle(instructions)));

  Future<SequencerStatus> getSequencerStatus(int slot, int sequencer) =>
      _doInTurn(() async => _readStatus(await layer.qbloxGetSequencerStatus(_handle, slot, sequencer)));

  /// Waits until a sequencer no longer runs, and gives its status.
  Future<SequencerStatus> waitForSequencer(
    int slot,
    int sequencer, {
    Duration timeout = _defaultTimeout,
  }) async {
    final milliseconds = _getMilliseconds(timeout);
    return _doInTurn(
      () async => _readStatus(await layer.qbloxWaitForSequencer(_handle, slot, sequencer, milliseconds)),
    );
  }

  /// Gives each acquisition a sequencer made, by its name.
  Future<Map<String, Acquisition>> getAcquisitions(int slot, int sequencer) {
    return _doInTurn(() async {
      final found = await layer.qbloxGetAcquisitions(_handle, slot, sequencer);
      final acquisitions = <String, Acquisition>{};
      for (var index = 0; index < layer.acquisitionsGetCount(found); index++) {
        final item = layer.acquisitionsGet(found, index);
        acquisitions[item.name!] = _readAcquisition(item);
      }
      await found.close();
      return acquisitions;
    });
  }

  Future<void> deleteAcquisitionData(int slot, int sequencer) =>
      _doInTurn(() => layer.qbloxDeleteAcquisitionData(_handle, slot, sequencer));

  /// Moves what the scope recorded into the acquisition [name] of a sequencer.
  Future<void> storeScopeAcquisition(int slot, int sequencer, String name) =>
      _doInTurn(() => layer.qbloxStoreScopeAcquisition(_handle, slot, sequencer, name));

  /// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
  Future<void> setReferenceSource({required bool isInternal}) =>
      _doInTurn(() => layer.qbloxSetReferenceSource(_handle, isInternal));

  /// Sets a setting of a module that is one number. The [index] says which output, input or oscillator of the
  /// module.
  Future<void> setModuleParameter(int slot, ModuleParameter parameter, int index, double value) =>
      _doInTurn(() => layer.qbloxSetModuleParameter(_handle, slot, parameter, index, value));

  Future<double> getModuleParameter(int slot, ModuleParameter parameter, int index) =>
      _doInTurn(() => layer.qbloxGetModuleParameter(_handle, slot, parameter, index));

  /// Gives the configuration of a sequencer, as the cluster keeps it, in maps and lists.
  Future<Map<String, Object?>> getSequencerConfig(int slot, int sequencer) =>
      _getObject(() => layer.qbloxGetSequencerConfig(_handle, slot, sequencer));

  /// Sets some values of a sequencer's configuration, each by its JSON pointer, as `{'/awg/0/nco/freq_hz': 50e6}`.
  Future<void> updateSequencerConfig(int slot, int sequencer, Map<String, Object?> changes) =>
      _doInTurn(() => layer.qbloxUpdateSequencerConfig(_handle, slot, sequencer, jsonEncode(changes)));

  Future<Map<String, Object?>> getScopeConfig(int slot) =>
      _getObject(() => layer.qbloxGetScopeConfig(_handle, slot));

  Future<void> updateScopeConfig(int slot, Map<String, Object?> changes) =>
      _doInTurn(() => layer.qbloxUpdateScopeConfig(_handle, slot, jsonEncode(changes)));

  Future<Map<String, Object?>> getIoChannelConfig(int slot, int channel) =>
      _getObject(() => layer.qbloxGetIoChannelConfig(_handle, slot, channel));

  Future<void> updateIoChannelConfig(int slot, int channel, Map<String, Object?> changes) =>
      _doInTurn(() => layer.qbloxUpdateIoChannelConfig(_handle, slot, channel, jsonEncode(changes)));

  /// Gives what the scope of a channel recorded, in maps and lists.
  Future<Object?> getIoChannelScopeData(int slot, int channel) =>
      _doInTurn(() async => jsonDecode((await layer.qbloxGetIoChannelScopeData(_handle, slot, channel))!));

  Future<ChannelMap> getChannelMap(int slot, int sequencer) =>
      _doInTurn(() async => _readChannelMap(await layer.qbloxGetChannelMap(_handle, slot, sequencer)));

  /// Connects the paths of a sequencer to outputs of its module; empty lists disconnect it.
  Future<void> setChannelMap(int slot, int sequencer, ChannelMap map) =>
      _doInTurn(() => layer.qbloxSetChannelMap(_handle, slot, sequencer, _writeChannelMap(map)));

  Future<ChannelMap> getAcquisitionChannelMap(int slot, int sequencer) => _doInTurn(
    () async => _readChannelMap(await layer.qbloxGetAcquisitionChannelMap(_handle, slot, sequencer)),
  );

  Future<void> setAcquisitionChannelMap(int slot, int sequencer, ChannelMap map) =>
      _doInTurn(() => layer.qbloxSetAcquisitionChannelMap(_handle, slot, sequencer, _writeChannelMap(map)));

  Future<Map<String, Object?>> _getObject(Future<String?> Function() call) =>
      _doInTurn(() async => jsonDecode((await call())!) as Map<String, Object?>);
}

SequencerStatus _readStatus(handles.SequencerReport report) {
  final found = layer.sequencerReportGet(report);
  final status = (
    status: found.status,
    state: found.state,
    exitCode: found.exitCode,
    infoFlags: found.infoFlags.cast<String>(),
    warnFlags: found.warnFlags.cast<String>(),
    errFlags: found.errFlags.cast<String>(),
    log: found.log!,
  );
  report.close();
  return status;
}

Acquisition _readAcquisition(structs.Acquisition item) {
  return (
    index: item.index_,
    scope: (path0: _readPath(item.scopePath0), path1: _readPath(item.scopePath1)),
    bins: (
      path0: item.integrationPath0,
      path1: item.integrationPath1,
      threshold: item.threshold,
      avgCnt: item.avgCnt,
    ),
  );
}

ScopePath _readPath(structs.ScopePath path) =>
    (data: path.data, isOutOfRange: path.isOutOfRange, avgCnt: path.avgCnt);

ChannelMap _readChannelMap(handles.Channels channels) {
  final map = layer.channelsGet(channels);
  channels.close();
  return (path0: map.path0, path1: map.path1);
}

structs.ChannelMap _writeChannelMap(ChannelMap map) => structs.ChannelMap(path0: map.path0, path1: map.path1);
