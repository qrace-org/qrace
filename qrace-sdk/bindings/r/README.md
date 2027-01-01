# qrace for R

Quantum circuits on OpenQASM 3: built with Qiskit's names, drawn, simulated and fitted to a device, in R 4.3 or later.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```r
library(qrace)

circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()
print(circuit)
simulate(circuit, shots = 1000)$counts
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64), and on macOS 13 or later on Apple silicon.
[The reference](https://qrace-org.github.io/qrace/latest/sdk/reference/r.html) has the rest.

| Folder | What it is |
| --- | --- |
| `R/`, `man/`, `examples/` | The package, written by hand over the low layer, and its manual |
| `src/` | How the low layer is built and installed |
| `generated/` | The low layer, from qrace-control's wrapper generator. Do not edit it: change the C ABI, or the generator |
| `native/` | The library built for each system, by `scripts/build-library.sh` |

`scripts/build-package.sh` puts these together as R lays out a package. Build and test it here with Rust, R and
a C compiler:

```sh
scripts/test.sh
scripts/test-package.sh
scripts/test-on-twin.sh
```
