# Qblox SPI rack

An SPI rack holds what does not change while a schedule runs, such as the current that biases the
flux of a qubit. qrace-control sets and reads the currents of S4g modules and the voltages of D5a modules,
in the bytes that `spirack` and `qblox-instruments` send.

```rust
use std::time::Duration;

use qrace_control::spirack::{ModuleType, SpiRack};

let mut rack = SpiRack::connect("/dev/ttyACM0", Duration::from_secs(1))?;
rack.add_spi_module(2, ModuleType::S4g)?;       // the module at address 2 is an S4g
rack.add_spi_module(4, ModuleType::D5a)?;

rack.set_current(2, 0, 1.5e-3)?;                // module 2, dac 0, in amperes
rack.set_voltage(4, 15, -0.25)?;                // module 4, dac 15, in volts
println!("{} A", rack.get_current(2, 0)?);
```

Every language has the same calls: see its page, such as [Python](./python.md#set-an-spi-rack), and the
[C ABI](./c-abi.md). `examples/set_spi_rack` in each language sets one DAC and reads it back.

A rack is not part of a schedule or of a hardware configuration: a program sets it before it runs
what it compiled for a cluster. `examples/run_two_qubits` in each language does both: it ramps the
flux bias of each qubit to its current, then runs a program with a `cx` on a cluster.

## Connecting

`SpiRack::connect(port, timeout)` opens the serial port of the rack's controller: `/dev/ttyACM0` or
the like on Linux, `/dev/cu.usbmodem...` on macOS, `COM4` on Windows. It unlocks the controller and
asks for its firmware version, so a port that is not a rack fails here, with `Timeout` if nothing
answers. `timeout` is how long the rack has to answer anything asked of it, and is above 0.

A port that starts with `socket://`, as in `socket://127.0.0.1:5026`, is a TCP socket. It is what
[the emulator](#the-emulator) is on where there is no pseudo-terminal. A real rack is opened by its
serial port: its controller takes each command as one USB packet, which a socket does not keep.

A rack takes one connection at a time. A second `connect` to its port fails with `Connection`, from
this program or another, until the first is closed: two that wrote at once would garble each other's
bytes, and the rack would take what is left as values to set. Another program is refused only if it
asks for the port to itself, as qrace-control does. `spirack` does not ask: do not run it on a rack that
qrace-control has open.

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

> **A rack cannot tell an S4g from a D5a.** Both hold the same DAC chips and answer alike, so a D5a
> added as an S4g is accepted, and `set_current` then sets it to a voltage nobody asked for: the code
> for 25 mA is about 2 V. Check the type and the address against the module itself.
>
> Adding a module fails only if what answers is not what a module of that type could answer. An
> address with nothing at it answers zeros, which read as a DAC at the bottom of `range_max_uni` or
> `range_4V_uni`, so it is accepted too.

A `get_` reads the DAC itself, not what was last set, so it also gives what an earlier program left.

A `set_` reads the DAC back when it has written to it, and fails with `Protocol` if what it reads is
not what it wrote. That is what a set to an address with nothing at it does, unless the value is the
zeros such an address answers.

Module and span names are read in any case: `"s4g"` is `"S4g"`.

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
rack.set_current(2, 0, 10e-3)?;                                      // from 0, returns after 10 s
rack.set_ramp(2, 0, None)?;
```

`rate` is in amperes or volts a second and `max_step` in amperes or volts. The DAC goes from what it
outputs to the new value in equal steps of at most `max_step`, evenly spread over the time the rate
gives: the change divided by the rate. `set_current`, `set_voltage` and `set_dacs_zero` return when
the ramp is done. A set to the step the DAC is on already returns at once.

The rack does nothing else until a ramp is done: any other call on the same rack waits, and
`set_dacs_zero` ramps one DAC after another. `set_ramp` refuses a rate that takes more than a day
to cross the widest span of the module, which is below 1.16 µA/s on an S4g and below 185 µV/s on a
D5a: a slip between amperes and milliamperes fails rather than hangs.

### Stopping a ramp

A ramp is stopped from another thread, through what `get_ramp_control` gives:

```rust
let control = rack.get_ramp_control();    // before the ramp: it holds the rack until it is done
let ramping = thread::spawn(move || {
    let result = rack.set_current(2, 0, 10e-3);
    (rack, result)
});
// ...
if control.is_ramping() {
    control.stop();
}
let (mut rack, result) = ramping.join().unwrap();    // result is Err, of the kind Stopped
let reached = rack.get_current(2, 0)?;
```

- `stop()` stops the ramp that is under way at once, not at its next step. The DAC stays at the
  step it is on, and the call that ramps fails with `Stopped` and a message that says where the DAC
  is. Read it with `get_current` or `get_voltage`, and set it again to go on.
- `set_dacs_zero` is stopped as a whole: the DAC that was ramping stays where it is, and those
  after it are as they were.
- `stop()` with no ramp under way does nothing: a ramp that starts later is not stopped by it.
- `is_ramping()` is true while a set of a DAC that has a ramp, or `set_dacs_zero`, is under way.
- Any other call on the rack waits for a ramp, closing it among them: stop the ramp first to close
  at once.
- In Python, `rack.stop_ramp()` and `rack.is_ramping()` are called from another thread, and
  [Ctrl-C](./python.md#set-an-spi-rack) stops a ramp and raises `KeyboardInterrupt`. So does Ctrl-C in
  [R](./r.md#spi-racks), as an interrupt. In Go, the `context.Context` of the call that ramps stops it, and
  `rack.IsRamping()` is called from another goroutine. In C, `qrace_control_spi_rack_get_ramp_control` gives a handle
  of its own for `qrace_control_ramp_control_stop` and `qrace_control_ramp_control_is_ramping`.

`set_dacs_zero()` sets every DAC of every module that was added to 0, each by its ramp if it has one.
It cannot tell a module that was added at an address with nothing at it: zeros are what such an
address reads back.

## Couplers

A rack that biases the couplers of a chip is described in a file, which [qrace-tuner](../../../../qrace-tuner/docs/src/reference/session.md#the-spi-configuration)
reads too. It names the module and the DAC of each coupler:

```toml
[q06_q07]
spi_module_number = 4
dac_name = "dac1"
ramp_rate = 10e-3       # in amperes a second; 40e-6 if left out
ramp_max_step = 1e-6    # in amperes; 1e-6 if left out
max_current = 2e-3      # in amperes, either way; 3.1e-3 if left out
```

A program then sets each coupler by its name:

```rust
let config = SpiConfig::from_toml(&fs::read_to_string("spi_config.toml")?)?;
rack.add_couplers(&config)?;                     // adds the S4g at address 4, and ramps its dac 1
rack.set_coupler_current("q06_q07", 0.5e-3)?;    // refused beyond 2 mA
println!("{} A", rack.get_coupler_current("q06_q07")?);
```

`add_couplers` changes nothing the rack outputs. It fails with `InvalidInput`, and adds no coupler, if two are on one
DAC, if the module of one was added as a D5a, or if the file has a field that is none of these. `edge_group` is read and
not used.
The other languages take the text of the file instead of an `SpiConfig`.

## Differences from qblox-instruments

- **A ramp blocks.** `qblox-instruments` ramps in a thread and has `is_ramping`; here the call returns
  when the ramp is done. Run it in a thread of your own to do something meanwhile.
- **A ramp can be stopped.** `qblox-instruments` has no way to stop one but to set the DAC again,
  which starts a second ramp beside the first.
- **A set is read back.** The reference writes and does not look. A set here ends with one more read
  of the DAC, so it sends what the reference sends and then what a `get_` sends.
- **A port is taken.** The reference opens the port for anyone to share, and so can still open one
  that qrace-control has.
- **A ramp reaches its value.** The reference's steps start at the present value, so its last step is
  taken one interval late and a ramp of one step never moves.
- **A value outside the span is refused.** The reference sets the end of the span and prints a warning.
- **A span changes with one update.** The reference writes the new span, reads the old one back and
  works out the code from that, so on a real module its output would jump. Here the span and the
  code for it are written and then updated together.
- **A module is not reset when it is added.** As in `qblox-instruments`, whose `reset_currents` and
  `reset_voltages` are off unless asked for; there is no such option here. Use `set_dacs_zero`.
- **Each call reads the DAC.** Nothing is kept between calls but the ramps and the modules' types.

## The emulator

An SPI rack of [the twin](./twin.md) can also run alone, without a cluster or a chip.
`qrace-instruments-emulator spirack`, a command of the twin's crate, is a rack on a pseudo-terminal, which a
program opens as a serial port. Only Unix has pseudo-terminals. With `--tcp-port` the rack is on a local TCP
port, which a program opens as a [socket](#connecting); that is what it is on without the option on Windows.

```sh
cargo run -p qrace-twin --bin qrace-instruments-emulator -- spirack --module 2=s4g --module 4=d5a
# Emulated SPI rack on serial port /dev/ttys004
cargo run -p qrace-twin --bin qrace-instruments-emulator -- spirack --tcp-port 5026
# Emulated SPI rack on socket://127.0.0.1:5026
```

`--tcp-port 0` takes a free port. On a socket too the rack takes one connection at a time: it
closes a second one.

It has the controller, with its lock, thermometer and battery monitor, and the DAC chips of the
modules, which keep a written value in an input register until they are updated, as the LTC2758
does. `spirack` and `qblox-instruments` themselves drive it: `tests/spirack/fixtures/reference.json` in
the `qrace-control` crate is what they sent it, and qrace-control sends the same bytes, but for the read that
ends a set and a chip it does not select twice.

`--module` takes an address from 1 to 15, once each, and `--firmware` the version the controller
answers.

A DAC powers up at 0 A or 0 V, in `range_max_bi` or `range_4V_bi`. An address with no module answers
zeros. In Rust tests, `qrace_twin::emulator::spirack::RackEmulator::start` runs one on a
pseudo-terminal and `TcpRackEmulator::start` one on a socket, and
`qrace_twin::emulator::spirack::Rack` is the same rack without a port, for `SpiRack::from_stream`.

## The protocol

The controller takes one command a write, each a letter and its bytes:

| Command | Does |
| --- | --- |
| `u`, `l` | Unlocks and locks the controller. Locked, it passes nothing on. qrace-control unlocks before every transfer, as `qblox-instruments` does. |
| `v` | Answers the firmware version, as a line of text. |
| `c`, then the chip and the module in one byte, the SPI mode, the clock divider | Chooses the chip that data goes to. Sent when the chip or the speed changes. |
| `w`, then data | Writes the data to the chip. |
| `r`, then data | Writes the data and answers what the chip sent back meanwhile: as many bytes. |

Module 0 is the controller: chip 0 its battery monitor and chip 1 its thermometer. A DAC chip takes
32-bit words: a command and which of its two DACs in the first byte, then a span, or an 18-bit code
left-aligned in three bytes.
