# Ruby

The gem is in `bindings/ruby`, for Ruby 3.2 or later. It is written by hand over the [generated low
layer](./bindgen.md#ruby) of the [C ABI](./c-abi.md). It compiles programs and schedules,
runs them on a cluster, sets an SPI rack and starts a [twin](./twin.md). The examples are in `bindings/ruby/examples`.

```ruby
require 'qrace/control'

device = Qrace::Control::DeviceConfig.from_file('device.json')
hardware = Qrace::Control::HardwareConfig.from_file('hardware.json')
compiled = Qrace::Control.compile(File.read('bell.qasm'), device: device, hardware: hardware, repetitions: 100)

chip = Qrace::Control::Chip.from_file('chip.toml')
wiring = Qrace::Control::Wiring.from_file('wiring.toml')
Qrace::Control::Twin.start(chip, wiring) do |twin|
  Qrace::Control::Cluster.connect(twin.cluster_address) do |cluster|
    results = cluster.run(compiled.clusters['cluster'])
    p results['c[0]'].values.bits # a 0 or a 1 for each repetition
  end
end
```

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and connect to
the address of the cluster: `Qrace::Control::Cluster.connect('192.168.0.2')`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the gem from a checkout, use a Rust toolchain:

```sh
cd bindings/ruby
gem install --local "$(scripts/build-package.sh)"   # with the libraries for this system
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64) and on macOS (arm64).

## Compile a program

All of these are in the module `Qrace::Control`.

| Ruby | Gives |
| --- | --- |
| `compile(program, device:, hardware:, ...)` | A `CompiledInstructions`: `clusters`, the `ClusterInstructions` of each cluster by name, and `generic`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `convert_to_schedule(program, repetitions:, device:, ...)` | The `Schedule` of gates a program is. The `device` is for a `durationof` or a `stretch` of gates; the other arguments are those of `compile`. |
| `inspect_program(program, includes:)` | A `ProgramSummary` of what a program declares, without converting it. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each is made with `from_file(path)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `from_json(text)`; or `from_yaml(text)`; and has `to_json`. |
| `ClusterInstructions` | What one cluster does. `to_json` and `from_json(text)` take it to another process. |

The other arguments of `compile` may each be left out:

| Argument | What it is |
| --- | --- |
| `repetitions` | How many times the program is run: once if left out. |
| `inputs` | The value of each [`input`](./openqasm.md#inputs), by name: `true`, `3`, `0.5`, or an array, with an array for each row if it has several dimensions. A duration is in seconds. |
| `includes` | The text of each [file it includes](./openqasm.md#included-files), by name. |
| `time_step` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `max_operations` | The most operations the program may come to, those inside loops counted once. |
| `loop_strategy` | `:unrolled` writes every `for` out, pass after pass; left out, one the instrument can loop over is a loop. |

```ruby
require 'qrace/control'

PROGRAM = <<~QASM
  include "stdgates.inc";
  input angle theta;
  qubit q;
  rx(theta) q;
  bit c = measure q;
QASM

device = Qrace::Control::DeviceConfig.from_file('device.json')
hardware = Qrace::Control::HardwareConfig.from_file('hardware.json')

compiled = Qrace::Control.compile(PROGRAM, device: device, hardware: hardware, inputs: { theta: Math::PI / 2 })
p compiled.clusters.keys
```

## Run it on a cluster

A timeout is in seconds, and 10 if left out.

| Ruby | Gives |
| --- | --- |
| `Cluster.connect(address, timeout:)` | A `Cluster`. The timeout is for the connection, and for each answer after it. With a block, gives it the cluster, and closes that at the end. |
| `identity` | An `Identity`: `manufacturer`, `model`, and `serial` and `firmware_version`, nil if the cluster does not say them. |
| `modules` | Each `ClusterModule` by its slot: its `model`, and `rf?`. |
| `prepare(instructions)`, `start(instructions)` | nil. Sets the cluster up, and starts all its sequencers together. |
| `wait_until_done(instructions, timeout:)` | nil, once every sequencer has stopped. |
| `stop_run` | nil. Stops the run from another thread: see [Stopping a run](./qblox-compiler.md#stopping-a-run). |
| `get_results(instructions)` | The [results](#results). |
| `run(instructions, timeout:)` | The results, after the four steps above with no call of another thread between them. The timeout is that of `wait_until_done`. |
| `close` | nil. Closes the connection, once the calls of other threads are done. It is closed too when nothing holds the cluster any more. |

Other threads run while one compiles a program or waits for a cluster, and several may use one cluster. What interrupts
a thread, such as Ctrl-C, `Timeout.timeout` or `Thread#kill`, stops a run that it waits for. Any other call is done first,
so give that a timeout of its own. A block of `trap` can make no call: Ruby lets it wait for nothing. Have it tell a thread to.

## Results

The results are by the label of an acquisition, `c` for a bit and `c[0]` for one of a register. Each is an
`AcquisitionResult`, with the `protocol` it was acquired with, the `bin_mode`, the `repetitions` its values hold and the
`values`, of one of these classes:

| Class | Has |
| --- | --- |
| `Thresholded` | `bits`: a 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `IqPoints` | `points` of the IQ plane, each a `Complex` |
| `TriggerCounts` | `counts` of triggers |
| `TriggerDistribution` | `occurrences`: how many repetitions had each count of triggers there was, by the count |
| `TriggerTimes` | `times`, in nanoseconds |
| `TimeTraces` | `windows`: for each, the times of its triggers, in nanoseconds |

A value that nothing was acquired for is NaN. See [Results](./qblox-compiler.md#results).

## Outputs

| Ruby | Gives |
| --- | --- |
| `Qrace::Control.compute_outputs(program, results, repetitions, ...)` | The `output` variables of a program from the results of a run of it, each an `OutputResult` by its name: `kind`, `width`, `shape` and `values`. It takes `inputs:`, `includes:`, `time_step:`, `loop_strategy:` and `device:`, as the program was compiled with. |
| `Qrace::Control.join_bits(results, register)` | One number for each repetition, whose bit `k` is what `register[k]` was measured as. |

## Schedules

A schedule is built of the operations of [`Operations`](./schedule.md), or read from a file, placed in time with the
device configuration and compiled for the clusters:

```ruby
require 'qrace/control'

include Qrace::Control

builder = ScheduleBuilder.new(name: 'excite', repetitions: 100)
builder.add(Operations.reset(qubits: ['q0']))
builder.add(Operations.x(qubit: 'q0'))
builder.add(Operations.measure(qubits: ['q0']))

timed = Qrace::Control.compile_to_device(builder.build, DeviceConfig.from_file('device.json'))
compiled = Qrace::Control.compile_timed_schedule(timed, hardware: HardwareConfig.from_file('hardware.json'))
puts compiled.clusters.keys
```

| Ruby | Gives |
| --- | --- |
| `Operations` | A method for each operation, with Python's name in snake case and its fields as keywords. `LoopOperation` is `loop_operation`, and so on. A `Schedule` is an operation too. |
| `ScheduleBuilder.new(name:, repetitions:, clocks:, duration:)` | `add(operation, label:, rel_time:, ref_op:, ref_pt:, ref_pt_new:, timing_constraints:)` places one, and gives the builder back; `build` gives the `Schedule`. |
| `TimingConstraint.new(...)` | When an operation starts relative to another; `ref_pt` and `ref_pt_new` are `:start`, `:center` or `:end`. |
| `Schedule`, `TimedSchedule` | Read with `from_file(path)` or `from_json(text)`, and written with `to_json`. `schedule.with_repetitions(n)` is a copy run `n` times. |
| `Qrace::Control.compile_to_device(schedule, device)` | The `TimedSchedule` of a schedule. |
| `Qrace::Control.compile_timed_schedule(timed, hardware:)` | `CompiledInstructions`, as `compile` gives them. |

## Sequencers

A `Cluster` also runs its sequencers one by one, under Python's names: `upload_sequence(slot, sequencer, sequence)`,
`arm_sequencer`, `start_sequencer`, `stop_sequencer`, `start_all_sequencers`, `stop_all_sequencers`, `arm`,
`get_sequencer_status`, `wait_for_sequencer(slot, sequencer, timeout:)`, `get_acquisitions`,
`delete_acquisition_data`, `store_scope_acquisition` and `check_error_queue`. A `Sequence` has a `program` in Q1ASM and,
by name, its `waveforms`, `weights` and `acquisitions`; `Sequence.from_file(path)` reads one of
[qblox-instruments' sequence files](./qblox-cluster.md).

The settings are read and set with `set_reference_source`, `set_module_parameter` and `get_module_parameter`,
`get_sequencer_config` and `update_sequencer_config(slot, sequencer, { path => value })`, `get_scope_config` and
`update_scope_config`, `get_io_channel_config`, `update_io_channel_config` and `get_io_channel_scope_data`, and
`get_channel_map`, `set_channel_map`, `get_acquisition_channel_map` and `set_acquisition_channel_map`.

## SPI racks

```ruby
require 'qrace/control'

chip = Qrace::Control::Chip.from_file('chip.toml')
wiring = Qrace::Control::Wiring.from_file('wiring.toml')
Qrace::Control::Twin.start(chip, wiring) do |twin|
  # In the laboratory this is a serial port, such as `/dev/ttyACM0`.
  Qrace::Control::SpiRack.connect(twin.rack_addresses['spi']) do |rack|
    rack.add_spi_module(4, :s4g)
    rack.set_ramp(4, 1, Qrace::Control::Ramp.new(rate: 10e-3, max_step: 0.1e-3))
    rack.set_current(4, 1, 1.5e-3)
    puts rack.get_current(4, 1)
  end
end
```

| Ruby | Gives |
| --- | --- |
| `SpiRack.connect(port, timeout:)` | A rack, closed at the end of a block given to it. |
| `get_firmware_version`, `get_temperature`, `get_battery_voltages` | What the controller reports. |
| `add_spi_module(address, type)`, `get_modules` | The modules of the rack, `:s4g` or `:d5a`, by address. |
| `set_current`, `get_current`, `set_voltage`, `get_voltage`, `set_dacs_zero` | The outputs, in amperes and volts. |
| `add_couplers(spi_config)`, `set_coupler_current`, `get_coupler_current` | The current of a [coupler](./spi-rack.md#couplers) by its name. |
| `set_span`, `get_span`, `get_stepsize` | The span of a DAC, such as `:range_max_bi`. |
| `set_ramp`, `get_ramp`, `clear_ramp`, `ramping?`, `stop_ramp` | The `Ramp` of a DAC. `stop_ramp` from another thread, and an interrupt, stop a ramp on its way. |

The calls of a [rack](./spi-rack.md) take turns, and the other threads of Ruby run while one ramps.

## The twin

| Ruby | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each is made with `from_file(path)`, for `.toml` too, `from_toml(text)` or `from_json(text)`, and has `to_json`. |
| `Chip.new(transmons:, resonators:, ...)`, `Wiring.new(drives:, feedlines:, ...)` | The same made of values: `Transmon`, `Resonator` and `Coupler`, and `Connector`, `Feedline`, `FluxLine`, `BiasLine` and `Crosstalk`. |
| `Twin.start(chip, wiring, ...)` | A `Twin`. It may be told the name of the `cluster` in the wiring, the `port`, the `seed` of the noise, `idn`, `modules`, by slot: `:qcm`, `:qcm_rf`, `:qrm`, `:qrm_rf` or `:qtm`, and the `other_clusters` of the wiring, each an `OtherCluster` by name. With a block, gives it the twin, and stops that at the end. |
| `cluster_address`, `rack_addresses`, `other_cluster_addresses` | Where the cluster listens, and where each SPI rack and further cluster does, by name. |
| `stop` | nil. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, so keep it for as long as a cluster is connected to it, as in a
block.

## Errors

What the library refuses, and what fails on an instrument, is a `Qrace::Control::Error`. Its `kind` is `:connection`,
`:timeout`, `:protocol`, `:instrument`, `:unsupported`, `:invalid_input`, `:stopped` or `:internal`. A mistake in a
program has the `line` and the `column` it is at, from 1, and for many refusals a [`detail`](./errors.md), the text of
JSON that says what it is about.

```ruby
require 'qrace/control'

device = Qrace::Control::DeviceConfig.from_file('device.json')
hardware = Qrace::Control::HardwareConfig.from_file('hardware.json')
begin
  Qrace::Control.compile("qubit q;\nflip q;", device: device, hardware: hardware)
rescue Qrace::Control::Error => e
  puts "#{e.kind} at line #{e.line}: #{e.message}"
end
```

An argument that is no value of its parameter is an `ArgumentError`, a `RangeError` or a `TypeError`, and a call on a
cluster that is closed is an `IOError`. The text of a program is UTF-8, or of an encoding that Ruby turns into it. A
file that cannot be read is a `SystemCallError`, such as `Errno::ENOENT`.
