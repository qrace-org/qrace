# alqontrol for R

Quantum circuits on OpenQASM 3: built with Qiskit's names, drawn, simulated and fitted to a device, in R 4.3 or later.

> Nothing is published yet: build the package here.

```r
library(alqontrol)

circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()
print(circuit)
simulate(circuit, shots = 1000)$counts
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64). The reference, `docs/src/reference/r.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `R/`, `man/`, `examples/` | The package, written by hand over the low layer, and its manual |
| `src/` | How the low layer is built and installed |
| `generated/` | The low layer, from rfqontrol's wrapper generator. Do not edit it: change the C ABI, or the generator |
| `native/` | The library built for each system, by `scripts/build-library.sh` |

`scripts/build-package.sh` puts these together as R lays out a package. Build and test it here on Linux, with Rust, R and
a C compiler:

```sh
scripts/test.sh
scripts/test-package.sh
scripts/test-on-twin.sh
```
