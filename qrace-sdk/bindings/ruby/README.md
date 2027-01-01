# qrace for Ruby

Quantum circuits on OpenQASM 3: built with Qiskit's names, drawn, simulated and fitted to a device, in Ruby 3.2 or
later.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```ruby
require 'qrace'

circuit = Qrace::QuantumCircuit.new(2).h(0).cx(0, 1).measure_all
puts circuit.draw
p Qrace.simulate(circuit, shots: 1000).get_counts
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64), and on macOS (arm64).
[The reference](https://qrace-org.github.io/qrace/latest/sdk/reference/ruby.html) has the rest.

| Folder | What it is |
| --- | --- |
| `lib/`, `examples/` | The gem, written by hand over the low layer |
| `generated/` | The low layer, from qrace-control's wrapper generator. Do not edit it: change the C ABI, or the generator |
| `native/` | The library built for each system, by `scripts/build-library.sh` |

Build and test it here, with Rust, Ruby and minitest:

```sh
scripts/test.sh
scripts/test-package.sh
scripts/test-on-twin.sh
```
