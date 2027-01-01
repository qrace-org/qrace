# Dart

The package is in `bindings/dart`, for Dart 3.10 or later. It is written by hand over the [generated low
layer](./bindgen.md#dart) of the [C ABI](./c-abi.md). It compiles programs and schedules,
runs them on a cluster, sets an SPI rack and starts a [twin](./twin.md). The examples are in `bindings/dart/example`.

```dart
import 'dart:io';

import 'package:qrace_control/qrace_control.dart';

Future<void> main() async {
  final device = DeviceConfig.fromFile('device.json');
  final hardware = HardwareConfig.fromFile('hardware.json');
  final program = File('bell.qasm').readAsStringSync();
  final compiled = await compile(program, device: device, hardware: hardware, repetitions: 100);

  final twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'));
  final cluster = await Cluster.connect(twin.clusterAddress);
  final results = await cluster.run(compiled.clusters['cluster']!);
  if (results['c[0]']!.values case Thresholded(:final bits)) {
    print(bits); // a 0 or a 1 for each repetition
  }
  await cluster.close();
  await twin.stop();
}
```

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and connect to
the address of the cluster: `Cluster.connect('192.168.0.2')`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the package from a checkout, use a Rust toolchain:

```sh
cd bindings/dart
scripts/build-package.sh   # an archive in packages/, with the libraries for this system
```

Unpack the archive, and name the folder in the `pubspec.yaml` of your program:

```yaml
dependencies:
  qrace_control:
    path: ../qrace_control
```

`dart build cli` builds a program into a folder, with the two libraries in it. Flutter puts them into an app for
Linux or macOS too. `dart compile exe` cannot, and refuses.

An app for macOS has to leave out Macs with Intel, for which there is no library: add `EXCLUDED_ARCHS = x86_64` to its
`macos/Runner/Configs/Release.xcconfig`.

It runs on Linux with glibc 2.34 or later (x86_64 or arm64) and on macOS (arm64).

## Compile a program

| Dart | Gives |
| --- | --- |
| `compile(program, device:, hardware:, ...)` | A `CompiledInstructions`: `clusters`, the `ClusterInstructions` of each cluster by name, and `generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `convertToSchedule(program, device:, repetitions:, ...)` | A `Future` of the `Schedule` of gates a program is. The `device` is for a `durationof` or a `stretch` of gates; the other arguments are those of `compile`. |
| `inspectProgram(program, includes:)` | A `Future` of a `ProgramSummary`, a record of what a program declares, without converting it. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each is made with `fromFile(path)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `fromJson(text)`; or `fromYaml(text)`; and has `toJson()`. |
| `ClusterInstructions` | What one cluster does. `toJson()` and `fromJson(text)` take it to another isolate or process. |

`compile` works off the event loop, and several programs compile at one time. Its other arguments may each be left
out:

| Argument | What it is |
| --- | --- |
| `repetitions` | How many times the program is run: once if left out. |
| `inputs` | The value of each [`input`](./openqasm.md#inputs), by name: `true`, `3`, `0.5`, or a list, with a list for each row if it has several dimensions. A duration is in seconds. |
| `includes` | The text of each [file it includes](./openqasm.md#included-files), by name. |
| `timeStep` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `maxOperations` | The most operations the program may come to, those inside loops counted once. |
| `loopStrategy` | `LoopStrategy.unrolled` writes every `for` out, pass after pass; left out, one the instrument can loop over is a loop. |

```dart
import 'dart:math';

import 'package:qrace_control/qrace_control.dart';

const program = '''
  include "stdgates.inc";
  input angle theta;
  qubit q;
  rx(theta) q;
  bit c = measure q;
''';

Future<void> main() async {
  final device = DeviceConfig.fromFile('device.json');
  final hardware = HardwareConfig.fromFile('hardware.json');

  final compiled = await compile(program, device: device, hardware: hardware, inputs: {'theta': pi / 2});
  print(compiled.clusters.keys);
}
```

## Run it on a cluster

A `Cluster` waits for the instrument off the event loop. Its calls are done one after the other, in the order they are
made in. A timeout is a `Duration`, and 10 seconds if left out.

| Dart | Gives, in a `Future` |
| --- | --- |
| `Cluster.connect(address, timeout:)` | A `Cluster`. The timeout is for the connection, and for each answer after it. |
| `getIdentity()` | An `Identity`: `manufacturer`, `model`, and `serial` and `firmwareVersion`, null if the cluster does not say them. |
| `getModules()` | Each `ClusterModule` by its slot: its `model` and `isRf`. |
| `prepare(instructions)`, `start(instructions)` | Nothing. Sets the cluster up, and starts all its sequencers together. |
| `waitUntilDone(instructions, timeout:)` | Nothing, once every sequencer has stopped. |
| `stopRun()` | Nothing, at once. Stops the run that is waited for: see [Stopping a run](./qblox-compiler.md#stopping-a-run). |
| `getResults(instructions)` | The [results](#results). |
| `run(instructions, timeout:)` | The results, after the four steps above with no other call between them. The timeout is that of `waitUntilDone`. |
| `close()` | Nothing. Closes the connection, once the calls before it are done. It is closed too when nothing holds the cluster any more. |

No object of the package can be sent to another isolate, as each stands for something in the library, but for the
results and what is read out of the others.

## Results

The results are by the label of an acquisition, `c` for a bit and `c[0]` for one of a register. Each is an
`AcquisitionResult`, with the `protocol` it was acquired with, the `binMode`, the `repetitions` its values hold and the
`values`, of one of these classes:

| Class | Has |
| --- | --- |
| `Thresholded` | `bits`: a 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `IqPoints` | `points` of the IQ plane, each a record of `i` and `q` |
| `TriggerCounts` | `counts` of triggers |
| `TriggerDistribution` | `occurrences`: how many repetitions had each count of triggers there was, by the count |
| `TriggerTimes` | `times`, in nanoseconds |
| `TimeTraces` | `windows`: for each, the times of its triggers, in nanoseconds |

A value that nothing was acquired for is NaN. See [Results](./qblox-compiler.md#results).

## Outputs

| Dart | Gives, in a `Future` |
| --- | --- |
| `computeOutputs(program, results, repetitions, ...)` | The `output` variables of a program from the results of a run of it, each an `OutputResult` by its name: `kind`, `width`, `shape` and `values`. It takes `inputs`, `includes`, `timeStep`, `loopStrategy` and `device`, as the program was compiled with. |
| `joinBits(results, register)` | One number for each repetition, whose bit `k` is what `register[k]` was measured as. |

## Schedules

A schedule is built of [operations](./schedule.md), or read from a file, placed in time with the device configuration
and compiled for the clusters:

```dart
import 'package:qrace_control/qrace_control.dart';

Future<void> main() async {
  final builder = ScheduleBuilder(name: 'excite', repetitions: 100)
    ..add(Operation.reset(qubits: ['q0']))
    ..add(Operation.x(qubit: 'q0'))
    ..add(Operation.measure(qubits: ['q0']));

  final timed = await compileToDevice(builder.build(), DeviceConfig.fromFile('device.json'));
  final compiled = await compileTimedSchedule(timed, hardware: HardwareConfig.fromFile('hardware.json'));
  print(compiled.clusters.keys);
}
```

| Dart | Gives |
| --- | --- |
| `Operation.x(qubit:)`, `Operation.squarePulse(...)`, ... | Each operation, under Python's name in camel case and its fields as named arguments. `LoopOperation` is `Operation.loop`, `SteppedOperation` `Operation.stepped`, `ConditionalOperation` `Operation.conditional`, and a schedule done as one operation `Operation.schedule`. |
| `ScheduleBuilder(name:, repetitions:, clocks:, duration:)` | `add(operation, label:, relTime:, refOp:, refPt:, refPtNew:, timingConstraints:)` places one; `build()` gives the `Schedule`. |
| `TimingConstraint(...)` | When an operation starts relative to another, from and to a `ReferencePoint`. |
| `Schedule`, `TimedSchedule` | Read with `fromFile(path)` or `fromJson(text)`, and written with `toJson()`. `schedule.withRepetitions(n)` is a copy run `n` times. |
| `compileToDevice(schedule, device)` | The `TimedSchedule` of a schedule, in a `Future`. |
| `compileTimedSchedule(timed, hardware:)` | `CompiledInstructions`, as `compile` gives them, in a `Future`. |

## Sequencers

A `Cluster` also runs its sequencers one by one, under Python's names in camel case: `uploadSequence(slot, sequencer,
sequence)`, `armSequencer`, `startSequencer`, `stopSequencer`, `startAllSequencers`, `stopAllSequencers`, `arm`,
`getSequencerStatus`, `waitForSequencer(slot, sequencer, timeout:)`, `getAcquisitions`, `deleteAcquisitionData`,
`storeScopeAcquisition` and `checkErrorQueue`. A `Sequence` has a `program` in Q1ASM and, by name, its `waveforms`,
`weights` and `acquisitions`; `Sequence.fromFile(path)` reads one of [`qblox-instruments`' sequence files](./qblox-cluster.md).

The settings are read and set with `setReferenceSource`, `setModuleParameter` and `getModuleParameter`,
`getSequencerConfig` and `updateSequencerConfig(slot, sequencer, {pointer: value})`, `getScopeConfig` and
`updateScopeConfig`, `getIoChannelConfig`, `updateIoChannelConfig` and `getIoChannelScopeData`, and `getChannelMap`,
`setChannelMap`, `getAcquisitionChannelMap` and `setAcquisitionChannelMap`.

## SPI racks

```dart
import 'package:qrace_control/qrace_control.dart';

Future<void> main() async {
  final twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'));
  // In the laboratory this is a serial port, such as `/dev/ttyACM0`.
  final rack = await SpiRack.connect(twin.rackAddresses['spi']!);
  await rack.addSpiModule(4, SpiModuleType.s4g);
  await rack.setRamp(4, 1, (rate: 10e-3, maxStep: 0.1e-3));
  await rack.setCurrent(4, 1, 1.5e-3);
  print(await rack.getCurrent(4, 1));
  await rack.close();
  await twin.stop();
}
```

| Dart | Gives, in a `Future` |
| --- | --- |
| `SpiRack.connect(port, timeout:)` | A `SpiRack`, closed with `close()`. |
| `getFirmwareVersion()`, `getTemperature()`, `getBatteryVoltages()` | What the controller reports. |
| `addSpiModule(address, type)`, `getModules()` | The modules of the rack, `SpiModuleType.s4g` or `d5a`, by address. |
| `setCurrent`, `getCurrent`, `setVoltage`, `getVoltage`, `setDacsZero` | The outputs, in amperes and volts. |
| `addCouplers(spiConfig)`, `setCouplerCurrent`, `getCouplerCurrent` | The current of a [coupler](./spi-rack.md#couplers) by its name. |
| `setSpan`, `getSpan`, `getStepsize` | The `Span` of a DAC, such as `Span.rangeMaxBi`. |
| `setRamp`, `getRamp`, `clearRamp` | The `Ramp` of a DAC, a record of `rate` and `maxStep`. |
| `isRamping`, `stopRamp()` | Answered at once: they stop a ramp on its way. |

The calls of a [rack](./spi-rack.md) are done one after the other, off the event loop.

## The twin

| Dart | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each is made with `fromFile(path)`, for `.toml` too, `fromToml(text)` or `fromJson(text)`, and has `toJson()`. |
| `Chip(transmons:, resonators:, ...)`, `Wiring(drives:, feedlines:, ...)` | The same made of values: `Transmon`, `Resonator` and `Coupler`, and `Connector`, `Feedline`, `FluxLine`, `BiasLine` and `Crosstalk`. |
| `Twin.start(chip, wiring, ...)` | A `Twin`, in a `Future`. It may be told the name of the `cluster` in the wiring, the `port`, the `seed` of the noise, `idn`, `modules`, a `ModuleType` by slot, and the `otherClusters` of the wiring, each an `OtherCluster` by name. |
| `clusterAddress`, `rackAddresses`, `otherClusterAddresses` | Where the cluster listens, and where each SPI rack and further cluster does, by name. |
| `stop()` | Nothing, in a `Future`. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, so keep it for as long as a cluster is connected to it, as by
calling `stop()` at the end.

## Errors

What the library refuses, and what fails on an instrument, is a `ControlException`. Its `kind` is an `ErrorKind`:
`connection`, `timeout`, `protocol`, `instrument`, `unsupported`, `invalidInput`, `stopped` or `internal`. A mistake in
a program has the `line` and the `column` it is at, from 1, and for many refusals a [`detail`](./errors.md), the text of
JSON that says what it is about.

```dart
import 'package:qrace_control/qrace_control.dart';

Future<void> main() async {
  final device = DeviceConfig.fromFile('device.json');
  final hardware = HardwareConfig.fromFile('hardware.json');
  try {
    await compile('qubit q;\nflip q;', device: device, hardware: hardware);
  } on ControlException catch (error) {
    print('${error.kind.name} at line ${error.line}: ${error.message}');
  }
}
```

An argument that is no value of its parameter, such as a negative number of repetitions, is an `ArgumentError`, and a
call on a cluster that is closed is a `StateError`. A file that cannot be read is a `FileSystemException`.
