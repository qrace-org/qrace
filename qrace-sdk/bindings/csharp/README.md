# alqontrol for C#

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, and simulated in .NET, with no Python.

> `Placeholder.Alqontrol` stands for the name of the package, which is not chosen yet. Nothing is published.

```csharp
using Alqontrol;

using var circuit = new QuantumCircuit(2, 2);
circuit.H(0);
circuit.Cx(0, 1);
circuit.Measure([0, 1], [0, 1]);
Console.WriteLine(circuit.Draw());

var result = Simulator.Simulate(circuit, new SimulationOptions { Shots = 1000 });
foreach (var (bits, count) in result.GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

It needs .NET 8 or later, on Linux with glibc 2.35 or later (x86_64 or arm64) or on macOS (arm64).
