# qrace-tuner for R

Superconducting qubits tuned up through qrace-control, in R 4.3 or later, with no Python: on real instruments, or on the twin
of qrace-control's own package.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```r
library(qrace.tuner)

chip <- qrace.control::read_chip("chip.toml")
wiring <- qrace.control::read_wiring("wiring.toml")
twin <- qrace.control::twin_start(chip, wiring, cluster = "cluster0")

session <- session_open(
  qubits = "q06",
  device_config = read_device_config("device_config.toml"),
  hardware_config = read_hardware_config("hardware.json"),
  clusters = c(cluster0 = twin$cluster_address),
  node_config = read_node_config("node_config.toml")
)
runs <- session_tune(session, "rabi_oscillations")
print(runs$rabi_oscillations$fits$q06$amp180$value)
cat(session_device_file(session))  # the calibrated gates, for qrace-control
close(session)
close(twin)
```

The files are in `crates/tuner/tests/chips/two_transmons` of qrace-tuner. The reference,
`docs/src/reference/r.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `R/`, `man/` | The package, written by hand over the low layer, and its manual |
| `src/` | How the low layer is built and installed |
| `generated/` | The low layer, from qrace-control's wrapper generator. Do not edit it: `CONTRIBUTING.md` says how it is made |
| `native/` | The library built for each system, by `scripts/build-library.sh` |

Build and test it on Linux, with a Rust toolchain, R and a C compiler. The tests build qrace-control's package too, for its
twin:

```sh
scripts/build-package.sh
scripts/test.sh
```
