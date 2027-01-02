# Dart

The package is in `bindings/dart`, for Dart 3.10 or later. It is written by hand over a low layer that qrace-control's
generator makes from the [C ABI](c-abi.md), and does what [the session](session.md) does in Rust.

```dart
import 'package:qrace_control/qrace_control.dart' show Chip, Twin, Wiring;
import 'package:qrace_tuner/qrace_tuner.dart';

Future<void> main() async {
  final chip = Chip.fromFile('chip.toml');
  final wiring = Wiring.fromFile('wiring.toml');
  final twin = await Twin.start(chip, wiring, cluster: 'cluster0');

  final session = await Session.open(
    qubits: ['q06'],
    deviceConfig: DeviceConfig.fromFile('device_config.toml'),
    nodeConfig: NodeConfig.fromFile('node_config.toml'),
    hardwareConfig: HardwareConfig.fromFile('hardware.json'),
    clusters: {'cluster0': twin.clusterAddress},
  );
  for (final run in await session.tune('rabi_oscillations')) {
    run.fits['q06']?.forEach((name, fit) => print('${run.node}: $name = ${fit.value}'));
  }
  print(await session.getDeviceFile()); // the calibrated gates, for qrace-control

  await session.close();
  await twin.stop();
}
```

The files are in `crates/tuner/tests/chips/two_transmons`. The twin is that of qrace-control's package. It is imported with
`show`, as both packages have a `DeviceConfig` and a `HardwareConfig`. With real instruments, leave the twin out and give
the session the address of each cluster: `{'cluster0': '192.168.0.2'}`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the package from a checkout, use a Rust toolchain:

```sh
cd bindings/dart
scripts/build-package.sh   # an archive in packages/, with the library for this system
```

Unpack the archive, and name the folder in the `pubspec.yaml` of your program:

```yaml
dependencies:
  qrace_tuner:
    path: ../qrace_tuner
```

`dart build cli` builds a program into a folder, with the library in it. Flutter puts it into an app for
Linux or macOS too. `dart compile exe` cannot, and refuses.

An app for macOS has to leave out Macs with Intel, for which there is no library: add `EXCLUDED_ARCHS = x86_64` to its
`macos/Runner/Configs/Release.xcconfig`.

It is built for Linux (x86_64 or arm64) and macOS (arm64).

## Open a session

`Session.open(qubits:, deviceConfig:, hardwareConfig:, clusters:, ...)` connects to each cluster, by its name in the
hardware configuration. `close()` closes the connections.

`DeviceConfig`, `NodeConfig`, `HardwareConfig`, `SpiConfig`, `Limits` and `DeviceState` each have `fromFile(path)`, read
by the end of its name, `fromJson(text)` and `toJson()`. The hardware configuration also reads YAML, with
`fromYaml(text)`, and the others TOML, with `fromToml(text)`.

The other arguments may each be left out:

| Argument | What it is |
| --- | --- |
| `nodeConfig` | How each node is run, where its defaults do not do. |
| `couplers`, `spiConfig`, `spiPort` | The couplers to tune, the DAC that biases each, and the port of the SPI rack: a serial port, or `socket://HOST:PORT`. |
| `start` | The `DeviceState` of an earlier session, to start from. |
| `output` | The folder to write what is measured and found to. |
| `timeout` | How long a cluster may take to answer, and to run a program beyond how long it plays: a `Duration`, of 60 seconds if left out. |
| `dependsOn` | The nodes that each node named here runs after, in place of its own. |
| `limits` | [How far the session may go](session.md#limits). |

## Tune

What waits for an instrument gives a `Future`, and the event loop goes on meanwhile.

| Dart | Does |
| --- | --- |
| `tune(target, onProgress:)` | Runs a node and those it depends on, for each element that is not calibrated for them yet. Gives a `NodeRun` for each that ran, in order. |
| `runNodes(nodes, onProgress:)` | Runs nodes in the order given, whatever they depend on. |
| `runNode(node)` | Runs one node, calibrated or not, and gives its `NodeRun`. |
| `stop()` | Asks a tune to stop before its next node, and a coupler's node before its next current. The tune then throws a `TunerException` of the kind `stopped`. |
| `getDeviceState()` | Gives what was found so far, to save with `toJson()` or start a later session from. `toCalibrationSeed()` writes it as the seed file that qrace-runner starts from. |
| `getDeviceFile()` | Gives the calibrated gates as OpenPulse, for a program of qrace-control to include as `device.inc`. |

`onProgress` is a function told as each node starts and as it ends. Its `Progress` is a record of the `node`, its
`elements` and its `run`, which is null as it starts. The tune waits for a `Future` it gives. What it throws stops the
tune, once the node that was told of last has run. While a tune runs, `close()` stops it, and another call on the
session than that and `stop()` is refused.

A `NodeRun` has the `node`, its `dataset`, the `fits` of each element it calibrated, and in `failures` a `TunerException`
for each it did not. A `Fit` is a `value` and its standard `error`, or null if the fit gives none. A `Dataset` has its
`axes` and `variables` by name. The values of a `Variable` are in `real` and, for I and Q, their Q in `imaginary`, the last
axis varying fastest; `shape` is the length of each axis.

## Without an instrument

`readDataset(folder)` reads a dataset that a session with an `output` recorded, and `analyse(node, folder, element)`
finds in it what the node would. This reads one of the repository, run from
`qrace-tuner/crates/tuner/tests/chips/two_transmons`:

```dart
import 'package:qrace_tuner/qrace_tuner.dart';

const folder = '../../data/resonator_spectroscopy/20240904-151511-375';

Future<void> main() async {
  final fits = await analyse('resonator_spectroscopy', folder, 'q06');
  print(fits['frequency']!.value);
}
```

## Errors

What the library refuses, and what fails on an instrument, is a `TunerException`. Its `message` says why, and its `kind`
which `ErrorKind` it is, as `connection`, `timeout`, `invalidInput` or `analysisFailed`. A value that cannot be used is an
`ArgumentError`, and a call on a session that is closed a `StateError`.
