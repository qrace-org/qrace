# qrace-tuner for Dart

Superconducting qubits tuned up through qrace-control, in Dart 3.10 or later, with no Python: on real instruments, or on the
twin of qrace-control's own package.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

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

The files are in `crates/tuner/tests/chips/two_transmons` of qrace-tuner. The reference,
`docs/src/reference/dart.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `lib/`, `example/` | The package, written by hand over the low layer |
| `generated/` | The low layer, from qrace-control's wrapper generator, which `lib/src/generated` links to. Do not edit it: `CONTRIBUTING.md` says how it is made |
| `lib/src/native/` | The library built for each system, by `scripts/build-library.sh` |

Build and test it with a Rust toolchain and Dart. The tests build qrace-control's package too, for its twin:

```sh
scripts/build-package.sh
scripts/test.sh
```
