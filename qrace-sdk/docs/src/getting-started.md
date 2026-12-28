# Getting started

The library is used from a terminal, from Rust, from JavaScript, from C#, from Java, from C++, from
Swift, from Python, from Ruby, from Dart, from R, from Go and from [C](reference/c.md).

## From a terminal

`examples/bell.qasm` is a Bell pair: two qubits that are always measured alike.

```qasm
OPENQASM 3.0;
include "stdgates.inc";

qubit[2] q;
bit[2] c;

h q[0];
cx q[0], q[1];
c = measure q;
```

Install the `alq` command, draw the program and run it:

```bash
cargo install --path crates/interface/cli
```

```bash
alq draw examples/bell.qasm
```

```text
     ┌───┐     ┌─┐
q_0: ┤ H ├──■──┤M├───
     └───┘┌─┴─┐└╥┘┌─┐
q_1: ─────┤ X ├─╫─┤M├
          └───┘ ║ └╥┘
c: 2/═══════════╩══╩═
                0  1
```

```bash
alq run examples/bell.qasm --shots 1000 --seed 7
```

```text
1000 shots, seed 7
00  506  ████████████████████████████████████████
11  494  ███████████████████████████████████████
```

Only `00` and `11` are counted, each about half the time. [The alq command](reference/cli.md) has the rest.

## From Rust

The same circuit is built with Qiskit's methods:

```rust
use alqontrol::{DrawOptions, QuantumCircuit, SimulationOptions, draw, simulate};

fn main() -> alqontrol::Result<()> {
    let mut circuit = QuantumCircuit::new(2, 2)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure(0, 0)?;
    circuit.measure(1, 1)?;

    print!("{}", draw(&circuit, &DrawOptions::default())?);

    let options = SimulationOptions { shots: 1000, ..SimulationOptions::default() };
    let result = simulate(&circuit, &options)?;
    for (bits, count) in &result.counts {
        println!("{bits}: {count}");
    }

    print!("{}", circuit.to_qasm());
    Ok(())
}
```

```bash
cargo run -p alqontrol --example bell
```

`to_qasm` gives the OpenQASM 3 program the circuit is, which is what
[rfqontrol](https://github.com/chalmersnextlabs/rfqontrol) runs on a cluster. To run it on a quantum computer that others
use too, [send it as a job](running-on-a-backend.md).

## From JavaScript

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2, 2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measure([0, 1], [0, 1]);
console.log(circuit.draw());

const result = await simulate(circuit, { shots: 1000 });
console.log(result.getCounts());
```

[JavaScript and TypeScript](reference/javascript.md) says how to make the package, which is not published yet, and
what else it has.

## From C\#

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

[C#](reference/csharp.md) says how to make the package, which is not published yet either, and what else it has.

## From Java

```java
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.Simulator;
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

[Java](reference/java.md) says how to make the package, which is not published yet either, and what else it has.

## From C++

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

[C++](reference/cpp.md) says how to make the package, which is not published yet either, and what else it has.

## From Swift

```swift
import Alqontrol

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

[Swift](reference/swift.md) says how to make the package, which is not published yet either, and what else it has.

## From Python

```python
from alqontrol import QuantumCircuit, simulate

circuit = QuantumCircuit(2, 2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure([0, 1], [0, 1])
print(circuit.draw())

for bits, count in simulate(circuit, shots=1000).get_counts().items():
    print(f"{bits}: {count}")
```

[Python](reference/python.md) says how to make the wheel, which is not published yet either, and what else it has.

## From Ruby

```ruby
require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(2, 2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure([0, 1], [0, 1])
puts circuit.draw

Alqontrol.simulate(circuit, shots: 1000).get_counts.each { |bits, count| puts "#{bits}: #{count}" }
```

[Ruby](reference/ruby.md) says how to make the gem, which is not published yet either, and what else it has.

## From Dart

```dart
import 'package:alqontrol/alqontrol.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2, 2)
    ..h(0)
    ..cx(0, 1)
    ..measure([0, 1], [0, 1]);
  print(circuit.draw());

  final result = await simulate(circuit, shots: 1000);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));
}
```

[Dart](reference/dart.md) says how to make the package, which is not published yet either, and what else it has.

## From R

```r
library(alqontrol)

circuit <- quantum_circuit(2, 2)
circuit$h(0)
circuit$cx(0, 1)
circuit$measure(c(0, 1), c(0, 1))
print(circuit)

simulate(circuit, shots = 1000)$counts
```

[R](reference/r.md) says how to make the package, which is not published yet either, and what else it has.

## From Go

```go
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(2, 2)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.Measure([]int{0, 1}, []int{0, 1})
	drawing, err := circuit.Draw(nil)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(drawing)

	options := &alqontrol.SimulationOptions{Shots: 1000}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(result.GetCounts())
}
```

[Go](reference/go.md) says how to make the package, which is not published yet either, and what else it has.

## Next

- [Tutorial](tutorial.md): what qubits are good for, in five small programs. It needs no physics.
- [Circuits](reference/circuit.md): every gate and method.
- [Simulating](reference/simulator.md): shots, seeds, counts and memory.
- [Drawing](reference/drawing.md): what each mark of a drawing means.
- [What a program comes to](reference/evaluation.md): the OpenQASM 3 that is understood so far.
