# qrace-control for R

OpenQASM 3 programs compiled for Qblox clusters and run on them, in R 4.3 or later, with no Python. A digital twin of
the instruments and the chip stands in where there is no hardware.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```r
library(qrace.control)

device <- read_device_config("device.json")
hardware <- read_hardware_config("hardware.json")
program <- paste(readLines("bell.qasm"), collapse = "\n")
compiled <- compile_program(program, device, hardware, repetitions = 100)

twin <- twin_start(read_chip("chip.toml"), read_wiring("wiring.toml"))
cluster <- cluster_connect(twin$cluster_address)
results <- cluster_run(cluster, compiled$clusters$cluster)
print(results[["c[0]"]]$values)  # a 0 or a 1 for each repetition
close(cluster)
close(twin)
```

The files are in qrace-control's `crates/twin/twin/examples/data`. It runs on Linux with glibc 2.34 or later
(x86_64 or arm64), and on macOS 13 or later on Apple silicon.
[The reference](https://qrace-org.github.io/qrace/latest/control/reference/r.html) has the rest.

| Folder | What it is |
| --- | --- |
| `R/`, `man/` | The package, written by hand over the low layers, and its manual |
| `src/` | How the low layers are built and installed |
| `generated/` | The low layers of the library and of its twin, from the wrapper generator. Do not edit them: change the generator |
| `native/` | The libraries built for each system, by `scripts/build-libraries.sh` |

`scripts/build-package.sh` puts these together as R lays out a package. Build and test it here with R and a C
compiler, or at the root of the repository in the toolchain image:

```sh
scripts/test.sh
scripts/test-package.sh
```
