# Running on a backend

A quantum computer that others use too is run through a server: you send it a circuit as a job, the job waits for its
turn, and you ask for what it measured. The server can be anywhere, also on this computer.

```text
 your program ──► alqontrol ──► tergite-frontend: who may use what
                      │
                      └───────► tergite-backend-rs: compiles the job with rfqontrol ──► instruments, or their twin
```

You need the URL of the server, an app token from its dashboard, and the name of a backend. Each program below
[fits](reference/transpiler.md) a Bell pair to the backend, runs it 1000 times and prints the counts: mostly `00` and
`11`, and a few others as a real device has noise.

In Rust:

```rust
use alqontrol::{Provider, QuantumCircuit, RunOptions, TranspileOptions, transpile};

fn main() -> alqontrol::Result<()> {
    let provider = Provider::new("http://localhost:8002", Some("my-app-token"))?;
    let backend = provider.get_backend("sim_2q")?;

    let mut circuit = QuantumCircuit::new(2, 0)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure_all()?;
    let fitted = transpile(&circuit, &backend.target()?, &TranspileOptions::default())?;

    let job = backend.run(&[fitted.circuit], &RunOptions { shots: 1000 })?;
    println!("{:?}", job.result()?.counts[0]);
    Ok(())
}
```

In Python:

```python,ignore
from alqontrol import Provider, QuantumCircuit, transpile

circuit = QuantumCircuit(2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure_all()

backend = Provider("http://localhost:8002", "my-app-token").get_backend("sim_2q")
fitted = transpile(circuit, backend.target())

job = backend.run(fitted.circuit, shots=1000)
print(job.result().get_counts())
```

In JavaScript, and TypeScript:

```js,ignore
import { Provider, QuantumCircuit, transpile } from '@placeholder/alqontrol';

const circuit = new QuantumCircuit(2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measureAll();

const backend = await new Provider('http://localhost:8002', 'my-app-token').getBackend('sim_2q');
const fitted = await transpile(circuit, await backend.target());

const job = await backend.run(fitted.circuit, { shots: 1000 });
console.log((await job.result()).getCounts());
```

In Java:

```java,ignore
import alqontrol.*;

public class Bell {
    public static void main(String[] args) throws InterruptedException {
        try (Provider provider = new Provider("http://localhost:8002", "my-app-token");
                Backend backend = provider.getBackend("sim_2q");
                QuantumCircuit circuit = new QuantumCircuit(2)) {
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.measureAll();
            try (Target target = backend.target();
                    FittedCircuit fitted = Transpiler.transpile(circuit, target);
                    Job job = backend.run(fitted.circuit(), new RunOptions().withShots(1000))) {
                System.out.println(job.result().getCounts());
            }
        }
    }
}
```

In C#:

```csharp,ignore
using Alqontrol;

using var provider = new Provider("http://localhost:8002", "my-app-token");
using var backend = provider.GetBackend("sim_2q");

using var circuit = new QuantumCircuit(2);
circuit.H(0);
circuit.Cx(0, 1);
circuit.MeasureAll();
using var target = backend.Target();
var fitted = Transpiler.Transpile(circuit, target);

using var job = backend.Run(fitted.Circuit, new RunOptions { Shots = 1000 });
foreach (var (bits, count) in job.Result().GetCounts())
{
    Console.WriteLine($"{bits}: {count}");
}
```

In C++:

```cpp,ignore
#include <iostream>

#include <alqontrol.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(2, 2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure({0, 1}, {0, 1});

    const alqontrol::Provider provider("http://localhost:8002", "my-app-token");
    const auto backend = provider.get_backend("sim_2q");
    const auto fitted = alqontrol::transpile(circuit, backend.target());

    alqontrol::RunOptions options;
    options.shots = 1000;
    const auto job = backend.run(fitted.circuit, options);
    for (const auto& [bits, count] : job.result().get_counts()) {
        std::cout << bits << ": " << count << "\n";
    }
}
```

In Go:

```go,ignore
package main

import (
	"context"
	"fmt"
	"log"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
)

func main() {
	ctx := context.Background()
	circuit := must(alqontrol.NewQuantumCircuit(2, 2))
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.Measure([]int{0, 1}, []int{0, 1})

	provider := must(alqontrol.NewProvider("http://localhost:8002", "my-app-token"))
	backend := must(provider.GetBackend("sim_2q"))
	fitted := must(alqontrol.Transpile(ctx, circuit, must(backend.Target()), nil))

	options := &alqontrol.RunOptions{Shots: 1000}
	job := must(backend.Run([]*alqontrol.QuantumCircuit{fitted.Circuit}, options))
	fmt.Println(must(job.Result(ctx)).GetCounts())
}

func must[Value any](value Value, err error) Value {
	if err != nil {
		log.Fatal(err)
	}
	return value
}
```

In R:

```r,ignore
library(alqontrol)

circuit <- quantum_circuit(2, 2)$h(0)$cx(0, 1)$measure(c(0, 1), c(0, 1))

backend <- provider("http://localhost:8002", "my-app-token")$get_backend("sim_2q")
fitted <- transpile(circuit, backend$target())

job <- backend$run(fitted$circuit, shots = 1000)
print(job$result()$get_counts())
```

In Swift:

```swift,ignore
import Alqontrol

let provider = try Provider(url: "http://localhost:8002", token: "my-app-token")
let backend = try await provider.getBackend("sim_2q")

var circuit = try QuantumCircuit(2)
try circuit.h(0)
try circuit.cx(0, 1)
try circuit.measureAll()
let fitted = try await transpile(circuit, target: try await backend.target())

let job = try await backend.run(fitted.circuit, options: RunOptions(shots: 1000))
print(try await job.result().getCounts())
```

In Ruby:

```ruby,ignore
require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(2, 2)
circuit.h(0).cx(0, 1).measure([0, 1], [0, 1])

provider = Alqontrol::Provider.new('http://localhost:8002', token: 'my-app-token')
backend = provider.get_backend('sim_2q')
fitted = Alqontrol.transpile(circuit, backend.target)

job = backend.run(fitted.circuit, shots: 1000)
job.result.get_counts.each { |bits, count| puts "#{bits}: #{count}" }
```

In Dart:

```dart,ignore
import 'package:alqontrol/alqontrol.dart';

Future<void> main() async {
  final provider = Provider('http://localhost:8002', token: 'my-app-token');
  final backend = await provider.getBackend('sim_2q');

  final circuit = QuantumCircuit(2)
    ..h(0)
    ..cx(0, 1)
    ..measureAll();
  final fitted = await transpile(circuit, await backend.target());

  final job = await backend.run(fitted.circuit, shots: 1000);
  print((await job.result()).getCounts());
}
```

A job may wait for hours. Its id finds it again from another program, on another day: `provider.job(job_id)`.
[The reference](reference/provider.md) has the rest: what a job says of itself, and what can go wrong.
