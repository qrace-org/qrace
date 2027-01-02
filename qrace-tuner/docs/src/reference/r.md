# R

The package is in `bindings/r`, for R 4.3 or later. It is written by hand over a low layer that qrace-control's generator
makes from the [C ABI](c-abi.md), and does what [the session](session.md) does in Rust.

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

The files are in `crates/tuner/tests/chips/two_transmons`. The twin is that of qrace-control's package, called with
`qrace.control::`, as both packages have a `read_device_config`, a `read_hardware_config` and a `to_json`. With real
instruments, leave the twin out and give the session the address of each cluster: `c(cluster0 = "192.168.0.2")`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the package from a checkout, use a Rust toolchain and a C compiler:

```sh
cd bindings/r
scripts/build-package.sh   # an archive in packages/, with the library for this system
```

Then install the archive, which needs the C compiler too:

```sh
R CMD INSTALL packages/qrace.tuner_*.tar.gz
```

It is built for Linux (x86_64 or arm64) and for macOS (Apple silicon). Each function has a page of help, as `?session_open`.

## Open a session

`session_open(qubits, device_config, hardware_config, clusters, ...)` connects to each cluster, by its name in the
hardware configuration. `close(session)` closes the connections.

`read_device_config(file)`, `read_node_config`, `read_hardware_config`, `read_spi_config`, `read_limits` and
`read_device_state` read a file by the end of its name. `parse_device_config(text, format = "json")` and its like read a
text, and `to_json(x)` gives one. The hardware configuration is also read from YAML, and the others from TOML.

The other arguments may each be left out:

| Argument | What it is |
| --- | --- |
| `node_config` | How each node is run, where its defaults do not do. |
| `couplers`, `spi_config`, `spi_port` | The couplers to tune, the DAC that biases each, and the port of the SPI rack: a serial port, or `socket://HOST:PORT`. |
| `start` | The device state of an earlier session, to start from. |
| `output` | The folder to write what is measured and found to. |
| `timeout` | How long a cluster may take to answer, and to run a program beyond how long it plays, in seconds: 60 if left out. |
| `depends_on` | The nodes that each node named here runs after, in place of its own. |
| `limits` | [How far the session may go](session.md#limits). |

## Tune

| R | Does |
| --- | --- |
| `session_tune(session, target, on_progress)` | Runs a node and those it depends on, for each element that is not calibrated for them yet. Gives a list of the runs, in order and by the name of the node. |
| `session_run_nodes(session, nodes, on_progress)` | Runs nodes in the order given, whatever they depend on. |
| `session_run_node(session, node)` | Runs one node, calibrated or not, and gives its run. |
| `session_stop(session)` | Asks a tune to stop before its next node, and a coupler's node before its next current, from `on_progress`. The tune is then an error of the kind `"stopped"`. |
| `session_device_state(session)` | Gives what was found so far, to save with `to_json` or start a later session from. `to_calibration_seed(state)` writes it as the seed file that qrace-runner starts from. |
| `session_device_file(session)` | Gives the calibrated gates as OpenPulse, for a program of qrace-control to include as `device.inc`. |

`on_progress` is a function called as each node starts and as it ends, with a list of the `node`, its `elements` and its
`run`, which is `NULL` as it starts. An error in it stops the tune, once the node that was told of last has run. While a
tune runs, `close` stops it, and another call on the session than that and `session_stop` is refused. R waits while a node
runs, and can be interrupted between two nodes.

A run has the `node`, its `dataset`, the `fits` of each element it calibrated, and in `failures` the error of each it did
not. A fit has its `value` and its standard `error`, or `NULL` if the fit gives none. A dataset has its `axes` and
`variables` by name. The `values` of a variable are complex if they are points of I and Q, and an array with a dimension
for each axis if there are several. Its `attributes`, and those of an axis and of the dataset, are the text of a JSON
object.

## Without an instrument

`read_dataset(folder)` reads a dataset that a session with an `output` recorded, and `analyse(node, folder, element)` finds
in it what the node would. This reads one of the repository, run from
`qrace-tuner/crates/tuner/tests/chips/two_transmons`:

```r
library(qrace.tuner)

folder <- "../../data/resonator_spectroscopy/20240904-151511-375"
fits <- analyse("resonator_spectroscopy", folder, "q06")
print(fits$frequency$value)
```

## Errors

What the library refuses, and what fails on an instrument, is an error of the class `tuner_error`. Its `message` says why,
and its `kind` which it is, as `"connection"`, `"timeout"`, `"invalid_input"` or `"analysis_failed"`. An argument that is
no value of its parameter, a file that is not there and a session that is closed are plain errors of R.
