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

import 'dart:convert';
import 'dart:io';

import 'package:qrace_tuner/qrace_tuner.dart';

import 'utils/checks.dart';

const _recorded = '../../data/resonator_spectroscopy/20240904-151511-375';

/// The files a session is opened with, recorded datasets, and what is refused of them.
Future<void> main() async {
  await test('each configuration reads its file, and what it writes', () {
    final device = DeviceConfig.fromFile('device_config.toml').toJson();
    final node = NodeConfig.fromFile('node_config.toml').toJson();
    final hardware = HardwareConfig.fromFile('hardware.json').toJson();
    final spi = SpiConfig.fromFile('spi_config.toml').toJson();
    final limits = Limits.fromFile('limits.toml').toJson();

    expectSame(DeviceConfig.fromJson(device).toJson(), device);
    expectSame(NodeConfig.fromJson(node).toJson(), node);
    expectSame(HardwareConfig.fromJson(hardware).toJson(), hardware);
    expectSame(SpiConfig.fromJson(spi).toJson(), spi);
    expectSame(Limits.fromJson(limits).toJson(), limits);
    expect((jsonDecode(spi) as Map).containsKey('q06_q07'));
  });

  await test('a configuration with a mistake is refused, saying what it is', () async {
    final error = await getThrown<TunerException>(() => DeviceConfig.fromToml("[device]\nnme = 'chip'"));

    expectSame(error.kind, ErrorKind.invalidInput);
    expect(error.message.contains('nme'), error);
  });

  await test('a file that is missing, or says no format, is refused', () async {
    await getThrown<FileSystemException>(() => DeviceConfig.fromFile('missing.toml'));
    await getThrown<ArgumentError>(() => DeviceConfig.fromFile('chip.txt'));
  });

  await test('a recorded dataset is read and analysed', () async {
    final dataset = await readDataset(_recorded);
    final fits = await analyse('resonator_spectroscopy', _recorded, 'q06');

    expect(dataset.variables.isNotEmpty);
    for (final variable in dataset.variables.values) {
      expectSame(variable.real.length, variable.shape.fold<int>(1, (count, length) => count * length));
    }
    expect(fits['frequency']!.value > 6e9, fits);
  });

  await test('a dataset that is not there is refused', () async {
    final error = await getThrown<TunerException>(() => readDataset('missing'));

    expectSame(error.kind, ErrorKind.io);
  });
}
