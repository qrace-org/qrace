# Ruby

The gem is in `bindings/ruby`, for Ruby 3.2 or later. It is written by hand over a low layer that qrace-control's generator
makes from the [C ABI](c-abi.md), and does what [the session](session.md) does in Rust.

```ruby
require 'qrace/control'
require 'qrace/tuner'

chip = Qrace::Control::Chip.from_file('chip.toml')
wiring = Qrace::Control::Wiring.from_file('wiring.toml')
Qrace::Control::Twin.start(chip, wiring, cluster: 'cluster0') do |twin|
  Qrace::Tuner::Session.open(
    qubits: ['q06'],
    device_config: Qrace::Tuner::DeviceConfig.from_file('device_config.toml'),
    node_config: Qrace::Tuner::NodeConfig.from_file('node_config.toml'),
    hardware_config: Qrace::Tuner::HardwareConfig.from_file('hardware.json'),
    clusters: { 'cluster0' => twin.cluster_address }
  ) do |session|
    session.tune('rabi_oscillations').each do |run|
      run.fits['q06'].each { |name, fit| puts "#{run.node}: #{name} = #{fit.value}" }
    end
    puts session.device_file # the calibrated gates, for qrace-control
  end
end
```

The files are in `crates/tuner/tests/chips/two_transmons`. The twin is that of qrace-control's gem. With real instruments,
leave it out and give the session the address of each cluster: `{ 'cluster0' => '192.168.0.2' }`.

All names below are in the module `Qrace::Tuner`. What is in `QraceTunerLayer` is not for a program to use, and
may change.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build the gem from a checkout, use a Rust toolchain:

```sh
cd bindings/ruby
gem install --local "$(scripts/build-package.sh)"   # with the library for this system
```

It is built for Linux (x86_64 or arm64) and macOS (arm64).

## Open a session

`Session.open(qubits:, device_config:, hardware_config:, clusters:, ...)` connects to each cluster, by its name in the
hardware configuration. With a block, the connections close at its end; without one, `close` closes them.

`DeviceConfig`, `NodeConfig`, `HardwareConfig`, `SpiConfig`, `Limits` and `DeviceState` each have `from_file(path)`,
read by the end of its name, `from_json(text)`, `to_json` and `to_h`. The hardware configuration also reads YAML, with
`from_yaml(text)`, and the others TOML, with `from_toml(text)`.

The other arguments may each be left out:

| Argument | What it is |
| --- | --- |
| `node_config` | How each node is run, where its defaults do not do. |
| `couplers`, `spi_config`, `spi_port` | The couplers to tune, the DAC that biases each, and the port of the SPI rack: a serial port, or `socket://HOST:PORT`. |
| `start` | The `DeviceState` of an earlier session, to start from. |
| `output` | The folder to write what is measured and found to. |
| `timeout` | How long a cluster may take to answer, and to run a program beyond how long it plays, in seconds: 60 if left out. |
| `depends_on` | The nodes that each node named here runs after, in place of its own. |
| `limits` | [How far the session may go](session.md#limits). |

## Tune

Every call waits until it is done, while other threads run. Threads may share a session: a call waits for that of
another thread, but for `stop`. An interrupt, as Ctrl-C, takes effect once the node that runs is done.

| Ruby | Does |
| --- | --- |
| `tune(target) { \|progress\| ... }` | Runs a node and those it depends on, for each element that is not calibrated for them yet. Gives a `NodeRun` for each that ran, in order. |
| `run_nodes(nodes) { \|progress\| ... }` | Runs nodes in the order given, whatever they depend on. |
| `run_node(node)` | Runs one node, calibrated or not, and gives its `NodeRun`. |
| `stop` | Asks a tune to stop before its next node, and a coupler's node before its next current. Any thread may call it, and the block of `tune`. The tune then raises an `Error` of the kind `:stopped`. |
| `device_state` | Gives what was found so far, to save with `to_json` or start a later session from. `to_calibration_seed` writes it as the seed file that qrace-runner starts from. |
| `device_file` | Gives the calibrated gates as OpenPulse, for a program of qrace-control to include as `device.inc`. |

The block, which may be left out, is told as each node starts and as it ends. Its `Progress` has the `node`, its
`elements` and, once it is `finished?`, its `run`. What the block raises, and a `break`, stops the tune, once the
node that was told of last has run; so does `close`. The block must not wait for a thread that calls the session, as that
thread waits for the tune.

A `NodeRun` has the `node`, its `dataset`, the `fits` of each element it calibrated, and in `failures` an `Error` for
each it did not. A `Fit` is a `value` and its standard `error`, or nil if the fit gives none. A `Dataset` has its `axes`
and `variables` by name. The `values` of a `Variable` are numbers or, for I and Q, each a `Complex`, the last axis varying
fastest; `shape` is the length of each axis.

## Without an instrument

`read_dataset(folder)` reads a dataset that a session with an `output` recorded, and `analyse(node, folder, element)`
finds in it what the node would. This reads one of the repository, run from
`qrace-tuner/crates/tuner/tests/chips/two_transmons`:

```ruby
require 'qrace/tuner'

folder = '../../data/resonator_spectroscopy/20240904-151511-375'
fits = Qrace::Tuner.analyse('resonator_spectroscopy', folder, 'q06')
puts fits['frequency'].value
```

## Errors

What the library refuses, and what fails on an instrument, is an `Error`. Its `message` says why, and its `kind` what
went wrong: `:connection`, `:timeout`, `:protocol`, `:instrument`, `:unsupported`, `:invalid_input`, `:stopped`, `:io`,
`:analysis_failed` or `:internal`. An argument of a wrong type is a `TypeError`, and a value that cannot be used an
`ArgumentError`. A call on a session that is closed is an `IOError`.
