# qrace for Swift

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, simulated and fitted to a device in Swift,
with no Python.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```swift
import Qrace

var circuit = try QuantumCircuit(2, 2)
try circuit.h(0)
try circuit.cx(0, 1)
try circuit.measure([0, 1], [0, 1])
print(try circuit.draw())

let result = try await simulate(circuit, options: SimulationOptions(shots: 1000))
for (bits, count) in result.getCounts().sorted(by: <) {
    print("\(bits): \(count)")
}
```

It needs Swift 6 or later, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS 14 or later (arm64).
