# qrace-control for Dart

OpenQASM 3 programs compiled for Qblox clusters and run on them, in Dart 3.10 or later, with no Python. A digital twin of
the instruments and the chip stands in where there is no hardware.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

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

The files are in qrace-control's `crates/twin/twin/examples/data`. It runs on Linux with glibc 2.34 or later
(x86_64 or arm64) and on macOS (arm64).
[The reference](https://qrace-org.github.io/qrace/latest/control/reference/dart.html) has the rest.

| Folder | What it is |
| --- | --- |
| `lib/`, `example/` | The package, written by hand over the low layers |
| `generated/` | The low layers of the library and of its twin, from the wrapper generator. Do not edit them: change the generator. `lib/src/generated` is a link to it |
| `lib/src/native/` | The libraries built for each system, by `scripts/build-libraries.sh` |

Build and test it here, with Dart, or at the root of the repository in the toolchain image:

```sh
scripts/test.sh
scripts/test-package.sh
```
