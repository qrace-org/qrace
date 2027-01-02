# Session

A `Session` runs nodes through qrace-control and keeps what they find.

The examples name the crates `qrace_tuner` and `qrace_control`. With the crate `qrace` and its feature `tuner`, as
[Installing](../../../../docs/src/installing.md) adds it, these are `qrace::tuner` and `qrace::control`.

```rust
use std::collections::BTreeMap;
use std::path::Path;

use qrace_control::qblox::HardwareConfig;
use qrace_tuner::{DeviceConfig, NodeConfig, Session, SessionConfig};

let config = SessionConfig {
    qubits: vec!["q06".into(), "q07".into()],
    couplers: Vec::new(),
    spi: None,
    spi_port: None,
    device: DeviceConfig::read(Path::new("device_config.toml"))?,
    nodes: NodeConfig::read(Path::new("node_config.toml"))?,
    hardware: HardwareConfig::from_json(&std::fs::read_to_string("hardware.json")?)?,
    clusters: BTreeMap::from([("cluster0".into(), "192.168.0.2".into())]),
    start: None,
    depends_on: BTreeMap::new(),
    limits: None,
    output: Some("runs/today".into()),
    timeout: SessionConfig::DEFAULT_TIMEOUT,
};
let mut session = Session::open(config)?;
let run = session.run_node("resonator_spectroscopy")?;
for (qubit, fits) in &run.fits {
    match fits {
        Ok(fits) => println!("{qubit}: {} Hz", fits["frequency"].value),
        Err(error) => println!("{qubit}: not calibrated, {error}"),
    }
}
```

`tune` runs a node and the nodes it depends on, in order, for each qubit that is not calibrated for them:

```rust
for (node, run) in session.tune("ramsey_correction")? {
    println!("{node}: {:?}", run.fits.keys());
}
```

| Node | Runs after |
| --- | --- |
| `resonator_spectroscopy` | |
| `qubit_01_spectroscopy` | `resonator_spectroscopy` |
| `rabi_oscillations` | `qubit_01_spectroscopy` |
| `ramsey_correction` | `rabi_oscillations` |
| `t1` | `ramsey_correction` |
| `t2` | `t1` |
| `t2_echo` | `t2` |
| `motzoi_parameter` | `ramsey_correction` |
| `n_rabi_oscillations` | `motzoi_parameter` |
| `all_xy` | `n_rabi_oscillations` |
| `resonator_spectroscopy_1` | `n_rabi_oscillations` |
| `qubit_bring_up_spectroscopy` | `resonator_spectroscopy` |
| `punchout` | |
| `ro_frequency_two_state_optimization` | `resonator_spectroscopy_1` |
| `ro_amplitude_two_state_optimization` | `ro_frequency_two_state_optimization` |
| `qubit_12_spectroscopy` | `resonator_spectroscopy_1` |
| `rabi_oscillations_12` | `qubit_12_spectroscopy` |
| `ramsey_correction_12` | `rabi_oscillations_12` |
| `motzoi_12_parameter` | `ramsey_correction_12` |
| `n_rabi_12_oscillations` | `motzoi_12_parameter` |
| `resonator_spectroscopy_2` | `motzoi_12_parameter` |
| `ro_frequency_three_state_optimization` | `resonator_spectroscopy_2` |
| `ro_amplitude_three_state_optimization` | `ro_frequency_three_state_optimization` |
| `three_state_discrimination` | `ro_amplitude_three_state_optimization` |
| `randomized_benchmarking` | `ro_amplitude_three_state_optimization` |
| `purity_benchmarking` | `t2_echo` |
| `resonator_spectroscopy_vs_current` | `resonator_spectroscopy` |
| `coupler_anticrossing` | `qubit_01_spectroscopy` |
| `qubit_spectroscopy_vs_current` | `resonator_spectroscopy_vs_current`, `qubit_01_spectroscopy` |
| `coupler_dc_spectroscopy` | `qubit_spectroscopy_vs_current` |
| `zz_coupling` | `n_rabi_oscillations` |
| `cz_parametrization` | `three_state_discrimination` |
| `cz_chevron` | `cz_parametrization` |
| `cz_calibration` | `cz_chevron` |
| `cz_local_phases` | `cz_calibration` |
| `cz_rb` | `cz_local_phases` |

A qubit is run for a node once it is calibrated for the nodes the node depends on: one that fails a node is
not run for the nodes after it, and the others go on. A qubit calibrated for a node, in this session or in
the results it started from, is not run for it again: running a node again does not mark the nodes after it
not calibrated, as in tergite-tuner. `run_node` runs one node for every qubit, calibrated or not.

`run_nodes` runs the nodes given, in that order, each for every qubit or coupler, calibrated or not,
whatever the graph says they depend on: a qubit or coupler that fails one is not run for the nodes after
it, nor a coupler whose qubit fails one, and a node left with none is skipped. Every name is checked before
anything runs.

To change what a node runs after, use the configuration's `depends_on`, or `open_with` with a graph of your own
([below](#a-callers-own-nodes)).

```rust
session.run_nodes(&["qubit_spectroscopy_vs_current", "coupler_dc_spectroscopy"])?;
```

`run_nodes_with` tells a closure as each node starts and ends, as `tune_with` does.

A coupler's node measures its control and target qubit at each of its currents: before the node's runs at
a current, the SPI rack ramps each coupler's DAC to it, one after another, and after the last, or an error or
a stop, ramps each back to what it was. tergite-tuner sets them to 0 instead. Couplers that share a qubit
are measured in rounds, one after another, where tergite-tuner refuses them. A `Stopper` stops a coupler's
node, of `tune` or `run_node`, before its next current, and a ramp under way where it is; it does not stop
the currents being put back, so a coupler is never left biased. A coupler is run
for a qubit's node, such as `resonator_spectroscopy`, once both its qubits are calibrated for it.

`open` ramps each coupler with a `parking_current` in its state to it, as tergite-tuner parks its couplers
at `initial_parking_current` for a session, so that its qubits are calibrated with it there; one beyond its
DAC's `max_current` is `InvalidInput`. A session leaves its couplers there when it ends. `open` does not
touch a coupler with no `parking_current`, which stays where the rack had it. A coupler node of a single current, as the CZ's are, runs at it.
A node that stores a new `parking_current` ramps the coupler there, and leaves its qubits, and the nodes of
their couplers that measure at or around a parking current, to be calibrated again; `tune` then goes over
its nodes again from the first: see [Parking](../nodes/parking.md#after-a-coupler-is-parked-elsewhere).
`coupler_dc_spectroscopy` measures nothing: it fits what its coupler's state keeps, from
`resonator_spectroscopy_vs_current` and `qubit_spectroscopy_vs_current`, which it runs after, and writes
no device file.
Each qubit of a coupler node's program reads its coupler's values under `coupler`, such as
`coupler:cz_pulse_frequency`, and its pair's under `control` and `target`; the dataset keeps the coupler's
record in each qubit's attributes as `coupler_state`.

A node stores each of its fits it finds; a field whose fit a run does not find loses what an earlier run
stored, so no value stands beside newer ones it was not found with.

An error, such as a hardware configuration that does not wire a qubit's drive, ends `tune` with the node's
name before its message; an error of a node's program names the run, by its outer sweeps' values. What the nodes before it stored is kept: `get_state()` and `results.json` hold it.

`tune_with` is `tune` telling a closure as each node starts and ends. A `Stopper`, from `get_stopper()`, may
be sent to another thread: its `stop()` ends the tune in hand before its next node, and a coupler's node, of a
tune or of `run_node`, before its next current, with an error of kind `Stopped`. While neither runs, it does
nothing.

```rust
let stopper = session.get_stopper();
// On another thread: stopper.stop();
session.tune_with("ramsey_correction", |progress| match progress {
    Progress::Started { node, elements } => println!("{node}: {elements:?}"),
    Progress::Finished { node, run } => println!("{node}: {:?}", run.fits.keys()),
})?;
let device_file = session.get_device_file()?;
```

`DeviceConfig` and `NodeConfig` are read with `from_toml`, `parse(text, Format)` of TOML or
JSON, or `read(path)` by its extension, and refused there if anything in them is wrong; each serialises as
it is read, so its JSON reads back as itself. [The C ABI](c-abi.md) and the wrappers take a session's
configuration as these, read once in Rust.

## A caller's own nodes

A `Graph` holds the nodes a session runs and what each runs after; `Graph::default()` is the table above.
A caller adds a node of its own, a `Node` with its program and analysis, and changes what a node runs after.
`Session::open_with` runs the graph; the configuration's `depends_on` is laid over it:

```rust
use qrace_tuner::nodes::{Element, Graph, Node};

const MY_NODE: Node = Node {
    name: "my_node",
    element: Element::Qubit,
    program: include_str!("my_node.qasm"),
    sweeps: &["amplitudes"],
    outer_sweeps: 0,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["rabi_oscillations"],
    needs: &["clock_freqs:f01", "rxy:duration"],
    repetitions: 1024,
    keeps_shots: false,
    keeps_fields: &[],
    get_inputs: None,
    settings: &[],
    get_points,
    analyse,
    stored: &[("rate", "my_rate")],
};

let mut graph = Graph::default();
graph.add_node(&MY_NODE)?;
graph.set_depends_on("t1", &["rabi_oscillations"])?;
config.depends_on.insert("all_xy".into(), vec!["ramsey_correction".into()]);
let mut session = Session::open_with(config, graph)?;
session.tune("my_node")?;
```

A node's name is new, and letters, digits and `_`; the nodes it runs after are in the graph, and none runs
after it. A graph in a circle is `InvalidInput`, and a refused change leaves the graph as it was. The node
configuration may have a section for a caller's node.

## What it is given

| Field | Is |
| --- | --- |
| `qubits` | The qubits to tune. The device file numbers them from 0 in this order. |
| `couplers` | The couplers to tune, each between two of the qubits. |
| `spi` | tergite-tuner's `spi_config.toml`: needed with couplers, with `spi_port`. |
| `spi_port` | The SPI rack's serial port, or `socket://HOST:PORT` for an emulated one: given with `spi`. |
| `device` | tergite-tuner's `device_config.toml`: what is known of each element before tuning. |
| `nodes` | tergite-tuner's `node_config.toml`: values laid over the device state while a node runs. |
| `hardware` | qblox-scheduler's hardware configuration, which qrace-control compiles for. |
| `clusters` | The address of each cluster of the hardware configuration, by its name. |
| `start` | An earlier run's results, laid over the device configuration. |
| `depends_on` | Changes to what a node runs after, by its name: see [A caller's own nodes](#a-callers-own-nodes). |
| `limits` | How far the session may go: see [Limits](#limits). Without them, nothing is held back. |
| `output` | The run's folder. Nothing is written without one; an empty path is refused. |
| `timeout` | How long a cluster may take to answer, and a program to run beyond how long it plays: a program of 1024 shots of 0.5 ms is waited for 0.5 s and the timeout. |

`open` connects to every cluster, and to the SPI rack if there are couplers. It refuses a qubit the device
configuration lacks, a cluster of the hardware configuration with no address, and a timeout of 0; and a
coupler the device configuration lacks, one whose `control_qubit` and `target_qubit` are not two qubits of
the session, and one with no DAC of its own in the SPI configuration. The
library reads no file and no environment variable: the caller reads the configurations.

### The device configuration

```toml
[device]
name = "two_transmons"

[device.resonator]
q06 = { VNA_frequency = 6.5006e9 }

[device.qubit.all]
measure.pulse_amp = 0.1
measure.pulse_duration = 2e-6
measure.acq_delay = 220e-9
measure.integration_time = 1.5e-6
reset.duration = 20e-6

[device.qubit.q06]
VNA_f01_frequency = 4.79e9

[device.coupler.q06_q07]
parking_current = 0
control_qubit = "q07"
target_qubit = "q06"
cz_phase_path = "via_20"
cz_half_duration = 200e-9
```

A coupler's `control_qubit` and `target_qubit` are two of the session's qubits. `parking_current`, in
amperes, is where `open` ramps it. `cz_phase_path`, `via_20` or `via_02`, says which qubit goes to 2 in the
CZ, the control or the target; `via_20` if left out. `cz_half_duration`, in seconds, the time the CZ takes
|11> to |20> or |02>, a chip's, has no default and is needed by `cz_parametrization` and `cz_chevron`.
`cz_mixer_frequency`, in hertz, above 0, is for a flux line on an RF output that a mixer brings down: the
mixer's local oscillator, such as 4.4e9 on Tergite's chips. Leave it out for a flux line on a baseband
output. See [The gates](../nodes/cz.md#the-gates).

`[device.<kind>.all]` is laid under each element of its kind that has a section of its own. A section other
than `resonator`, `qubit` and `coupler` under `[device]` is refused; `[layout]` is read and not used.

### The SPI configuration

```toml
[q06_q07]
spi_module_number = 4
dac_name = "dac1"
ramp_rate = 10e-3
```

Each coupler's section names the S4g module and DAC that bias it, as tergite-tuner's; `edge_group` is read
and not used. tergite-tuner ramps each current at 40 µA/s in steps of 1 µA, and refuses one beyond
±3.1 mA: `ramp_rate`, `ramp_max_step` and `max_current`, in amperes, change them, `max_current` up to an
S4g's 50 mA and `ramp_max_step` up to `max_current`. A field it does not know is `InvalidInput`, where
tergite-tuner ignores it, so that a misspelt one is not. The rack's span is left as it is. It is read
as qrace-control's `SpiConfig`; the rack's port, a serial port or `socket://HOST:PORT` for the twin's, is the
session's `spi_port`.

### The node configuration

```toml
[resonator_spectroscopy.all]
frequency_span = 4e6
repetitions = 512

[resonator_spectroscopy.q07]
frequency_span = 2e6
```

While a node runs, its `all` section and then the element's own are laid over each element's values.
Before anything runs, `InvalidInput` names the element and the value when:

- a section is not a node's (`open` refuses it), or a value is neither a setting of the node's nor one the
  element has, such as a misspelt name;
- a value the node needs is missing, or is out of its range;
- `repetitions` is in an element's section: the qubits are measured together, so it is in `all`;
- the run would keep more than 3,000,000 acquisitions, what a QRM holds: each point of each qubit is one,
  and of a node that keeps its shots, such as `ro_amplitude_two_state_optimization`, each repetition of
  each point. A node that keeps only each point's mean has the instrument average the repetitions.

A section for an element the session does not tune is not used.

### Qubits measured apart

A qubit node measures its qubits together, in one program, but for those it keeps apart, which it measures
in groups, one program after another; a coupler node's rounds keep them apart too. Two qubits are kept
apart when:

- a coupler of the session joins them, and their static ZZ, its `zz_coupling`, is not measured or is more
  than `max_zz`, 10 kHz by default: a Ramsey of one while the other is in a superposition fits its
  frequency off by up to half the ZZ;
- any of their `f01` and `f12` are closer than `min_detuning`, 30 MHz by default, where one's drive
  reaches the other.

Both are settings of every node, in its `all` section, in hertz. tergite-tuner measures every qubit
together.

### Limits

With `limits`, whoever hands out a chip says how far a session may go. Each program is checked after it is compiled and before
it is played, and each current before it is set. What is beyond a limit fails its node with `InvalidInput`, and the error names
the limit, the element and the value.

```toml
max_amplitude = { drive = 0.5, readout = 0.3, coupler = 0.5 }
max_energy_per_shot = { drive = 1e-5, readout = 1e-4, coupler = 1e-5 }
max_energy_per_run = { drive = 1e-2, readout = 1e-1, coupler = 1e-2 }
max_frequency_offset = 100e6
max_pulse_duration = 0.1
max_samples_per_waveform = 16384
max_capture_duration = 16e-6
max_repetitions = 2000
max_points = 5000
max_run_duration = 600
max_current = 2e-3

[frequencies]
"q06:mw-q06.01" = 4.8012e9
"q06:mw-q06.12" = 4.5713e9
"q06:res-q06.ro" = 6.5006e9
"q06_q07:fl-q06_q07.cz" = 77.9e6
```

| Limit | Of what |
| --- | --- |
| `max_amplitude` | Each sample of a pulse, as a part of full scale, by kind: `drive`, `readout` or `coupler`. |
| `max_energy_per_shot` | What one repetition of a program plays on a port, by kind: each sample's magnitude squared, times the nanosecond it lasts, added up, in s. |
| `max_energy_per_run` | The same over all that one run of a node plays. |
| `max_frequency_offset` | How far, in Hz, a frame may be from its frequency in `frequencies`. |
| `max_pulse_duration` | How long, in s, one repetition of a program lasts, with its delays and resets. A node measures all its points in each repetition. |
| `max_samples_per_waveform` | The samples of one pulse, one each nanosecond. |
| `max_capture_duration` | How long, in s, one capture lasts. |
| `max_repetitions` | The repetitions of a program. |
| `max_points` | The points a node sweeps of a qubit or a coupler: those of its sweeps multiplied, and for a coupler by its currents. |
| `max_run_duration` | How long, in s, the programs of one run of a node play together. The ramps of the currents are not in it. |
| `max_current` | The current of each coupler, in A, either way. |
| `frequencies` | What each frame is measured from, by its port and clock as the hardware configuration names them. |

- **Every limit is given**, and one that is left out or misspelt is refused: it would hold nothing back. A kind without an
  amplitude or an energy may not be played, and a frame that `frequencies` leaves out may not be used.
- **A frequency is measured from the one in the limits**, and never from `start` or from what a node found. For a coupler behind a
  mixer, that is the frequency its frame plays at, and not that of its CZ.
- **A node is checked as a whole** before it starts: all its programs, for all its qubits and currents. A node that searches measures
  only a part of them, so its `max_energy_per_run` and `max_run_duration` are checked as it goes, each program before it is
  played. So is a program whose frequencies follow a qubit. The currents are put back when such a node fails.
- **Currents** are checked wherever they come from: a sweep, a parking current that a node found, and those of `start` and of the
  device configuration, which are set as the session opens. A DAC rounds a current to one of its steps, so that it may be up to
  0.4 µA beyond the limit. A coupler that is further beyond it before its node starts is not measured, as it would be put back
  there.
- **The hardware configuration may not change what is checked.** A session with limits is not opened if it has `crosstalk`,
  `distortion_corrections`, an `init_offset_awg_path_I` or `init_offset_awg_path_Q`, or `latency_corrections` that differ on one
  port. An amplitude is a part of full scale: what a mixer correction or an attenuation makes of it is not in the limits, and
  the DC offsets of `mixer_corrections` are put out as they are given.
- Two pulses that overlap on one port are refused, as their amplitudes add up, and so is anything but pulses and captures. Ports
  that share an output are each checked by themselves. What only runs on a condition counts as played.

## The device state

`session.get_state()` is the device state, and `results.json` is it as JSON, in tergite-tuner's shape:

```json
{
  "transmons": {"q06": {"clock_freqs": {"readout": 6500000437.9}, "Ql": 19339.2, "Ql_error": 142.0, "resonator_minimum": 6500000000.0}},
  "couplers": {},
  "cs": {"q06": {"resonator_spectroscopy": "calibrated"}}
}
```

- Each qubit starts with its section of the device configuration, reading out at its resonator's
  `VNA_frequency` and driven at its `VNA_f01_frequency`, and from 1 to 2 at its `VNA_f12_frequency`, with
  `start` over it.
- A node stores each fit it names in its field, and the fit's error beside it, under the field's name and
  `_error`, when it has one. An element whose analysis fails, because its fit does not know what it
  measured, gets the status `not_calibrated` and keeps the values it had.
- The state changes only once the run's folder is written: a run that cannot write it changes nothing.
- `DeviceState::from_json`, `parse` and `read` read a `results.json`, for the `start` of a later session.
- `to_calibration_seed()` writes it as `calibration.seed.toml`, which qrace-runner starts from: each qubit's pulse and
  readout, the line that tells its states apart, and each coupler's CZ. Qubits are to be named `q` and a number, and
  couplers are numbered from 0 by name: give them the ids of qrace-runner's `coupling_dict`, if they differ there.

## The device file

The device state as OpenPulse, which a node's program includes as `device.inc`:

```qasm
cal {
    @qrace.port q06:res
    port q0_res;
    @qrace.clock q06.ro
    frame q0_ro = newframe(q0_res, 6500600000.0, 0.0);
    @qrace.clock q06.ro
    frame q0_acquire = newframe(q0_res, 6500600000.0, 0.0);
}
defcal reset $0 { delay[20000ns] q0_ro; }
defcal set_readout_frequency(float frequency) $0 { set_frequency(q0_ro, frequency); }
defcal measure $0 -> bit {
    play(q0_ro, constant(0.1, 2000ns));
    delay[220ns] q0_acquire;
    return capture_v1(q0_acquire, 1500ns);
}
```

A frequency a program sets, by `set_drive_frequency` or `set_readout_frequency`, stays set from one
repetition to the next, as on the instrument: a program that sets one sets it before each use, as the
nodes do.

A qubit with a drive frequency, `clock_freqs:f01`, also has a drive port and frame, which `reset` waits on
too, and the gates of its transition from 0 to 1 whose values it has:

```qasm
    @qrace.port q06:mw
    port q0_mw;
    @qrace.clock q06.01
    frame q0_01 = newframe(q0_mw, 4800000000.0, 0.0);

defcal set_drive_frequency(float frequency) $0 { set_frequency(q0_01, frequency); }
defcal spectroscopy(float amplitude) $0 { play(q0_01, constant(amplitude, 3000ns)); }  // with spec:spec_duration
defcal drive(float amplitude) $0 { play(q0_01, drag(amplitude, 28ns, 3.5ns, 0.0)); }
defcal x $0 { play(q0_01, drag(0.6, 28ns, 3.5ns, 0.0)); }
defcal x90 $0 { play(q0_01, drag(0.3, 28ns, 3.5ns, 0.0)); }
defcal y $0 { shift_phase(q0_01, pi / 2); play(q0_01, drag(0.6, 28ns, 3.5ns, 0.0)); shift_phase(q0_01, -pi / 2); }
defcal y90 $0 { ... }
defcal rxy(float theta, float phi) $0 { ... }
defcal rxy_motzoi(float theta, float phi, float motzoi) $0 { ... }
```

| Gate | Needs |
| --- | --- |
| `spectroscopy` | `spec:spec_duration` |
| `drive` | `rxy:duration`, and `rxy:motzoi`, 0 if it has none |
| `x`, `x90`, `y`, `y90` | those of `drive`, and `rxy:amp180` |
| `rxy(theta, phi)` | those of `x`: a turn by `theta` about the axis `phi` from x, as qblox-scheduler's `Rxy` |
| `rxy_motzoi(theta, phi, motzoi)` | those of `x`: `rxy` with the DRAG coefficient `motzoi` |
| `set_drive_frequency_12`, `spectroscopy_12`, `drive_12`, `x_12`, `x90_12`, `y_12`, `y90_12`, `rxy_12`, `rxy_motzoi_12` | the same on the transition from 1 to 2, of `clock_freqs:f12`, `r12:ef_duration`, `r12:ef_motzoi` and `r12:ef_amp180`, on the frame `q0_12` of the clock `<qubit>.12` |

A DRAG pulse's sigma is an eighth of its length and its beta is `rxy:motzoi` times sigma, in seconds, as
qblox-scheduler's and tergite-tuner's. A turn about another axis is the pulse played in a frame turned by
`phi`, and its amplitude is `rxy:amp180` times `theta / pi`.

`Session::get_device_file`, the caller's, measures a qubit as a bit once its two-state readout is
calibrated: once it has `extended_clock_freqs:readout_2state_opt`, `measure_2state_opt:pulse_amp`,
`measure_2state_opt:acq_rotation` and `measure_2state_opt:acq_threshold`. Its `measure` reads out at that
frequency and amplitude, and returns a 0 or a 1, the integration turned by the rotation and compared with
the threshold:

```qasm
    return capture_v2(q0_acquire, 1500ns, 2.7344129991312656, -0.00615336709311156);
```

A node's device file measures I and Q.

Each coupler of a coupler node's run, and each of the session's in `Session::get_device_file`, has its flux
port and its CZ's frame, and the [CZ's gates](../nodes/cz.md#the-gates) on its control and target qubit:

```qasm
    @qrace.port q06_q07:fl
    port c0_fl;
    @qrace.clock q06_q07.cz
    frame c0_cz = newframe(c0_fl, 81000000.0, 0.0);

defcal set_cz_frequency(float frequency) $1, $0 { set_frequency(c0_cz, frequency); }
defcal cz_pulse(float amplitude, duration length) $1, $0 { play(c0_cz, gaussian_square(amplitude, length, length - 20.0ns, 5.0ns)); }
defcal cz $1, $0 { set_frequency(c0_cz, 81000000.0); play(c0_cz, gaussian_square(0.45, 400ns, 400ns - 20.0ns, 5.0ns)); shift_phase(q1_01, ...); shift_phase(q0_01, ...); }
defcal cz $0, $1 { ... }
```

| Gate | Needs |
| --- | --- |
| `cz` | the coupler's `cz_pulse_frequency`, above 0 and at most 500 MHz, the most a sequencer plays, or, with a `cz_mixer_frequency`, below it; `cz_pulse_amplitude` and `cz_pulse_duration`, of at least 20 ns; and `cz_dynamic_control` and `cz_dynamic_target`, in degrees within a turn either way, if it has them |

For a coupler with a `cz_mixer_frequency`, each frequency of its CZ's frame is that less the frequency the
coupler sees: with 4.4e9 and a `cz_pulse_frequency` of 489.6e6,

```qasm
    frame c0_cz = newframe(c0_fl, 3910400000.0, 0.0);

defcal set_cz_frequency(float frequency) $1, $0 { set_frequency(c0_cz, 4400000000.0 - frequency); }
defcal cz $1, $0 { set_frequency(c0_cz, 3910400000.0); ... }
```

Ports and clocks have qblox-scheduler's names: `<qubit>:res`, `<qubit>:mw`, `<qubit>.ro`, `<qubit>.01` and
`<qubit>.12`.
A node names the values its gates need, and a qubit without one is `InvalidInput` before anything runs.
A pulse or an integration lasts more than 0 and at most 100 µs, a DRAG pulse at least 8 ns, and `rxy:amp180`
is above 0 and at most 1.
Durations are whole
nanoseconds; one that is not, or is negative, or an amplitude beyond full scale, is `InvalidInput`. A
duration the instrument cannot play, such as a reset of a second, is its `Instrument` error.

## A run's folder

| File | Holds |
| --- | --- |
| `results.json` | The device state after the last node. |
| `device.inc` | The device file of the device as calibrated after the last node, for a program of the caller's. |
| `<node>/` | The node's [dataset](./datasets.md), and `device.inc`, the device file its program included. |

A node run again into the same folder replaces its `<node>/`. A `<node>/` that holds no dataset is not a
run's, and is an `Io` error, not replaced; so is a folder that cannot be written. Both are found before the
instruments run.

## A node's program

A program includes `device.inc` and is given these inputs:

| Input | Is |
| --- | --- |
| `elements` | How many qubits run. |
| `points` | How many points each has: the product of its sweeps'. |
| `<sweep>` | Each sweep's values, `array[float, elements, n]`, or of `duration`. |
| `<sweep>_points` | How many values a sweep has, for a node of more than one. |

It measures each qubit's point into `measured[element * points + point]`, the outermost sweep's index
slowest. Each repetition is kept, and the dataset holds their mean; a node that `keeps_shots` holds each
repetition, a shot, over an axis `shots<qubit>` after its sweeps'.

A node's first `outer_sweeps` sweeps are outer: the program is compiled and run once for each of their
points, given as a sweep of that one point, and `points` counts the inner sweeps' only. The same program
serves either: `qubit_bring_up_spectroscopy` runs `qubit_01_spectroscopy`'s with its amplitudes outer. Each
point is compiled before any runs, and the dataset holds every point, as if it were measured in one run.

An outer sweep may set a field of the device state for its runs, as qblox-scheduler overrides an
operation's values: `outer_fields` pairs it with a field the device file reads, and each run's device file
is written with the sweep's point in it. `punchout` reads out at each of its amplitudes so. A node's
`reads_from` has its device file read a field from another: the nodes of the transition from 1 to 2 read
out at `extended_clock_freqs:readout_1`, as tergite-tuner's. Each field is read once, from a field that
no entry sets. The run's folder keeps the first run's device file.

A node's `get_inputs` gives its program inputs besides its sweeps, for each run: each an array of each
qubit's numbers, given as `array[float, elements, n]`, padded with 0 to the longest qubit's, and its length
as `<name>_points`. As an array of OpenQASM has at least one number, one with none is given as one 0. An
input's name is an identifier that no other input, sweep, `elements` or `points` takes, or the run is
`InvalidInput`. The benchmarking nodes give each run's Clifford sequences so. A node's `keeps_fields`
are values of the device state its analysis reads, which the dataset keeps in each qubit's variable's
attributes, so that a dataset is analysed again on its own: `randomized_benchmarking` keeps the boundaries
of the three-state readout it reads its shots with.

## Errors

An error has a `kind` and a `message`. One from qrace-control keeps its kind: `Connection`, `Timeout`,
`Protocol`, `Instrument`, `Unsupported` or `Stopped`. `InvalidInput` is a configuration, a name or a value
that cannot be used; `Io` a file that could not be written; `AnalysisFailed` an element whose fit failed,
which `run_node` reports in its `fits` rather than as its error.
