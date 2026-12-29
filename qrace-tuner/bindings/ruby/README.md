# qrace-tuner for Ruby

Superconducting qubits tuned up through qrace-control, in Ruby 3.2 or later, with no Python: on real instruments, or on the
twin of qrace-control's own gem.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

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

The files are in `crates/tuner/tests/chips/two_transmons` of qrace-tuner. The reference,
`docs/src/reference/ruby.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `lib/`, `examples/` | The gem, written by hand over the low layer |
| `generated/` | The low layer, from qrace-control's wrapper generator. Do not edit it: `CONTRIBUTING.md` says how it is made |
| `native/` | The library built for each system, by `scripts/build-library.sh` |

Build and test it with a Rust toolchain, Ruby and minitest. The tests build qrace-control's gem too, for its twin:

```sh
scripts/build-package.sh
scripts/test.sh
```
