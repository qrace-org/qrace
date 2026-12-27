# R

The package is in `bindings/r`, for R 4.3 or later. It is written by hand over the [generated low
layer](./bindgen.md#r) of the [C ABI](./c-abi.md). It compiles a program, runs it on a cluster and starts a
[twin](./twin.md); what it does not have yet is on the [roadmap](../roadmap.md#wrappers-in-other-languages).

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

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and connect to
the address of the cluster: `cluster_connect("192.168.0.2")`.

## Install

Nothing is published yet. Build the package from a checkout, with a Rust toolchain:

```sh
cd bindings/r
scripts/build-package.sh   # an archive in packages/, with the libraries for this system
```

Then install the archive, which needs a C compiler, as any package of R with C in it does:

```text
install.packages("rfqontrol_2026.12.0.tar.gz", repos = NULL)
```

It runs on Linux with glibc 2.35 or later (x86_64 or arm64). `?compile_program`, `?cluster` and `?twin_start` are its
manual.

## Compile a program

| R | Gives |
| --- | --- |
| `compile_program(program, device, hardware, ...)` | A list: `clusters`, the instructions of each cluster by name, and `generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `read_device_config(file)`, `read_hardware_config(file)` | The [device](./device-configuration.md) and the hardware configuration, read by the end of the file's name: `.json`, `.yaml` or `.yml`. `parse_device_config(text, format)` and `parse_hardware_config(text, format)` take the text, in `"json"` if not told. |
| `to_json(x)` | The text of JSON of a configuration, a chip, a wiring or instructions. `parse_cluster_instructions(json)` reads the last back, as in another process. |

The other arguments of `compile_program` may each be left out:

| Argument | What it is |
| --- | --- |
| `repetitions` | How many times the program is run: once if left out. |
| `inputs` | A list of the value of each [`input`](./openqasm.md#inputs), by name: `TRUE`, `3`, `0.5`, a vector or an array. A duration is in seconds. |
| `includes` | A list of the text of each [file it includes](./openqasm.md#included-files), by name. |
| `time_step` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `max_operations` | The most operations the program may come to, those inside loops counted once. |

`value[0, 1]` of an array in the program is `value[1, 2]` of the one in R, which counts from 1.

```r
library(rfqontrol)

program <- '
  include "stdgates.inc";
  input angle theta;
  qubit q;
  rx(theta) q;
  bit c = measure q;
'
device <- read_device_config("device.json")
hardware <- read_hardware_config("hardware.json")

compiled <- compile_program(program, device, hardware, inputs = list(theta = pi / 2))
print(names(compiled$clusters))
```

## Run it on a cluster

| R | Gives |
| --- | --- |
| `cluster_connect(address, timeout)` | A connection. The timeout is for connecting, and for each answer after it. |
| `cluster_identity(cluster)` | A list of the `manufacturer`, the `model`, and the `serial` and `firmware_version`, `NULL` if the cluster does not say them. |
| `cluster_modules(cluster)` | A data frame of the `slot`, the `model` and `is_rf` of each module. |
| `cluster_prepare(cluster, instructions)`, `cluster_start(cluster, instructions)` | The cluster, invisibly. Sets it up, and starts all its sequencers together. |
| `cluster_wait(cluster, instructions, timeout)` | The cluster, invisibly, once every sequencer has stopped. |
| `cluster_results(cluster, instructions)` | The [results](#results). |
| `cluster_run(cluster, instructions, timeout)` | The results, after the four steps above. The timeout is that of `cluster_wait`. |
| `close(cluster)` | Nothing. Closes the connection, which R does too once nothing holds it any more. |

A timeout is in seconds, and 10 if left out. R waits while a call does, and cannot be interrupted until the call is
done or its timeout is over.

## Results

The results are a list by the label of an acquisition, `c` for a bit and `c[0]` for one of a register. Each is a list
of the `protocol` it was acquired with, the `bin_mode`, the `repetitions` its values hold, their `kind` and the
`values`:

| Kind | Values |
| --- | --- |
| `"thresholded"` | A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `"iq"` | Points of the IQ plane, as complex numbers |
| `"counts"` | Counts of triggers |
| `"distribution"` | A data frame: each `count` of triggers there was, and its `occurrences`, how many repetitions had it |
| `"times"` | Times, in nanoseconds |
| `"time_traces"` | A list of the times of the triggers of each window, in nanoseconds |

A value that nothing was acquired for is `NaN`. See [Results](./qblox-compiler.md#results).

## The twin

| R | Gives |
| --- | --- |
| `read_chip(file)`, `read_wiring(file)` | What the [twin](./twin.md) plays, from a file in TOML too. `parse_chip(text, format)` and `parse_wiring(text, format)` take the text, in `"toml"` if not told. |
| `twin_start(chip, wiring, ...)` | A twin. It may be told the name of the `cluster` in the wiring, the `port`, the `seed` of the noise and `modules`, as `list("8" = "qtm")` by slot. |
| `twin$cluster_address`, `twin$rack_addresses` | Where the cluster listens, and where each SPI rack does, by name. |
| `close(twin)` | Nothing. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, so keep it for as long as a cluster is connected to it.

## Errors

What the library refuses, and what fails on an instrument, is an error of the class `rfqontrol_error`. Its `kind` is
`"connection"`, `"timeout"`, `"protocol"`, `"instrument"`, `"unsupported"`, `"invalid_input"`, `"stopped"` or
`"internal"`. A mistake in a program has the `line` and the `column` it is at, from 1, and for many refusals a
[`detail`](./errors.md), the text of JSON that says what it is about.

```r
library(rfqontrol)

device <- read_device_config("device.json")
hardware <- read_hardware_config("hardware.json")
tryCatch(
  compile_program("qubit q;\nflip q;", device, hardware),
  rfqontrol_error = function(error) {
    cat(error$kind, "at line", error$line, ":", conditionMessage(error), "\n")
  }
)
```

An argument that is no value of its parameter, such as a negative number of repetitions, a file that is not there and
a cluster that is closed are plain errors of R.
