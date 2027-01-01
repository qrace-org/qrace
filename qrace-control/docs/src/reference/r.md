# R

The package is in `bindings/r`, for R 4.3 or later. It is written by hand over the [generated low
layer](./bindgen.md#r) of the [C ABI](./c-abi.md). It compiles programs and schedules, runs them on a cluster, sets SPI
racks and starts a [twin](./twin.md).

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

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and connect to
the address of the cluster: `cluster_connect("192.168.0.2")`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the package from a checkout, use a Rust toolchain:

```sh
cd bindings/r
scripts/build-package.sh   # an archive in packages/, with the libraries for this system
```

Then install the archive, which needs a C compiler, as any package of R with C in it does:

```text
install.packages("qrace.control_<version>.tar.gz", repos = NULL)
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64), and on macOS 13 or later on Apple silicon.
`?compile_program`, `?cluster`, `?schedules`, `?operations`, `?sequencers`, `?spi_racks`, `?outputs`, `?twin_start` and
`?twin_values` are its manual.

## Compile a program

| R | Gives |
| --- | --- |
| `compile_program(program, device, hardware, ...)` | A list: `clusters`, the instructions of each cluster by name, and `generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `convert_to_schedule(program, repetitions, ..., device)` | The schedule of gates a program is. The `device` is for a `durationof` or a `stretch` of gates; the other arguments are those of `compile_program`. |
| `schedule_with_repetitions(schedule, repetitions)` | A copy of a schedule that is run `repetitions` times. |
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
| `loop_strategy` | `"unrolled"` writes every `for` out, pass after pass; left out, one the instrument can loop over is a loop. |

`value[0, 1]` of an array in the program is `value[1, 2]` of the one in R, which counts from 1.

```r
library(qrace.control)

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

## Outputs

| R | Gives |
| --- | --- |
| `compute_outputs(program, results, repetitions, ...)` | A list by name of each [`output`](./openqasm.md#outputs) of the program: its `kind`, `width`, `shape` and `values`, shot after shot. `inputs`, `includes`, `time_step`, `loop_strategy` and `device` are those it was compiled with. |
| `join_bits(results, register)` | The number that the bits of a register make, for each shot. |
| `acquisition_result(protocol, bin_mode, repetitions, kind, values)` | A result, as for a test of your own code. |

## Schedules

A schedule is built from [operations](./schedule.md), which have the names and units of qblox-scheduler:
`operation_x(qubit)`, `operation_square_pulse(amplitude, duration, port, clock)`, `operation_loop(body, repetitions)`
and so on.

| R | Gives |
| --- | --- |
| `schedule_builder(name, repetitions, clocks, duration)` | A builder. |
| `schedule_add(builder, operation, ...)` | The builder, invisibly. An operation may be given a `label` and be placed with `rel_time`, `ref_op`, `ref_pt`, `ref_pt_new` and `timing_constraint()`s; a schedule is done as one operation. |
| `schedule_build(builder)` | The schedule. |
| `read_schedule(file)`, `read_timed_schedule(file)` | A schedule from a file. `parse_schedule(text, format)` and `parse_timed_schedule(text, format)` take the text. |
| `compile_to_device(schedule, device)` | The timed schedule of a schedule of gates. |
| `compile_timed_schedule(schedule, hardware)` | The `clusters` and `generic` settings, as of `compile_program`. |
| `inspect_program(program, includes)` | The text of JSON of [what a program declares](./python.md#run-a-program), without converting it. |

```r
library(qrace.control)

builder <- schedule_builder("flip", repetitions = 100)
schedule_add(builder, operation_reset("q0"))
schedule_add(builder, operation_x("q0"))
schedule_add(builder, operation_measure("q0"))

timed <- compile_to_device(schedule_build(builder), read_device_config("device.json"))
compiled <- compile_timed_schedule(timed, read_hardware_config("hardware.json"))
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

A timeout is in seconds, and 10 if left out. R waits while a call does. Ctrl+C
[stops the run](./qblox-compiler.md#stopping-a-run) that `cluster_wait`, `cluster_run` or `cluster_wait_for_sequencer` waits
for; any other call is done first.

## Sequencers

Each sequencer may be [run on its own](./qblox-cluster.md) with Q1ASM that was written by hand. Slots and
sequencers are numbers, a timeout is in seconds, and a setting is named by a string, as `"dac_offset"`.

| R | Gives |
| --- | --- |
| `q1_sequence(program, waveforms, weights, acquisitions)` | A sequence, with lists by name of `waveform(data, index)` and `acquisition_spec(num_bins, index)`. |
| `read_sequence(file)`, `parse_sequence(text)` | A sequence read from one of `qblox-instruments`' sequence files. |
| `cluster_upload_sequence(cluster, slot, sequencer, sequence)`, `cluster_arm_sequencer`, `cluster_start_sequencer`, `cluster_stop_sequencer` | The cluster, invisibly. `cluster_start_all_sequencers`, `cluster_stop_all_sequencers` and `cluster_arm(cluster, instructions)` do as named. |
| `cluster_sequencer_status(cluster, slot, sequencer)`, `cluster_wait_for_sequencer(..., timeout)` | A list of the `status`, `state`, `exit_code`, flags and `log`. |
| `cluster_acquisitions(cluster, slot, sequencer)` | A list by name of the `index`, `scope` and `bins` of each. `cluster_delete_acquisition_data` and `cluster_store_scope_acquisition` change what is kept. |
| `cluster_sequencer_config`, `cluster_scope_config`, `cluster_io_channel_config` | The text of JSON of the configuration. |
| `cluster_update_sequencer_config`, `cluster_update_scope_config`, `cluster_update_io_channel_config` | Change parts of it, from a list by JSON pointer, as `list("/seq_proc/sync_en" = TRUE)`. |
| `cluster_channel_map`, `cluster_set_channel_map`, and the two of `acquisition_channel_map` | The outputs or inputs of `path0` and `path1`. |
| `cluster_module_parameter`, `cluster_set_module_parameter`, `cluster_set_reference_source`, `cluster_io_channel_scope_data`, `cluster_check_error_queue` | As named. |

## SPI racks

The [S4g and D5a modules](./spi-rack.md) of a rack are set over its serial port. DACs count from 0.

| R | Gives |
| --- | --- |
| `spi_rack_connect(port, timeout)`, `close(rack)` | A connection, and its end. |
| `spi_rack_add_module(rack, address, "s4g")`, `spi_rack_modules(rack)` | Takes a module into use, and lists them. |
| `spi_rack_set_current`, `spi_rack_current`, `spi_rack_set_voltage`, `spi_rack_voltage` | Amperes of an S4g, volts of a D5a. |
| `spi_rack_add_couplers(rack, spi_config)`, `spi_rack_set_coupler_current`, `spi_rack_coupler_current` | The current of a [coupler](./spi-rack.md#couplers) by its name. |
| `spi_rack_set_span`, `spi_rack_span`, `spi_rack_stepsize` | The range of a DAC, as `"range_max_bi"`. |
| `spi_rack_set_ramp(rack, module, dac, rate, max_step)`, `spi_rack_ramp`, `spi_rack_clear_ramp` | How fast a DAC goes to a value. |
| `spi_rack_set_dacs_zero`, `spi_rack_firmware_version`, `spi_rack_temperature`, `spi_rack_battery_voltages` | As named. |

R waits while a ramp goes. Ctrl+C [stops it](./spi-rack.md#stopping-a-ramp), and the DAC stays at the step it is on.

```r
library(qrace.control)

twin <- twin_start(read_chip("chip.toml"), read_wiring("wiring.toml"))
rack <- spi_rack_connect(twin$rack_addresses[["spi"]])
spi_rack_add_module(rack, 4, "s4g")
spi_rack_set_ramp(rack, 4, 1, rate = 10e-3, max_step = 0.1e-3)
spi_rack_set_current(rack, 4, 1, 1e-3)
print(spi_rack_current(rack, 4, 1))
close(rack)
close(twin)
```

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
| `chip(transmons, resonators, ...)`, `wiring(drives, feedlines, ...)` | The same, [made of values](./twin.md): `transmon()`, `resonator()`, `coupler()`, `connector()`, `feedline()`, `flux_line()`, `bias_line()` and `crosstalk()`. |
| `twin_start(chip, wiring, ...)` | A twin. It may be told the name of the `cluster` in the wiring, the `port`, the `seed` of the noise, `modules`, as `list("8" = "qtm")` by slot, the `idn` and `other_clusters`, from `other_cluster(port, modules)` by name. |
| `twin$cluster_address`, `twin$rack_addresses`, `twin$other_cluster_addresses` | Where the cluster listens, and where each SPI rack and further cluster does, by name. |
| `close(twin)` | Nothing. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, so keep it for as long as a cluster is connected to it.

## Errors

What the library refuses, and what fails on an instrument, is an error of the class `control_error`. Its `kind` is
`"connection"`, `"timeout"`, `"protocol"`, `"instrument"`, `"unsupported"`, `"invalid_input"`, `"stopped"` or
`"internal"`. A mistake in a program has the `line` and the `column` it is at, from 1, and for many refusals a
[`detail`](./errors.md), the text of JSON that says what it is about.

```r
library(qrace.control)

device <- read_device_config("device.json")
hardware <- read_hardware_config("hardware.json")
tryCatch(
  compile_program("qubit q;\nflip q;", device, hardware),
  control_error = function(error) {
    cat(error$kind, "at line", error$line, ":", conditionMessage(error), "\n")
  }
)
```

An argument that is no value of its parameter, such as a negative number of repetitions, a file that is not there and
a cluster that is closed are plain errors of R.
