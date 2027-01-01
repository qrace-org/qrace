# qrace for Java

Quantum circuits as OpenQASM 3 programs: built with Qiskit's names, drawn, and simulated on the JVM, with no Python.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```java
import qrace.QuantumCircuit;
import qrace.SimulationOptions;
import qrace.Simulator;
import java.util.List;

public class Bell {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(2, 2)) {
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.measure(List.of(0, 1), List.of(0, 1));
            System.out.println(circuit.draw());

            var result = Simulator.simulate(circuit, new SimulationOptions().withShots(1000));
            result.getCounts().forEach((bits, count) -> System.out.println(bits + ": " + count));
        }
    }
}
```

It needs Java 22 or later, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS (arm64). Run a program with
`--enable-native-access=ALL-UNNAMED`, as Java warns of a package that calls a library of C.
[The reference](https://qrace-org.github.io/qrace/latest/sdk/reference/java.html) has the rest.
