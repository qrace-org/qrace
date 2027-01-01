# Running on a backend

A quantum computer that others use too is run through a server: you send it a circuit as a job, the job waits for its
turn, and you ask for what it measured. The server can be anywhere, also on this computer.

```text
 your program ──► qrace ──► qrace-cloud: who may use what
                               │
                               └──► qrace-runner: compiles the job with qrace-control ──► instruments, or their twin
```

You need the URL of the server, a token and the name of a backend. The server is a
[qrace-cloud](https://qrace-org.github.io/qrace-cloud/latest/): make the token on its page Tokens, for the project whose time
your jobs take. If you have none, [its tutorial](https://qrace-org.github.io/qrace-cloud/latest/tutorial.html) starts one on
your computer, with a simulated chip. A runner without a cloud takes [a key](reference/provider.md#straight-to-a-runner)
in place of a token.

Each program below
[fits](reference/transpiler.md) a Bell pair to the backend, runs it 1000 times and prints the counts: mostly `00` and
`11`, and a few others as a real device has noise.

In Rust:

```rust
use qrace::{Provider, QuantumCircuit, RunOptions, TranspileOptions, transpile};

fn main() -> qrace::Result<()> {
    let provider = Provider::new("http://localhost:8012/api/v1", "my-token")?;
    let backend = provider.get_backend("sim_2q")?;

    let mut circuit = QuantumCircuit::new(2, 0)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure_all()?;
    let fitted = transpile(&circuit, &backend.target()?, &TranspileOptions::default())?;

    let options = RunOptions { shots: 1000, ..RunOptions::default() };
    let job = backend.run(&[fitted.circuit], &options)?;
    println!("{:?}", job.result()?.counts[0]);
    Ok(())
}
```

In Python:

```python,ignore
from qrace import Provider, QuantumCircuit, transpile

circuit = QuantumCircuit(2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure_all()

backend = Provider("http://localhost:8012/api/v1", "my-token").get_backend("sim_2q")
fitted = transpile(circuit, backend.target())

job = backend.run(fitted.circuit, shots=1000)
print(job.result().get_counts())
```

In JavaScript, and TypeScript:

```js,ignore
import { Provider, QuantumCircuit, transpile } from 'qrace';

const circuit = new QuantumCircuit(2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measureAll();

const backend = await new Provider('http://localhost:8012/api/v1', 'my-token').getBackend('sim_2q');
const fitted = await transpile(circuit, await backend.target());

const job = await backend.run(fitted.circuit, { shots: 1000 });
console.log((await job.result()).getCounts());
```

In Java:

```java,ignore
import qrace.*;

public class Bell {
    public static void main(String[] args) throws InterruptedException {
        try (Provider provider = new Provider("http://localhost:8012/api/v1", "my-token");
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
using Qrace;

using var provider = new Provider("http://localhost:8012/api/v1", "my-token");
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

#include <qrace.hpp>

int main() {
    qrace::QuantumCircuit circuit(2, 2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure({0, 1}, {0, 1});

    const qrace::Provider provider("http://localhost:8012/api/v1", "my-token");
    const auto backend = provider.get_backend("sim_2q");
    const auto fitted = qrace::transpile(circuit, backend.target());

    qrace::RunOptions options;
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

	qrace "github.com/qrace-org/qrace-go/sdk"
)

func main() {
	ctx := context.Background()
	circuit := must(qrace.NewQuantumCircuit(2, 2))
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.Measure([]int{0, 1}, []int{0, 1})

	provider := must(qrace.NewProvider("http://localhost:8012/api/v1", "my-token"))
	backend := must(provider.GetBackend(ctx, "sim_2q"))
	fitted := must(qrace.Transpile(ctx, circuit, must(backend.Target(ctx)), nil))

	options := &qrace.RunOptions{Shots: 1000}
	job := must(backend.Run(ctx, []*qrace.QuantumCircuit{fitted.Circuit}, options))
	fmt.Println(must(must(job.Result(ctx)).GetCounts()))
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
library(qrace)

circuit <- quantum_circuit(2, 2)$h(0)$cx(0, 1)$measure(c(0, 1), c(0, 1))

backend <- provider("http://localhost:8012/api/v1", "my-token")$get_backend("sim_2q")
fitted <- transpile(circuit, backend$target())

job <- backend$run(fitted$circuit, shots = 1000)
print(job$result()$get_counts())
```

In Swift:

```swift,ignore
import Qrace

let provider = try Provider(url: "http://localhost:8012/api/v1", token: "my-token")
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
require 'qrace'

circuit = Qrace::QuantumCircuit.new(2, 2)
circuit.h(0).cx(0, 1).measure([0, 1], [0, 1])

provider = Qrace::Provider.new('http://localhost:8012/api/v1', token: 'my-token')
backend = provider.get_backend('sim_2q')
fitted = Qrace.transpile(circuit, backend.target)

job = backend.run(fitted.circuit, shots: 1000)
job.result.get_counts.each { |bits, count| puts "#{bits}: #{count}" }
```

In Dart:

```dart,ignore
import 'package:qrace/qrace.dart';

Future<void> main() async {
  final provider = Provider('http://localhost:8012/api/v1', token: 'my-token');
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
