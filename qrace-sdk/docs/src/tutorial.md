# Tutorial

Here you write five small quantum programs, in the language you like. You need no physics, and no more mathematics
than adding and squaring numbers. The last programs find a prize behind one of four doors with a single look, first on
a perfect computer and then on one that errs, as real ones do.

Install alqontrol first: [Getting started](getting-started.md) leads to the page of your language. Then run each program
as you read. Pick your language once, and the page shows every program in it.

## 1. A coin

An ordinary bit is 0 or 1. A **qubit** is 0 or 1 too when you look at it, which is called **measuring** it. Until then
it may be on its way to both.

A program for qubits is a **circuit**: a list of steps, called **gates**, and measurements. This one has one qubit,
which starts as 0. The gate `h` makes it a fair coin. Then it is measured, and the whole is run 1000 times:

```python
from alqontrol import QuantumCircuit, simulate

circuit = QuantumCircuit(1)
circuit.h(0)
circuit.measure_all()

for bits, count in simulate(circuit, shots=1000).get_counts().items():
    print(f"{bits}: {count}")
```

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(1);
circuit.h(0);
circuit.measureAll();

const result = await simulate(circuit, { shots: 1000 });
for (const [bits, count] of result.getCounts()) {
  console.log(`${bits}: ${count}`);
}
```

```java
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.Simulator;

public class Tutorial {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(1)) {
            circuit.h(0);
            circuit.measureAll();

            var options = new SimulationOptions().withShots(1000);
            var counts = Simulator.simulate(circuit, options).getCounts();
            counts.forEach((bits, count) -> System.out.println(bits + ": " + count));
        }
    }
}
```

```csharp
using Alqontrol;

using var circuit = new QuantumCircuit(1);
circuit.H(0);
circuit.MeasureAll();

var options = new SimulationOptions { Shots = 1000 };
foreach (var (bits, count) in Simulator.Simulate(circuit, options).GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

```cpp
#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(1);
    circuit.h(0);
    circuit.measure_all();

    alqontrol::SimulationOptions options;
    options.shots = 1000;
    for (const auto& [bits, count] : alqontrol::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

```go
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(1, 0)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.MeasureAll()

	options := &alqontrol.SimulationOptions{Shots: 1000}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(result.GetCounts())
}
```

```rust
use alqontrol::{QuantumCircuit, SimulationOptions, simulate};

fn main() -> alqontrol::Result<()> {
    let mut circuit = QuantumCircuit::new(1, 0)?;
    circuit.h(0)?;
    circuit.measure_all()?;

    let options = SimulationOptions { shots: 1000, ..SimulationOptions::default() };
    for (bits, count) in &simulate(&circuit, &options)?.counts {
        println!("{bits}: {count}");
    }
    Ok(())
}
```

```swift
import Alqontrol

var circuit = try QuantumCircuit(1)
try circuit.h(0)
try circuit.measureAll()

let options = SimulationOptions(shots: 1000)
for (bits, count) in try await simulate(circuit, options: options).getCounts().sorted(by: <) {
    print("\(bits): \(count)")
}
```

```dart
import 'package:alqontrol/alqontrol.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(1)
    ..h(0)
    ..measureAll();

  final result = await simulate(circuit, shots: 1000);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));
}
```

```ruby
require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(1)
circuit.h(0)
circuit.measure_all

counts = Alqontrol.simulate(circuit, shots: 1000).get_counts
counts.each { |bits, count| puts "#{bits}: #{count}" }
```

```r
library(alqontrol)

circuit <- quantum_circuit(1)
circuit$h(0)
circuit$measure_all()

simulate(circuit, shots = 1000)$counts
```

It prints how often each value was measured, some languages in a form of their own:

```text
0: 506
1: 494
```

Your numbers differ a little, as they do for 1000 tosses of a coin. The circuit can be drawn too, with `draw`. Time runs
from left to right, and `M` is the measurement:

```text
        ┌───┐┌─┐
   q_0: ┤ H ├┤M├
        └───┘└╥┘
meas: 1/══════╩═
              0
```

## 2. A coin that is no coin

Toss a coin twice, and it is still a coin. Try it with a qubit: add a second `h` after the first. Every run now gives 0.
The second gate undid the first, so the qubit cannot have been a 0 or a 1 that we just did not know.

What it has are two numbers, one for 0 and one for 1, called **amplitudes**. The square of each is the chance to measure
that value. What makes them more than chances is that they can be negative, and so cancel one another:

- `h` turns a 0 into the amplitudes 0.71 and 0.71. Each squared is one half: a fair coin.
- `h` turns a 1 into 0.71 and **−0.71**. That is a fair coin as well, and yet another one.
- A second `h` acts on both parts of the first coin. The ways that lead to 1 are 0.5 and −0.5, and cancel. Those that
  lead to 0 are 0.5 and 0.5, and add up to 1.

The gate `z` changes the sign of the amplitude of 1. Measured right away, nobody would see it: a square has no sign. But
put it between the two `h`, and now the ways that lead to 0 cancel:

```python
from alqontrol import QuantumCircuit, simulate

circuit = QuantumCircuit(1)
circuit.h(0)
circuit.z(0)
circuit.h(0)
circuit.measure_all()

for bits, count in simulate(circuit, shots=1000).get_counts().items():
    print(f"{bits}: {count}")
```

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(1);
circuit.h(0);
circuit.z(0);
circuit.h(0);
circuit.measureAll();

const result = await simulate(circuit, { shots: 1000 });
for (const [bits, count] of result.getCounts()) {
  console.log(`${bits}: ${count}`);
}
```

```java
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.Simulator;

public class Tutorial {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(1)) {
            circuit.h(0);
            circuit.z(0);
            circuit.h(0);
            circuit.measureAll();

            var options = new SimulationOptions().withShots(1000);
            var counts = Simulator.simulate(circuit, options).getCounts();
            counts.forEach((bits, count) -> System.out.println(bits + ": " + count));
        }
    }
}
```

```csharp
using Alqontrol;

using var circuit = new QuantumCircuit(1);
circuit.H(0);
circuit.Z(0);
circuit.H(0);
circuit.MeasureAll();

var options = new SimulationOptions { Shots = 1000 };
foreach (var (bits, count) in Simulator.Simulate(circuit, options).GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

```cpp
#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(1);
    circuit.h(0);
    circuit.z(0);
    circuit.h(0);
    circuit.measure_all();

    alqontrol::SimulationOptions options;
    options.shots = 1000;
    for (const auto& [bits, count] : alqontrol::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

```go
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(1, 0)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.Z(0)
	circuit.H(0)
	circuit.MeasureAll()

	options := &alqontrol.SimulationOptions{Shots: 1000}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(result.GetCounts())
}
```

```rust
use alqontrol::{QuantumCircuit, SimulationOptions, simulate};

fn main() -> alqontrol::Result<()> {
    let mut circuit = QuantumCircuit::new(1, 0)?;
    circuit.h(0)?;
    circuit.z(0)?;
    circuit.h(0)?;
    circuit.measure_all()?;

    let options = SimulationOptions { shots: 1000, ..SimulationOptions::default() };
    for (bits, count) in &simulate(&circuit, &options)?.counts {
        println!("{bits}: {count}");
    }
    Ok(())
}
```

```swift
import Alqontrol

var circuit = try QuantumCircuit(1)
try circuit.h(0)
try circuit.z(0)
try circuit.h(0)
try circuit.measureAll()

let options = SimulationOptions(shots: 1000)
for (bits, count) in try await simulate(circuit, options: options).getCounts().sorted(by: <) {
    print("\(bits): \(count)")
}
```

```dart
import 'package:alqontrol/alqontrol.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(1)
    ..h(0)
    ..z(0)
    ..h(0)
    ..measureAll();

  final result = await simulate(circuit, shots: 1000);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));
}
```

```ruby
require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(1)
circuit.h(0)
circuit.z(0)
circuit.h(0)
circuit.measure_all

counts = Alqontrol.simulate(circuit, shots: 1000).get_counts
counts.each { |bits, count| puts "#{bits}: #{count}" }
```

```r
library(alqontrol)

circuit <- quantum_circuit(1)
circuit$h(0)
circuit$z(0)
circuit$h(0)
circuit$measure_all()

simulate(circuit, shots = 1000)$counts
```

```text
1: 1000
```

This is the whole trick of quantum computing: make the ways to a wrong answer cancel, and those to the right one add up.

## 3. Two coins that agree

Two qubits have four values, `00`, `01`, `10` and `11`, with an amplitude for each. The qubits are counted from 0 and
from the right, as the digits of a number are: in `01`, qubit 0 is 1.

The gate `cx` takes two qubits, and flips the second if the first is 1. Toss the first, and let `cx` copy the outcome
onto the other:

```python
from alqontrol import QuantumCircuit, simulate

circuit = QuantumCircuit(2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure_all()

for bits, count in simulate(circuit, shots=1000).get_counts().items():
    print(f"{bits}: {count}")
```

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measureAll();

const result = await simulate(circuit, { shots: 1000 });
for (const [bits, count] of result.getCounts()) {
  console.log(`${bits}: ${count}`);
}
```

```java
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.Simulator;

public class Tutorial {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(2)) {
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.measureAll();

            var options = new SimulationOptions().withShots(1000);
            var counts = Simulator.simulate(circuit, options).getCounts();
            counts.forEach((bits, count) -> System.out.println(bits + ": " + count));
        }
    }
}
```

```csharp
using Alqontrol;

using var circuit = new QuantumCircuit(2);
circuit.H(0);
circuit.Cx(0, 1);
circuit.MeasureAll();

var options = new SimulationOptions { Shots = 1000 };
foreach (var (bits, count) in Simulator.Simulate(circuit, options).GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

```cpp
#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure_all();

    alqontrol::SimulationOptions options;
    options.shots = 1000;
    for (const auto& [bits, count] : alqontrol::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

```go
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(2, 0)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.MeasureAll()

	options := &alqontrol.SimulationOptions{Shots: 1000}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(result.GetCounts())
}
```

```rust
use alqontrol::{QuantumCircuit, SimulationOptions, simulate};

fn main() -> alqontrol::Result<()> {
    let mut circuit = QuantumCircuit::new(2, 0)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure_all()?;

    let options = SimulationOptions { shots: 1000, ..SimulationOptions::default() };
    for (bits, count) in &simulate(&circuit, &options)?.counts {
        println!("{bits}: {count}");
    }
    Ok(())
}
```

```swift
import Alqontrol

var circuit = try QuantumCircuit(2)
try circuit.h(0)
try circuit.cx(0, 1)
try circuit.measureAll()

let options = SimulationOptions(shots: 1000)
for (bits, count) in try await simulate(circuit, options: options).getCounts().sorted(by: <) {
    print("\(bits): \(count)")
}
```

```dart
import 'package:alqontrol/alqontrol.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2)
    ..h(0)
    ..cx(0, 1)
    ..measureAll();

  final result = await simulate(circuit, shots: 1000);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));
}
```

```ruby
require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure_all

counts = Alqontrol.simulate(circuit, shots: 1000).get_counts
counts.each { |bits, count| puts "#{bits}: #{count}" }
```

```r
library(alqontrol)

circuit <- quantum_circuit(2)
circuit$h(0)
circuit$cx(0, 1)
circuit$measure_all()

simulate(circuit, shots = 1000)$counts
```

```text
00: 506
11: 494
```

Each qubit alone is a fair coin, and yet they always agree. Two coins that somebody set alike would agree too, but those
are heads or tails before anyone looks, and these are neither. They are **entangled**: there is no saying what one of them
is without the other.

## 4. A search with one look

There is a prize behind one of four doors, `00`, `01`, `10` and `11`. You would open up to three doors to know where it
is. A quantum computer needs to look once.

1. **Go to all the doors.** An `h` on each qubit gives the four values the same amplitude, 0.5.
2. **Look.** The gate `cz` changes the sign of the amplitude of `11` and of no other: the prize is there. The amplitudes
   are 0.5, 0.5, 0.5 and −0.5. Measured now, each door would still come up a quarter of the time.
3. **Make the sign count.** The rest mirrors each amplitude at the average of the four, which is 0.25. The 0.5 lies 0.25
   above it, and lands 0.25 below, at 0. The −0.5 lies 0.75 below it, and lands 0.75 above, at 1.

```python
from alqontrol import QuantumCircuit, simulate

circuit = QuantumCircuit(2)
circuit.h(0)
circuit.h(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.z(0)
circuit.z(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.measure_all()

for bits, count in simulate(circuit, shots=1000).get_counts().items():
    print(f"{bits}: {count}")
```

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2);
circuit.h(0);
circuit.h(1);
circuit.cz(0, 1);
circuit.h(0);
circuit.h(1);
circuit.z(0);
circuit.z(1);
circuit.cz(0, 1);
circuit.h(0);
circuit.h(1);
circuit.measureAll();

const result = await simulate(circuit, { shots: 1000 });
for (const [bits, count] of result.getCounts()) {
  console.log(`${bits}: ${count}`);
}
```

```java
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.Simulator;

public class Tutorial {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(2)) {
            circuit.h(0);
            circuit.h(1);
            circuit.cz(0, 1);
            circuit.h(0);
            circuit.h(1);
            circuit.z(0);
            circuit.z(1);
            circuit.cz(0, 1);
            circuit.h(0);
            circuit.h(1);
            circuit.measureAll();

            var options = new SimulationOptions().withShots(1000);
            var counts = Simulator.simulate(circuit, options).getCounts();
            counts.forEach((bits, count) -> System.out.println(bits + ": " + count));
        }
    }
}
```

```csharp
using Alqontrol;

using var circuit = new QuantumCircuit(2);
circuit.H(0);
circuit.H(1);
circuit.Cz(0, 1);
circuit.H(0);
circuit.H(1);
circuit.Z(0);
circuit.Z(1);
circuit.Cz(0, 1);
circuit.H(0);
circuit.H(1);
circuit.MeasureAll();

var options = new SimulationOptions { Shots = 1000 };
foreach (var (bits, count) in Simulator.Simulate(circuit, options).GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

```cpp
#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(2);
    circuit.h(0);
    circuit.h(1);
    circuit.cz(0, 1);
    circuit.h(0);
    circuit.h(1);
    circuit.z(0);
    circuit.z(1);
    circuit.cz(0, 1);
    circuit.h(0);
    circuit.h(1);
    circuit.measure_all();

    alqontrol::SimulationOptions options;
    options.shots = 1000;
    for (const auto& [bits, count] : alqontrol::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

```go
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(2, 0)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.H(1)
	circuit.CZ(0, 1)
	circuit.H(0)
	circuit.H(1)
	circuit.Z(0)
	circuit.Z(1)
	circuit.CZ(0, 1)
	circuit.H(0)
	circuit.H(1)
	circuit.MeasureAll()

	options := &alqontrol.SimulationOptions{Shots: 1000}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(result.GetCounts())
}
```

```rust
use alqontrol::{QuantumCircuit, SimulationOptions, simulate};

fn main() -> alqontrol::Result<()> {
    let mut circuit = QuantumCircuit::new(2, 0)?;
    circuit.h(0)?;
    circuit.h(1)?;
    circuit.cz(0, 1)?;
    circuit.h(0)?;
    circuit.h(1)?;
    circuit.z(0)?;
    circuit.z(1)?;
    circuit.cz(0, 1)?;
    circuit.h(0)?;
    circuit.h(1)?;
    circuit.measure_all()?;

    let options = SimulationOptions { shots: 1000, ..SimulationOptions::default() };
    for (bits, count) in &simulate(&circuit, &options)?.counts {
        println!("{bits}: {count}");
    }
    Ok(())
}
```

```swift
import Alqontrol

var circuit = try QuantumCircuit(2)
try circuit.h(0)
try circuit.h(1)
try circuit.cz(0, 1)
try circuit.h(0)
try circuit.h(1)
try circuit.z(0)
try circuit.z(1)
try circuit.cz(0, 1)
try circuit.h(0)
try circuit.h(1)
try circuit.measureAll()

let options = SimulationOptions(shots: 1000)
for (bits, count) in try await simulate(circuit, options: options).getCounts().sorted(by: <) {
    print("\(bits): \(count)")
}
```

```dart
import 'package:alqontrol/alqontrol.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2)
    ..h(0)
    ..h(1)
    ..cz(0, 1)
    ..h(0)
    ..h(1)
    ..z(0)
    ..z(1)
    ..cz(0, 1)
    ..h(0)
    ..h(1)
    ..measureAll();

  final result = await simulate(circuit, shots: 1000);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));
}
```

```ruby
require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(2)
circuit.h(0)
circuit.h(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.z(0)
circuit.z(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.measure_all

counts = Alqontrol.simulate(circuit, shots: 1000).get_counts
counts.each { |bits, count| puts "#{bits}: #{count}" }
```

```r
library(alqontrol)

circuit <- quantum_circuit(2)
circuit$h(0)
circuit$h(1)
circuit$cz(0, 1)
circuit$h(0)
circuit$h(1)
circuit$z(0)
circuit$z(1)
circuit$cz(0, 1)
circuit$h(0)
circuit$h(1)
circuit$measure_all()

simulate(circuit, shots = 1000)$counts
```

```text
11: 1000
```

The first `cz` is all that knows where the prize is. To hide it behind `00`, put a `z` on each qubit right after that
`cz`. A `z` turns the sign of the values in which its qubit is 1, so the signs of the four are then as if `00` had been
changed. (All four signs are turned round too, which no measurement can tell.) Run it, and look again.

This is Grover's algorithm. With more doors, the look and the mirror are repeated, and still far less often than doors
would be opened: about 800 times for a million doors. [Ready-made circuits](reference/algorithms.md) has it for any
number of qubits.

## 5. A computer that errs

So far the computer was perfect. In a real one, each gate goes wrong now and then. The simulator can do so too: here one
gate in a hundred on a single qubit is followed by an error, and `cz` errs twice as often on each of its qubits.

```python
from alqontrol import NoiseModel, QuantumCircuit, simulate

circuit = QuantumCircuit(2)
circuit.h(0)
circuit.h(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.z(0)
circuit.z(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.measure_all()

noise = NoiseModel(depolarizing=0.01, depolarizing_two_qubit=0.02)
for bits, count in simulate(circuit, shots=1000, noise=noise).get_counts().items():
    print(f"{bits}: {count}")
```

```js
import { QuantumCircuit, simulate } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2);
circuit.h(0);
circuit.h(1);
circuit.cz(0, 1);
circuit.h(0);
circuit.h(1);
circuit.z(0);
circuit.z(1);
circuit.cz(0, 1);
circuit.h(0);
circuit.h(1);
circuit.measureAll();

const noise = { depolarizing: 0.01, depolarizingTwoQubit: 0.02 };
const result = await simulate(circuit, { shots: 1000, noise });
for (const [bits, count] of result.getCounts()) {
  console.log(`${bits}: ${count}`);
}
```

```java
import alqontrol.NoiseModel;
import alqontrol.QuantumCircuit;
import alqontrol.SimulationOptions;
import alqontrol.Simulator;

public class Tutorial {
    public static void main(String[] args) {
        try (QuantumCircuit circuit = new QuantumCircuit(2)) {
            circuit.h(0);
            circuit.h(1);
            circuit.cz(0, 1);
            circuit.h(0);
            circuit.h(1);
            circuit.z(0);
            circuit.z(1);
            circuit.cz(0, 1);
            circuit.h(0);
            circuit.h(1);
            circuit.measureAll();

            var noise = new NoiseModel().withDepolarizing(0.01).withDepolarizingTwoQubit(0.02);
            var options = new SimulationOptions().withShots(1000).withNoise(noise);
            var counts = Simulator.simulate(circuit, options).getCounts();
            counts.forEach((bits, count) -> System.out.println(bits + ": " + count));
        }
    }
}
```

```csharp
using Alqontrol;

using var circuit = new QuantumCircuit(2);
circuit.H(0);
circuit.H(1);
circuit.Cz(0, 1);
circuit.H(0);
circuit.H(1);
circuit.Z(0);
circuit.Z(1);
circuit.Cz(0, 1);
circuit.H(0);
circuit.H(1);
circuit.MeasureAll();

var noise = new NoiseModel { Depolarizing = 0.01, DepolarizingTwoQubit = 0.02 };
var options = new SimulationOptions { Shots = 1000, Noise = noise };
foreach (var (bits, count) in Simulator.Simulate(circuit, options).GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

```cpp
#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(2);
    circuit.h(0);
    circuit.h(1);
    circuit.cz(0, 1);
    circuit.h(0);
    circuit.h(1);
    circuit.z(0);
    circuit.z(1);
    circuit.cz(0, 1);
    circuit.h(0);
    circuit.h(1);
    circuit.measure_all();

    alqontrol::NoiseModel noise;
    noise.depolarizing = 0.01;
    noise.depolarizing_two_qubit = 0.02;
    alqontrol::SimulationOptions options;
    options.shots = 1000;
    options.noise = noise;
    for (const auto& [bits, count] : alqontrol::simulate(circuit, options).get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

```go
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(2, 0)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.H(1)
	circuit.CZ(0, 1)
	circuit.H(0)
	circuit.H(1)
	circuit.Z(0)
	circuit.Z(1)
	circuit.CZ(0, 1)
	circuit.H(0)
	circuit.H(1)
	circuit.MeasureAll()

	options := &alqontrol.SimulationOptions{
		Shots: 1000,
		Noise: &alqontrol.NoiseModel{Depolarizing: 0.01, DepolarizingTwoQubit: 0.02},
	}
	result, err := alqontrol.Simulate(context.Background(), circuit, options)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(result.GetCounts())
}
```

```rust
use alqontrol::{NoiseModel, QuantumCircuit, SimulationOptions, simulate};

fn main() -> alqontrol::Result<()> {
    let mut circuit = QuantumCircuit::new(2, 0)?;
    circuit.h(0)?;
    circuit.h(1)?;
    circuit.cz(0, 1)?;
    circuit.h(0)?;
    circuit.h(1)?;
    circuit.z(0)?;
    circuit.z(1)?;
    circuit.cz(0, 1)?;
    circuit.h(0)?;
    circuit.h(1)?;
    circuit.measure_all()?;

    let noise = NoiseModel {
        depolarizing: 0.01,
        depolarizing_two_qubit: 0.02,
        ..NoiseModel::default()
    };
    let options = SimulationOptions { shots: 1000, noise, ..SimulationOptions::default() };
    for (bits, count) in &simulate(&circuit, &options)?.counts {
        println!("{bits}: {count}");
    }
    Ok(())
}
```

```swift
import Alqontrol

var circuit = try QuantumCircuit(2)
try circuit.h(0)
try circuit.h(1)
try circuit.cz(0, 1)
try circuit.h(0)
try circuit.h(1)
try circuit.z(0)
try circuit.z(1)
try circuit.cz(0, 1)
try circuit.h(0)
try circuit.h(1)
try circuit.measureAll()

let noise = NoiseModel(depolarizing: 0.01, depolarizingTwoQubit: 0.02)
let options = SimulationOptions(shots: 1000, noise: noise)
for (bits, count) in try await simulate(circuit, options: options).getCounts().sorted(by: <) {
    print("\(bits): \(count)")
}
```

```dart
import 'package:alqontrol/alqontrol.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2)
    ..h(0)
    ..h(1)
    ..cz(0, 1)
    ..h(0)
    ..h(1)
    ..z(0)
    ..z(1)
    ..cz(0, 1)
    ..h(0)
    ..h(1)
    ..measureAll();

  const noise = NoiseModel(depolarizing: 0.01, depolarizingTwoQubit: 0.02);
  final result = await simulate(circuit, shots: 1000, noise: noise);
  result.getCounts().forEach((bits, count) => print('$bits: $count'));
}
```

```ruby
require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(2)
circuit.h(0)
circuit.h(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.z(0)
circuit.z(1)
circuit.cz(0, 1)
circuit.h(0)
circuit.h(1)
circuit.measure_all

noise = { depolarizing: 0.01, depolarizing_two_qubit: 0.02 }
counts = Alqontrol.simulate(circuit, shots: 1000, noise: noise).get_counts
counts.each { |bits, count| puts "#{bits}: #{count}" }
```

```r
library(alqontrol)

circuit <- quantum_circuit(2)
circuit$h(0)
circuit$h(1)
circuit$cz(0, 1)
circuit$h(0)
circuit$h(1)
circuit$z(0)
circuit$z(1)
circuit$cz(0, 1)
circuit$h(0)
circuit$h(1)
circuit$measure_all()

noise <- noise_model(depolarizing = 0.01, depolarizing_two_qubit = 0.02)
simulate(circuit, shots = 1000, noise = noise)$counts
```

```text
00: 25
01: 40
10: 62
11: 873
```

The right door is still found almost nine times out of ten. But every gate adds its errors, so a long circuit ends in nothing
but noise. That is why a short circuit is a good one, and why [fitting a circuit to a device](reference/transpiler.md)
is worth the work.

## Where to go next

- [Running on hardware](running-on-hardware.md) sends a circuit to a real cluster, or to a model of one.
- [Circuits](reference/circuit.md) has all the gates, and [Drawing](reference/drawing.md) shows them.
- [Observables](reference/observables.md) are how a circuit is asked for a number, such as an energy, in place of bits.
- The programs you wrote are [OpenQASM 3](https://openqasm.com), a language for quantum computers. `to_qasm` shows it.
