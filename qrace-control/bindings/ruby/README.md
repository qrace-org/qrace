# qrace-control for Ruby

OpenQASM 3 programs compiled for Qblox clusters and run on them, in Ruby 3.2 or later, with no Python. A digital twin of
the instruments and the chip stands in where there is no hardware.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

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

The files are in qrace-control's `crates/twin/twin/examples/data`. It runs on Linux with glibc 2.34 or later
(x86_64 or arm64) and on macOS (arm64).
[The reference](https://qrace-org.github.io/qrace/latest/control/reference/ruby.html) has the rest.

| Folder | What it is |
| --- | --- |
| `lib/`, `examples/` | The gem, written by hand over the low layers |
| `generated/` | The low layers of the library and of its twin, from the wrapper generator. Do not edit them: change the generator |
| `native/` | The libraries built for each system, by `scripts/build-libraries.sh` |

Build and test it here, with Ruby and minitest, or at the root of the repository in the toolchain image:

```sh
scripts/test.sh
scripts/test-package.sh
```
