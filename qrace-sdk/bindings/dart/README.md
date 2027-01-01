# qrace for Dart

Quantum circuits on OpenQASM 3: built with Qiskit's names, drawn, simulated and fitted to a device, in Dart 3.10 or
later.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```dart
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2)
    ..h(0)
    ..cx(0, 1)
    ..measureAll();
  print(circuit.draw());

  final result = await simulate(circuit, shots: 1000);
  print(result.getCounts());
}
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64), and on macOS (arm64).
[The reference](https://qrace-org.github.io/qrace/latest/sdk/reference/dart.html) has the rest.

| Folder | What it is |
| --- | --- |
| `lib/`, `example/` | The package, written by hand over the low layer |
| `generated/` | The low layer, from qrace-control's wrapper generator. Do not edit it: change the C ABI, or the generator. `lib/src/generated` is a link to it |
| `lib/src/native/` | The library built for each system, by `scripts/build-library.sh` |

Build and test it here, with Rust and Dart:

```sh
scripts/test.sh
scripts/test-package.sh
scripts/test-on-twin.sh
```
