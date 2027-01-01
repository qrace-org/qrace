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

import 'package:qrace_control/qrace_control.dart';

import 'utils/checks.dart';
import 'utils/emulator.dart';

const s4g = 2;
const d5a = 4;

/// One coupler, on the S4g, with a quick ramp.
const spiConfig = '''
[q0_q1]
spi_module_number = 2
dac_name = "dac1"
ramp_rate = 1.0
ramp_max_step = 1e-3
''';

Future<void> main() async {
  await test('A current and a voltage are set and read back', () async {
    await _connect((rack) async {
      await rack.setCurrent(s4g, 1, 12.5e-3);
      await rack.setVoltage(d5a, 9, -1);

      expect(((await rack.getCurrent(s4g, 1)) - 12.5e-3).abs() < 1e-12);
      expect(await rack.getVoltage(d5a, 9) == -1);
      final modules = await rack.getModules();
      expect(modules.length == 2 && modules[s4g] == SpiModuleType.s4g && modules[d5a] == SpiModuleType.d5a);
    });
  });

  await test("A coupler's current is set by its name", () async {
    await _connect((rack) async {
      await rack.addCouplers(spiConfig);

      await rack.setCouplerCurrent('q0_q1', 1.5e-3);

      final current = await rack.getCouplerCurrent('q0_q1');
      expect((current - 1.5e-3).abs() < 1e-6 && current == await rack.getCurrent(s4g, 1), current);
      final error = await getThrown<ControlException>(() => rack.setCouplerCurrent('q0_q1', 4e-3));
      expect(error.kind == ErrorKind.invalidInput, error);
    });
  });

  await test('The controller reports its version, temperature and batteries', () async {
    await _connect((rack) async {
      final batteries = await rack.getBatteryVoltages();

      expect(await rack.getFirmwareVersion() == 'v1.0');
      expect(await rack.getTemperature() == 25);
      expect((batteries.positive - 6).abs() < 2e-3 && (batteries.negative + 6).abs() < 2e-3, batteries);
    });
  });

  await test('A span changes and keeps the value', () async {
    await _connect((rack) async {
      await rack.setVoltage(d5a, 0, 1.5);

      await rack.setSpan(d5a, 0, Span.range2vBi);

      expect(await rack.getSpan(d5a, 0) == Span.range2vBi);
      expect(await rack.getVoltage(d5a, 0) == 1.5);
      expect(await rack.getStepsize(d5a, 0) == 4 / (1 << 18));
      expect(await rack.getSpan(s4g, 0) == Span.rangeMaxBi);
    });
  });

  await test('A ramp takes its time, off the event loop', () async {
    await _connect((rack) async {
      await rack.setRamp(d5a, 2, (rate: 10, maxStep: 0.1));
      final watch = Stopwatch()..start();

      final ramping = rack.setVoltage(d5a, 2, 3);
      await Future<void>.delayed(const Duration(milliseconds: 100));
      expect(rack.isRamping);
      await ramping;

      expect(watch.elapsedMilliseconds >= 300, watch.elapsed);
      expect(await rack.getRamp(d5a, 2) == (rate: 10.0, maxStep: 0.1));
      await rack.clearRamp(d5a, 2);
      expect(await rack.getRamp(d5a, 2) == null);
    });
  });

  await test('A ramp is stopped', () async {
    await _connect((rack) async {
      await rack.setRamp(s4g, 0, (rate: 20e-3, maxStep: 1e-4));
      rack.stopRamp();
      final ramping = getThrown<ControlException>(() => rack.setCurrent(s4g, 0, 40e-3));
      await _waitForRamp(rack);
      await Future<void>.delayed(const Duration(milliseconds: 60));

      rack.stopRamp();

      expect((await ramping).kind == ErrorKind.stopped);
      expect(!rack.isRamping);
      final current = await rack.getCurrent(s4g, 0);
      expect(current > 0 && current < 10e-3, current);
    });
  });

  await test('A close waits for the ramp, which can still be stopped', () async {
    await _connect((rack) async {
      await rack.setRamp(d5a, 1, (rate: 1, maxStep: 0.01));
      final ramping = getThrown<ControlException>(() => rack.setVoltage(d5a, 1, 3));
      await _waitForRamp(rack);
      var isClosed = false;
      final closing = rack.close().then((_) => isClosed = true);
      await Future<void>.delayed(const Duration(milliseconds: 50));

      expect(rack.isRamping && !isClosed);
      rack.stopRamp();

      expect((await ramping).kind == ErrorKind.stopped);
      await closing;
      expect(!rack.isRamping);
    });
  });

  await test('Every DAC goes to zero', () async {
    await _connect((rack) async {
      await rack.setCurrent(s4g, 3, -20e-3);
      await rack.setVoltage(d5a, 15, 3.5);

      await rack.setDacsZero();

      expect(await rack.getCurrent(s4g, 3) == 0 && await rack.getVoltage(d5a, 15) == 0);
    });
  });

  await test('What cannot be done is refused', () async {
    await _connect((rack) async {
      final error = await getThrown<ControlException>(() => rack.setVoltage(s4g, 0, 0));
      expect(error.kind == ErrorKind.invalidInput);
      expect(
        error.message == 'invalid input: module 2 is an S4g, which outputs currents, not voltages',
        error,
      );
      await getThrown<RangeError>(() => rack.setCurrent(-1, 0, 0));
      await rack.close();
      await getThrown<StateError>(rack.getTemperature);
    });
    final error = await getThrown<ControlException>(() => SpiRack.connect('/dev/qrace-control-no-such-port'));
    expect(error.kind == ErrorKind.connection, error);
  });
}

/// A rack with an S4g and a D5a, on the serial port that the emulator makes.
Future<void> _connect(Future<void> Function(SpiRack rack) call) {
  return runWithEmulator(['spirack'], (port) async {
    final rack = await SpiRack.connect(port, timeout: const Duration(seconds: 5));
    await rack.addSpiModule(s4g, SpiModuleType.s4g);
    await rack.addSpiModule(d5a, SpiModuleType.d5a);
    await call(rack);
    await rack.close();
  });
}

/// Waits until the rack ramps, or fails.
Future<void> _waitForRamp(SpiRack rack) async {
  final watch = Stopwatch()..start();
  while (!rack.isRamping) {
    expect(watch.elapsed < const Duration(seconds: 5), 'no ramp started');
    await Future<void>.delayed(const Duration(milliseconds: 1));
  }
}
