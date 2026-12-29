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

/// Sets a current or a voltage on an SPI rack and reads it back.
///
///     dart run example/set_spi_rack.dart PORT ADDRESS S4g|D5a DAC VALUE
///
/// The arguments are the serial port, the address of the module, its type, the DAC and the value: amperes for an
/// S4g, volts for a D5a.
library;

import 'dart:io';

import 'package:qrace_control/qrace_control.dart';

Future<void> main(List<String> arguments) async {
  final moduleType = arguments.length == 5
      ? {'S4g': SpiModuleType.s4g, 'D5a': SpiModuleType.d5a}[arguments[2]]
      : null;
  if (moduleType == null) {
    stderr.writeln('usage: set_spi_rack.dart PORT ADDRESS S4g|D5a DAC VALUE');
    exit(64);
  }
  final address = int.parse(arguments[1]);
  final dac = int.parse(arguments[3]);
  final value = double.parse(arguments[4]);

  final rack = await SpiRack.connect(arguments[0]);
  print('firmware ${await rack.getFirmwareVersion()}, ${await rack.getTemperature()} °C');
  await rack.addSpiModule(address, moduleType);
  final isCurrent = moduleType == SpiModuleType.s4g;
  final unit = isCurrent ? 'A' : 'V';
  final get = isCurrent ? rack.getCurrent : rack.getVoltage;
  final set = isCurrent ? rack.setCurrent : rack.setVoltage;
  final span = await rack.getSpan(address, dac);
  print('span ${span.name}, in steps of ${await rack.getStepsize(address, dac)} $unit');
  final before = await get(address, dac);
  await set(address, dac, value);
  print('dac $dac of module $address: $before $unit -> ${await get(address, dac)} $unit');
  await rack.close();
}
