# alqontrol for C++

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, simulated and fitted to a device in C++,
with no Python.

> The package has no name in any registry yet. Nothing is published.

```cpp
#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(2, 2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure({0, 1}, {0, 1});
    std::cout << circuit.draw() << "\n";

    alqontrol::SimulationOptions options;
    options.shots = 1000;
    for (const auto& [bits, count] : alqontrol::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

It needs a compiler for C++17, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS (arm64).
