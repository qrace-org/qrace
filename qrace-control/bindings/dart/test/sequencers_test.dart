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

import 'dart:io';

import 'package:rfqontrol/rfqontrol.dart';

import 'utils/checks.dart';
import 'utils/emulator.dart';
import 'utils/two_qubits.dart';

const qcmSlot = 2;
const qrmSlot = 4;
const binCount = 10;
const program = '''
      move    0, R0     # bin
      move    10, R1    # bins left
      move    0, R2     # weight
shot: play    0, 0, 4
      acquire_weighed 0, R0, R2, R2, 100
      add     R0, 1, R0
      wait    1000
      loop    R1, @shot
      stop
''';

const acquiring = Sequence(
  program,
  waveforms: {
    'block': Waveform([0.5, 0.5, 0.5, 0.5], index: 0),
  },
  weights: {
    'flat': Waveform([1, 1, 1, 1], index: 0),
  },
  acquisitions: {'averaged': AcquisitionSpec(binCount, index: 0), 'single': AcquisitionSpec(1, index: 1)},
);

Future<void> main() async {
  await test('A sequence runs and its acquisitions come back', () async {
    await _connect((cluster) async {
      await cluster.uploadSequence(qrmSlot, 0, acquiring);
      await cluster.armSequencer(qrmSlot, 0);
      final armed = await cluster.getSequencerStatus(qrmSlot, 0);
      await cluster.startSequencer(qrmSlot, 0);
      final stopped = await cluster.waitForSequencer(qrmSlot, 0);
      final acquisitions = await cluster.getAcquisitions(qrmSlot, 0);
      await cluster.stopSequencer(qrmSlot, 0);
      await cluster.checkErrorQueue();

      expect(armed.state == SequencerStates.armed && armed.status == SequencerStatuses.okay);
      expect(stopped.state == SequencerStates.stopped && stopped.errFlags.isEmpty);
      expect(acquisitions.length == 2);
      final bins = acquisitions['averaged']!.bins;
      expect(bins.path0.length == binCount && bins.threshold.length == binCount);
      expect(bins.avgCnt.length == binCount && bins.avgCnt.every((count) => count == 1), bins.avgCnt);
      expect(acquisitions['single']!.bins.path0.first.isNaN);
      expect(acquisitions['single']!.index == 1);
    });
  });

  // The numbers are those of the Python wrapper: a waveform, a weight or a path in the place of another changes them.
  await test('Each path plays its waveform and is weighed by its weight', () async {
    final sequence = Sequence(
      'set_mrk 15\nplay 0, 1, 4\nacquire_weighed 0, 0, 0, 1, 1000\nstop',
      waveforms: {'i': _makeConstant(0.5, 1200, 0), 'q': _makeConstant(0.25, 1200, 1)},
      weights: {'first': _makeConstant(1, 600, 0), 'second': _makeConstant(0.5, 600, 1)},
      acquisitions: {'m': const AcquisitionSpec(1, index: 0)},
    );
    final twin = await startTwoQubits(seed: 7);
    final cluster = await Cluster.connect(twin.clusterAddress);

    await cluster.uploadSequence(qrmSlot, 0, sequence);
    await cluster.armSequencer(qrmSlot, 0);
    await cluster.startSequencer(qrmSlot, 0);
    await cluster.waitForSequencer(qrmSlot, 0);
    final bins = (await cluster.getAcquisitions(qrmSlot, 0))['m']!.bins;

    expect((bins.path0.first - 25.323410034179688).abs() < 1e-4, bins.path0);
    expect((bins.path1.first - 6.4148454666137695).abs() < 1e-4, bins.path1);
    await cluster.close();
    await twin.stop();
  });

  await test('A misspelled key of a sequence file is refused', () async {
    final error = await getThrown<RfqontrolException>(
      () => Sequence.fromJson('{"program": "stop", "weigths": {}}'),
    );

    expect(error.kind == ErrorKind.invalidInput && error.message.contains('weigths'), error);
  });

  await test('Every sequencer is started and stopped and a scope kept', () async {
    await _connect((cluster) async {
      await cluster.uploadSequence(qrmSlot, 0, acquiring);
      await cluster.armSequencer(qrmSlot, 0);
      await cluster.startAllSequencers();
      await cluster.waitForSequencer(qrmSlot, 0);
      await cluster.storeScopeAcquisition(qrmSlot, 0, 'single');
      final stored = await cluster.getAcquisitions(qrmSlot, 0);
      await cluster.deleteAcquisitionData(qrmSlot, 0);
      final deleted = await cluster.getAcquisitions(qrmSlot, 0);
      await cluster.armSequencer(qrmSlot, 0);
      await cluster.stopAllSequencers();

      expect(stored['single']!.scope.path0.data.length == 16384);
      expect(deleted['averaged']!.bins.avgCnt.every((count) => count == 0));
      expect((await cluster.getSequencerStatus(qrmSlot, 0)).state == SequencerStates.stopped);
    });
  });

  await test('A sequence needs only a program, which has to assemble', () async {
    await _connect((cluster) async {
      await cluster.uploadSequence(qcmSlot, 0, const Sequence('wait 100\nstop'));

      final error = await getThrown<RfqontrolException>(
        () => cluster.uploadSequence(qcmSlot, 0, const Sequence('fly R0\nstop')),
      );
      expect(error.kind == ErrorKind.instrument, error);
    });
  });

  await test('A sequence file is read', () {
    final folder = Directory.systemTemp.createTempSync();
    final file = File('${folder.path}/sequence.json')
      ..writeAsStringSync(
        '{"program": "stop", "waveforms": {"a": {"data": [0.5, -1], "index": 0}}, '
        '"weights": {}, "acquisitions": {"m": {"num_bins": 2, "index": 0}}}',
      );

    final sequence = Sequence.fromFile(file.path);
    folder.deleteSync(recursive: true);

    expect(sequence.program == 'stop' && sequence.weights.isEmpty);
    expect(sequence.waveforms['a']!.data.join(' ') == '0.5 -1.0', sequence.waveforms['a']!.data);
    expect(sequence.acquisitions['m']!.numBins == 2 && sequence.acquisitions['m']!.index == 0);
  });

  await test('A sequencer configuration is updated in part', () async {
    await _connect((cluster) async {
      await cluster.updateSequencerConfig(qcmSlot, 0, {
        '/seq_proc/sync_en': true,
        '/awg/0/nco/freq_hz': 50e6,
      });

      final config = await cluster.getSequencerConfig(qcmSlot, 0);
      expect((config['seq_proc'] as Map)['sync_en'] == true);
      expect((((config['awg'] as List)[0] as Map)['nco'] as Map)['freq_hz'] == 50e6);
      await getThrown<RfqontrolException>(
        () => cluster.updateSequencerConfig(qcmSlot, 0, {'/awg/0/nco/x': 1}),
      );
    });
  });

  await test('Channel maps and module settings are set and read back', () async {
    await _connect((cluster) async {
      await cluster.setChannelMap(qcmSlot, 0, (path0: [0], path1: [1]));
      final map = await cluster.getChannelMap(qcmSlot, 0);
      expect(map.path0.join() == '0' && map.path1.join() == '1', map);
      await cluster.setAcquisitionChannelMap(qrmSlot, 0, (path0: [0], path1: [1]));
      expect((await cluster.getAcquisitionChannelMap(qrmSlot, 0)).path1.join() == '1');
      await cluster.setModuleParameter(qcmSlot, ModuleParameter.dacOffset, 1, 0.25);
      final offset = await cluster.getModuleParameter(qcmSlot, ModuleParameter.dacOffset, 1);
      expect((offset - 0.25).abs() < 1e-3, offset);
      await cluster.updateScopeConfig(qrmSlot, {});
      await cluster.getScopeConfig(qrmSlot);
      await cluster.setReferenceSource(isInternal: false);
    });
  });

  await test('The channels of a timetag module are set and read', () async {
    await _connect((cluster) async {
      await cluster.updateIoChannelConfig(6, 0, {'out_mode': 'high'});

      expect((await cluster.getIoChannelConfig(6, 0))['out_mode'] == 'high');
      expect(await cluster.getIoChannelScopeData(6, 0) is List);
    }, ['--module', '6=qtm']);
  });
}

Future<void> _connect(Future<void> Function(Cluster cluster) call, [List<String> arguments = const []]) {
  return runWithEmulator(['qblox', '--port', '0', ...arguments], (address) async {
    final cluster = await Cluster.connect(address);
    await call(cluster);
    await cluster.close();
  });
}

Waveform _makeConstant(double value, int length, int index) =>
    Waveform(List.filled(length, value), index: index);
