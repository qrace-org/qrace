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

/// Runs a sequence file on one sequencer of a cluster and prints what it acquired.
///
///     dart run example/run_sequence.dart ADDRESS SLOT SEQUENCER SEQUENCE
///
/// The sequence is such a file as crates/interface/rust/examples/data/sequence.json.
library;

import 'dart:io';

import 'package:qrace_control/qrace_control.dart';

Future<void> main(List<String> arguments) async {
  if (arguments.length != 4) {
    stderr.writeln('usage: run_sequence.dart ADDRESS SLOT SEQUENCER SEQUENCE');
    exit(64);
  }
  final [address, slotText, sequencerText, path] = arguments;
  final slot = int.parse(slotText);
  final sequencer = int.parse(sequencerText);
  final sequence = Sequence.fromFile(path);

  final cluster = await Cluster.connect(address);
  final identity = await cluster.getIdentity();
  print('Connected to ${identity.manufacturer} ${identity.model} (firmware ${identity.firmwareVersion})');
  final modules = await cluster.getModules();
  modules.forEach((number, module) => print('  slot $number: ${module.model}'));

  await cluster.uploadSequence(slot, sequencer, sequence);
  await cluster.armSequencer(slot, sequencer);
  await cluster.startSequencer(slot, sequencer);
  final status = await cluster.waitForSequencer(slot, sequencer);
  final flags = [...status.infoFlags, ...status.warnFlags, ...status.errFlags];
  print(
    'Sequencer $sequencer in slot $slot: ${status.state.name} (${status.status.name}), '
    'flags: ${flags.join(', ')}',
  );

  if (modules[slot]!.model == 'cluster_qrm') {
    final acquisitions = await cluster.getAcquisitions(slot, sequencer);
    acquisitions.forEach((name, found) {
      print('$name: path 0 ${found.bins.path0}, path 1 ${found.bins.path1}');
    });
  }
  await cluster.close();
}
