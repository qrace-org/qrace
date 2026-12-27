# rfqontrol for R

OpenQASM 3 programs compiled for Qblox clusters and run on them, in R 4.3 or later, with no Python. A twin of a chip
stands in where there is no hardware.

> Nothing is published yet: build the package here.

```r
library(rfqontrol)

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

The files are in `crates/twin/twin/examples/data` of rfqontrol's repository. It runs on Linux with glibc 2.35 or later
(x86_64 or arm64). The reference, `docs/src/reference/r.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `R/`, `man/` | The package, written by hand over the low layers, and its manual |
| `src/` | How the low layers are built and installed |
| `generated/` | The low layers of the library and of its twin, from the wrapper generator. Do not edit them: change the generator |
| `native/` | The libraries built for each system, by `scripts/build-libraries.sh` |

`scripts/build-package.sh` puts these together as R lays out a package. Build and test it here on Linux, with R and a C
compiler, or at the root of the repository in the toolchain image:

```sh
scripts/test.sh
scripts/test-package.sh
```
