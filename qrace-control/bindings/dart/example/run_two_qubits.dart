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

/// Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster and counts what
/// each bit measured.
///
///     dart run example/run_two_qubits.dart ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...
///
/// The arguments are the address of the cluster, the serial port of the rack, the address of its S4g module, the
/// three files, such as the two_qubits ones of crates/interface/rust/examples/data, and a current in amperes for
/// each DAC of the module from 0 up: the bias of the flux line of each qubit.
library;

import 'dart:io';

import 'package:qrace_control/qrace_control.dart';

const shots = 1024;

/// A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
const Ramp ramp = (rate: 10e-3, maxStep: 0.1e-3);

Future<void> main(List<String> arguments) async {
  if (arguments.length < 7 || arguments.length > 10) {
    stderr.writeln('usage: run_two_qubits.dart ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...');
    exit(64);
  }
  final [address, port, module, programPath, devicePath, hardwarePath, ...currentTexts] = arguments;
  final currents = currentTexts.map(double.parse).toList();

  // Compile first: a program that cannot run changes no bias.
  final compiled = await compile(
    File(programPath).readAsStringSync(),
    device: DeviceConfig.fromFile(devicePath),
    hardware: HardwareConfig.fromFile(hardwarePath),
    repetitions: shots,
  );
  final MapEntry(key: name, value: instructions) = compiled.clusters.entries.single;

  // Reach the cluster next: one that is not there changes no bias either.
  final cluster = await Cluster.connect(address);
  await _setBiases(port, int.parse(module), currents);
  print('$shots shots on $name');
  final results = await cluster.run(instructions);
  await cluster.close();

  results.forEach((label, result) {
    switch (result.values) {
      case Thresholded(:final bits):
        final zeros = bits.where((bit) => bit == 0).length;
        final ones = bits.where((bit) => bit == 1).length;
        print('$label: $zeros zeros, $ones ones, ${bits.length - zeros - ones} not measured');
      default:
        print('$label: not a bit');
    }
  });
}

/// Ramps each DAC of an S4g to its current. If one cannot be set, those before it are ramped back to what they were.
Future<void> _setBiases(String port, int address, List<double> currents) async {
  final rack = await SpiRack.connect(port);
  await rack.addSpiModule(address, SpiModuleType.s4g);
  final previous = <double>[];
  try {
    for (final (dac, current) in currents.indexed) {
      await rack.setRamp(address, dac, ramp);
      previous.add(await rack.getCurrent(address, dac));
      await rack.setCurrent(address, dac, current);
    }
  } on ControlException {
    for (final (dac, current) in previous.indexed) {
      await rack.setCurrent(address, dac, current);
    }
    rethrow;
  }
  for (var dac = 0; dac < currents.length; dac++) {
    print('flux bias $dac: ${await rack.getCurrent(address, dac)} A');
  }
  await rack.close();
}
