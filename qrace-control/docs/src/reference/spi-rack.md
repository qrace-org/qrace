# Qblox SPI rack

An SPI rack holds what does not change while a schedule runs, such as the current that biases the
flux of a qubit. rfqontrol sets and reads the currents of S4g modules and the voltages of D5a modules,
in the bytes that `spirack` and `qblox-instruments` send.

```rust
use std::time::Duration;

use rfqontrol::spirack::{ModuleType, Ramp, Span, SpiRack};

let mut rack = SpiRack::connect("/dev/ttyACM0", Duration::from_secs(1))?;
rack.add_spi_module(2, ModuleType::S4g)?;       // the module at address 2 is an S4g
rack.add_spi_module(4, ModuleType::D5a)?;

rack.set_current(2, 0, 1.5e-3)?;                // module 2, dac 0, in amperes
rack.set_voltage(4, 15, -0.25)?;                // module 4, dac 15, in volts
println!("{} A", rack.get_current(2, 0)?);
```

The same calls are in [Python](./python.md#set-an-spi-rack), [Go](./go.md#set-an-spi-rack) and the
[C ABI](./c-abi.md). `examples/set_spi_rack` in each language sets one DAC and reads it back.

A rack is not part of a schedule or of a hardware configuration: a program sets it before it runs
what it compiled for a cluster.

## Connecting

`SpiRack::connect(port, timeout)` opens the serial port of the rack's controller: `/dev/ttyACM0` or
the like on Linux, `/dev/cu.usbmodem...` on macOS, `COM4` on Windows. It unlocks the controller and
asks for its firmware version, so a port that is not a rack fails here, with `Timeout` if nothing
answers. `timeout` is how long the rack has to answer anything asked of it.

Closing the connection changes nothing the rack outputs.

| Call | Gives |
| --- | --- |
| `get_firmware_version()` | What the controller says its firmware is. |
| `get_temperature()` | The temperature of the controller, in degrees Celsius. |
| `get_battery_voltages()` | The positive and the negative battery voltage, in volts. |

## Modules

A rack cannot tell what modules it holds, so a program says: `add_spi_module(address, module_type)`.
The address, 1 to 15, is set by switches on the module. Adding a module reads its DACs and changes
nothing they output.

| Module | DACs | Outputs |
| --- | --- | --- |
| `S4g` | 0 to 3 | A current, with `set_current` and `get_current`, in amperes. |
| `D5a` | 0 to 15 | A voltage, with `set_voltage` and `get_voltage`, in volts. |

> Adding a module fails only if what answers is not what a module of that type could answer, and
> an address with nothing at it may answer what a module does: zeros read as a DAC at the bottom of
> `range_max_uni` or `range_4V_uni`. Check the address against the switches.

A `get_` reads the DAC itself, not what was last set, so it also gives what an earlier program left.

## Spans

A DAC has 18 bits, spread over its span. A narrower span has finer steps.

| Span | Module | Range | Step |
| --- | --- | --- | --- |
| `range_max_uni` | S4g | 0 to 50 mA | 0.19 µA |
| `range_max_bi` | S4g | -50 to 50 mA | 0.38 µA |
| `range_min_bi` | S4g | -25 to 25 mA | 0.19 µA |
| `range_4V_uni` | D5a | 0 to 4 V | 15 µV |
| `range_4V_bi` | D5a | -4 to 4 V | 31 µV |
| `range_8V_uni` | D5a | 0 to 8 V | 31 µV |
| `range_8V_bi` | D5a | -8 to 8 V | 61 µV |
| `range_2V_bi` | D5a | -2 to 2 V | 15 µV |

`get_span` reads the span of a DAC and `get_stepsize` its step. `set_span` changes the span and keeps
what the DAC outputs: the span and the value change at the same moment, and the value moves by at
most half a step of the new span. It fails if the new span does not hold the value.

A value that is set becomes a step of the span: a current the nearest step towards the bottom of
the span, a voltage the nearest step, as in `spirack`. So `get_current` after `set_current(1.5e-3)`
gives 1.4999 mA. The top of a span is its last step, one below: 50 mA in `range_max_bi` is set as
49.9996 mA.

A value outside the span is refused, and nothing is written.

## Ramps

A DAC goes to a new value at once unless it has a ramp:

```rust
rack.set_ramp(2, 0, Some(Ramp { rate: 1e-3, max_step: 0.5e-3 }))?;  // 1 mA/s, in steps of 0.5 mA
rack.set_current(2, 0, 10e-3)?;                                      // returns after 10 s
rack.set_ramp(2, 0, None)?;
```

`rate` is in amperes or volts a second and `max_step` in amperes or volts. The DAC goes from what it
outputs to the new value in equal steps of at most `max_step`, evenly spread over the time the rate
gives. `set_current`, `set_voltage` and `set_dacs_zero` return when the ramp is done.

`set_dacs_zero()` sets every DAC of every module that was added to 0, each by its ramp if it has one.

## Differences from qblox-instruments

- **A ramp blocks.** `qblox-instruments` ramps in a thread and has `is_ramping`; here the call returns
  when the ramp is done. Run it in a thread of your own to do something meanwhile.
- **A ramp reaches its value.** The reference's steps start at the present value, so its last step is
  taken one interval late and a ramp of one step never moves.
- **A value outside the span is refused.** The reference sets the end of the span and prints a warning.
- **A span changes with one update.** The reference writes the new span, reads the old one back and
  works out the code from that, so on a real module its output would jump. Here the span and the
  code for it are written and then updated together.
- **A module is not reset when it is added.** As in `qblox-instruments`, whose `reset_currents` and
  `reset_voltages` are off unless asked for; there is no such option here. Use `set_dacs_zero`.
- **Each call reads the DAC.** Nothing is kept between calls but the ramps and the modules' types.

These are checked against an emulated rack only. Running on a real rack is
[prototype 9](../ROADMAP.md).

## The emulator

`rfqontrol-emulator spirack` is a rack on a pseudo-terminal, which a program opens as a serial port.
It needs Unix.

```sh
cargo run -p rfqontrol-emulator -- spirack --module 2=s4g --module 4=d5a
# Emulated SPI rack on serial port /dev/ttys004
```

It has the controller, with its lock, thermometer and battery monitor, and the DAC chips of the
modules, which keep a written value in an input register until they are updated, as the LTC2758
does. `spirack` and `qblox-instruments` themselves drive it: `tests/fixtures/reference.json` in
`rfqontrol-spirack` is what they sent it, and rfqontrol sends the same bytes.

A DAC powers up at 0 A or 0 V, in `range_max_bi` or `range_4V_bi`. An address with no module answers
zeros. In Rust tests, `rfqontrol_emulator::spirack::RackEmulator::start` runs one, and
`rfqontrol_emulator::spirack::Rack` is the same rack without a port, for `SpiRack::from_stream`.

## The protocol

The controller takes one command a write, each a letter and its bytes:

| Command | Does |
| --- | --- |
| `u`, `l` | Unlocks and locks the controller. Locked, it passes nothing on. rfqontrol unlocks before every transfer, as `qblox-instruments` does. |
| `v` | Answers the firmware version, as a line of text. |
| `c`, then the chip and the module in one byte, the SPI mode, the clock divider | Chooses the chip that data goes to. Sent when the chip or the speed changes. |
| `w`, then data | Writes the data to the chip. |
| `r`, then data | Writes the data and answers what the chip sent back meanwhile: as many bytes. |

Module 0 is the controller: chip 0 its battery monitor and chip 1 its thermometer. A DAC chip takes
32-bit words: a command and which of its two DACs in the first byte, then a span, or an 18-bit code
left-aligned in three bytes.
