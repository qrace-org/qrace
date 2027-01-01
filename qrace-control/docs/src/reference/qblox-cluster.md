# Qblox cluster

qrace-control talks to a cluster over its SCPI port. A `Cluster` runs what the
[compiler](./qblox-compiler.md) made of a schedule, and sequences written by hand: a Q1ASM
program with its waveforms, weights and acquisitions.

## Run a sequence

```rust
use std::time::Duration;

use qrace_control::qblox::{Cluster, Sequence};

fn main() -> qrace_control::Result<()> {
    let timeout = Duration::from_secs(10);
    let sequence: Sequence = serde_json::from_str(r#"{"program": "wait 100\nstop"}"#).unwrap();

    let mut cluster = Cluster::connect("192.168.0.2", timeout)?;
    cluster.upload_sequence(2, 0, &sequence)?; // slot 2, sequencer 0
    cluster.arm_sequencer(2, 0)?;
    cluster.start_sequencer(2, 0)?;
    let status = cluster.wait_for_sequencer(2, 0, timeout)?;
    println!("{:?}", status.state);
    Ok(())
}
```

`examples/run_sequence.rs` in the `qrace-control` crate does the same from a sequence file and
prints what was acquired:

```sh
cargo run --example run_sequence -- <address> <slot> <sequencer> <sequence file>
```

## The API

Everything is in `qrace_control::qblox`. Slots, sequencers and indices are `u32`; timeouts are
`std::time::Duration`.

| Call | Returns | What it does |
| --- | --- | --- |
| `Cluster::connect(address, timeout)` | `Cluster` | Connects, identifies the instrument and lists its modules. The port defaults to 5025. |
| `get_identity()` | `&Identity` | `manufacturer`, `model`, `serial`, `firmware_version`, `scpi_version`. |
| `get_modules()` | `&BTreeMap<u32, Module>` | By slot: `slot`, `model` (such as `cluster_qrm`), `is_rf`. |
| `upload_sequence(slot, sequencer, &sequence)` | `()` | Replaces the sequencer's program, waveforms, weights and acquisitions. |
| `arm_sequencer`, `start_sequencer`, `stop_sequencer` | `()` | Control one sequencer. |
| `get_sequencer_status(slot, sequencer)` | `SequencerStatus` | `status`, `state`, `exit_code`, `info_flags`, `warn_flags`, `err_flags`, `log`. |
| `wait_for_sequencer(slot, sequencer, timeout)` | `SequencerStatus` | Polls until the sequencer is no longer running. |
| `get_acquisitions(slot, sequencer)` | `BTreeMap<String, Acquisition>` | Everything acquired, by acquisition name. |
| `check_error_queue()` | `()` | Empties the cluster's error queue; fails if it held anything. |
| `prepare`, `start`, `wait_done`, `get_results` | | Run compiled instructions and fetch what they measured: see the [compiler](./qblox-compiler.md#compile-and-run). |
| `start_all_sequencers()`, `stop_all_sequencers()` | `()` | Start every armed sequencer together; stop every sequencer. |
| `delete_acquisition_data(slot, sequencer)` | `()` | Clears what a sequencer acquired, keeping its acquisitions. |
| `store_scope_acquisition(slot, sequencer, name)` | `()` | Moves the trace the module's scope recorded into an acquisition. |

Settings:

| Call | What it does |
| --- | --- |
| `set_reference_source(is_internal)` | Picks the cluster's 10 MHz reference. |
| `set_module_parameter(slot, parameter, value)`, `get_module_parameter(slot, parameter)` | One number of a module. `ModuleParameter` is `OutputAttenuation(n)`, `InputAttenuation(n)`, `InputGain(n)`, `DacOffset(n)`, `OutputAmplifierOffset(n)`, `InputOffset(n)`, `LoFrequency(n)` or `LoEnabled(n)`; `ModuleParameter::from_name("output_attenuation", n)` makes one from a name, as the C ABI does; Python takes `n` apart, as `set_module_parameter(slot, parameter, index, value)` with the enum `ModuleParameter`, and Go has a type of its own. A QCM-RF has local oscillator 0 for output 0 and 1 for output 1; a QRM-RF has only oscillator 1. |
| `calibrate_lo(slot, index)`, `calibrate_sidebands(slot, sequencer)` | Has an RF module calibrate the leakage of a local oscillator, or the unwanted sideband of a sequencer, and set the corrections itself. Rust only; [`prepare`](./qblox-compiler.md#automatic-mixer-calibration) does both where the hardware options ask for it. |
| `get_sequencer_config(slot, sequencer)`, `update_sequencer_config(slot, sequencer, &changes)` | A sequencer's settings, as the JSON the cluster keeps. A change is a JSON pointer and a value, such as `("/awg/0/nco/freq_hz", json!(50e6))`; the rest is kept. |
| `get_channel_map`, `set_channel_map`, `get_acquisition_channel_map`, `set_acquisition_channel_map` | Which outputs, or inputs, each of a sequencer's two paths is connected to. |
| `get_scope_config(slot)`, `update_scope_config(slot, &changes)` | What a readout module's scope records, and when. |
| `get_io_channel_config(slot, channel)`, `update_io_channel_config(slot, channel, &changes)` | The settings of a channel of a [QTM](./qblox-compiler.md#the-qtm), 0 to 7, as the JSON the cluster keeps. A change is the name of a value and what to set it to, such as `("out_mode", json!("high"))`; the rest is kept. |
| `get_io_channel_scope_data(slot, channel)` | What the scope of a channel of a QTM recorded since it was last read: its level each nanosecond, or `[kind, time]` for each event, as the channel's `scope_mode` says. |

`SequencerStatus.state` is a `SequencerStates` (`Idle`, `Armed`, `Running`, `Q1Stopped`,
`Stopped`) and `.status` a `SequencerStatuses` (`Okay`, `Warning`, `Error`). `has_waveforms(&module)`,
`has_acquisitions(&module)` and `is_timetag(&module)` say what a module can do. Of a QTM, the bins
`get_acquisitions` returns hold counts on path 0 and times, in 1/2048 ns, on path 1, both averaged
and neither scaled. The types are plain structs with public
fields, and `cargo doc --open -p qrace-control` lists them all.

Every call returns `qrace_control::Result`. An `Error` has a `kind` and a `message`:

| Kind | Meaning |
| --- | --- |
| `Connection` | The cluster could not be reached, or the connection broke. |
| `Timeout` | No answer within the timeout. |
| `Protocol` | An answer SCPI does not allow. |
| `Instrument` | The cluster reported an error, for example a program that does not assemble. |
| `Unsupported` | Not a Qblox cluster, or one whose SCPI version is above 1.x. |
| `InvalidInput` | A slot without a module, a name with a quote, a program with a character that is not ASCII, acquiring on a QCM. |

## Sequences

A `Sequence` has the layout of a qblox-instruments sequence file, so files written for
`qblox-instruments` load unchanged:

```json
{
  "program": "play 0, 0, 100\nstop",
  "waveforms": {"block": {"data": [0.5, 0.5], "index": 0}},
  "weights": {},
  "acquisitions": {"averaged": {"num_bins": 10, "index": 0}}
}
```

Only `program` is required; `waveforms`, `weights` and `acquisitions` may be left out, and so may
an `index`, which the cluster then picks. In Rust, a `Sequence` is a struct of `program: String`
and three `BTreeMap`s by name, of `Waveform { data: Vec<f64>, index: Option<u32> }` and
`AcquisitionSpec { num_bins: u32, index: Option<u32> }`; it implements `Default` and serde's
`Deserialize`.

Acquisitions come back in the layout of qblox-instruments too, as an `Acquisition` with the same
field names (`acquisition.bins.integration.path0`, and `is_out_of_range` for `out-of-range`): `index`, then
`acquisition.scope.path0/path1` (`data`, `out-of-range`, `avg_cnt`) and `acquisition.bins`
(`integration.path0/path1`, `threshold`, `avg_cnt`). Values are scaled as the driver scales
them. A bin nothing was acquired into is NaN, which JSON writes as `null`.

A program that does not assemble fails with the assembler's log, which runs over several lines.

## What is supported

- QCM and QRM modules, baseband and RF, and the QTM, which holds acquisitions but no waveforms
  or weights. QRC modules are listed but cannot be used.
- Cluster firmware 0.13.0 up to, not including, 3.0.0: the range `qblox-instruments` states for
  its releases from 1.1.0 up. A cluster is taken or refused by the SCPI version it reports, 0.x or
  1.x.
- `upload_sequence` changes no setting: a sequencer runs a hand-written sequence with the
  settings it already has. `prepare` sets what was compiled.

## The emulator

[The twin](./twin.md) emulates the clusters, the SPI racks, the wiring and the chip. One of its clusters can also run
alone, with no chip, to test what is sent to it. The command for that, `qrace-instruments-emulator`, is in the twin's crate.
It answers SCPI on a local port as a cluster does. It assembles a program as a
cluster does, and refuses what one refuses with the same log: see the [Q1 assembler](./q1asm.md).
It keeps what is uploaded and set, plays what is started, and measures what comes back. Its error
queue answers as the dummy cluster of qblox-instruments does: `0,<message>`.

```sh
cargo run -p qrace-twin --bin qrace-instruments-emulator -- qblox --port 5025 --module 2=qcm --module 4=qrm --cable 4.0=4.0 --cable 4.1=4.1
```

A cable, `SLOT.OUTPUT=SLOT.INPUT[:GAIN[:DELAY]]`, takes what an output plays to an input, times the
gain, and later by the delay in nanoseconds. On an RF module an output and an input are its RF
connectors; on a baseband one they are its channels. An input with no cable hears silence, and one
with several hears their sum. A cable to a slot with no module, or to an output or an input its
module does not have, is refused. In Rust, `ClusterEmulator::set_link` sets any `Link`, which is how a
chip is put behind the cluster. A run asks a link what reaches an input for each acquisition, the
earliest first across every sequencer, then for what the scope records; it tells the link first
that the run starts, and once it is played takes the errors the link had, which go in the error
queue. A link may also give white noise at an input, which the emulator draws from the
link's own random numbers: once for an integrated value, as the sum of the noise on its samples, and
once for each sample of the scope, as the sum over the acquisitions it averages.

A run plays every sequencer that was started, of every module, from one start, before the next
query other than `SYSTem:ERRor:COUNt?` is answered, so sequencers started one after another
through the library are played together. Time is not real: a run is done when it is played. A sequencer:

- runs its program: registers, arithmetic, jumps, waits, `play`, `acquire` and `acquire_weighed`,
  and `upd_param`, with what each of them latches: gains, offsets, the NCO's frequency and phase,
  and markers. An immediate is the right operand of a calculation wherever it stands, as the
  assembler encodes it: `sub 5,R1,R2` sets R2 to R1 - 5;
- plays each waveform through the gains and offsets of its program and of its settings, the
  setting's gain × (the program's gain × the sample + the program's offset) + the setting's
  offset, turned by its NCO if it modulates; on an RF output, at the local oscillator's frequency,
  attenuated, and only while its marker for that output is set. Nothing is played after the
  program stops, so a waveform that lasts longer is cut;
- acquires what reaches its inputs, attenuated or amplified, taken down by the local oscillator,
  demodulated by its NCO as it was the delay set before, and integrated over the integration length
  or weighed. Each bin sums what it acquires and counts it; the threshold counts a result that, turned
  by the rotation set, is above it;
- records the scope: 16,384 nanoseconds of each input from the last acquisition of the sequencer
  it follows, or summed over all of them on a path that averages. A run that acquires nothing
  leaves the trace of the run before.

What a sequencer acquires is added to what its bins hold, run after run, until
`delete_acquisition_data` or an upload clears it.

A sequencer plays on what others measured through the cluster's trigger network:

- One with `thresholded_acq_trigger_en` sends the thresholded result of each acquisition to its
  address, if it is 1 once `thresholded_acq_trigger_invert` is applied. The result is counted
  364 ns after the integration ends, the wait `qblox-scheduler` leaves for it, also when the
  program stops before the integration does. In the settings of `qblox-instruments` these are
  `/acq/0/th_acq_trg_map/en`, `addr` and `inv`.
- `acquire_ttl` opens and closes a window that counts the times an input, `ttl_acq_input_select`,
  rises above `ttl_acq_threshold`: into one bin's count, or one trigger to each bin in turn with
  `ttl_acq_auto_bin_incr_en`. A rise is from the nanosecond before: an input already high when
  the window opens is not one, and a rise as it closes is not counted. A trigger past the last
  bin raises `ACQ_BIN_INDEX_INVALID`, and a window that is not closed counts until the program
  stops. A sequencer that sends its results sends each of these triggers, counted 364 ns after
  it, also after its window closes. These are `/acq/0/ttl/in`, `/acq/0/ttl/threshold` and
  `/acq/0/ttl/auto_bin_incr_en`.
- Each sequencer counts the triggers of each address while `set_latch_en` has its latch enabled,
  and `latch_rst` sets the counts to 0. A trigger counted at the time of either is counted first.
  The counts and the latch start afresh with each run.
- After `set_cond 1,mask,operator,duration`, each real-time instruction is played if the
  addresses of the mask, each holding when its count reaches `trigger<n>_count_threshold` (or
  not, with `trigger<n>_threshold_invert`), are joined by the operator into a result that holds:
  `or`, `nor`, `and`, `nand`, `xor` or `xnor`. One that is not played is a wait of `duration`, or
  nothing if it takes no time, such as `set_ph_delta`. `wait_sync` and `set_cond` are always
  played. The condition is asked when each instruction is played. A mask with no address holds
  for `nor`, `and` and `xnor`; operators 6 and 7 never hold. Address n's settings are
  `/seq_proc/trg/<n-1>/count_threshold` and `threshold_invert`.
- What `set_next_bins` sets is not what a condition plays on: that is what was measured.

These follow the documentation of Qblox and `qblox-scheduler`.

A wait shorter than 4 ns, a waveform, a weight, an acquisition or a bin that was not uploaded, and a
program that never stops, stop the run of that sequencer with the status `ERROR` and the flag a
cluster raises. A program that uses an instruction of a QTM or of feedback, or `mulu32` or
`muls32`, is not played: it stops at once, as does a program of a QTM, and its log says why. The
input offsets, `lo_enabled` and the output offsets of an RF module are kept and not played.

An output of a QCM or QRM holds its offset through a run, as a fraction of the 2.5 V or 0.5 V of full scale, whether a
sequencer plays on it or not.

The mixer of an RF output is ideal. A mixer correction of its sequencer, which makes up for one that is not, therefore
lets a part of the other sideband through: with a gain ratio of 0.9, a twentieth of the amplitude.

A waveform or a weight with a sample outside -1 to 1, or that would take the waveforms or the
weights of a sequencer past 16,384 samples, is refused with an error in the queue.

A test may still set what an acquisition holds after the next start, with
`ClusterEmulator::set_next_bins`: what is set takes the place of what is played, as it is, and is
forgotten after that start.

A module is `qcm`, `qcm-rf`, `qrm`, `qrm-rf` or `qtm`. An emulated QTM has eight sequencers, eight
channels and two quads, and keeps the configuration of each channel and quad.

In Rust tests, `qrace_twin::emulator::qblox::ClusterEmulator::start` runs one on a free port.

### The driver of qblox-instruments

The `Cluster` driver of `qblox-instruments` opens a connection of its own to each module, on port 25000
plus its slot at the address of the cluster. `--module-ports` listens on those ports too, as does
`ClusterEmulator::open_module_ports` in Rust:

```sh
cargo run -p qrace-twin --bin qrace-instruments-emulator -- qblox --port 5025 --module-ports --module 2=qcm --module 4=qrm
```

```python
from qblox_instruments import Cluster

cluster = Cluster("emulated", "127.0.0.1", port=5025)
```

The ports of the modules are fixed, so one emulator on a machine has them at a time. A command on the port of
a module needs no `SLOT<s>:`, and each port has an error queue of its own.

With versions 1.3.1 and 1.4.2 of `qblox-instruments` the driver reads the identity and the modules, sets and
reads settings of sequencers, uploads sequences and reads their waveforms and weights back, arms, starts and
stops, reads states, acquisitions and the assembler log, and takes a snapshot of a `Cluster` of QCM, QRM and QTM
modules. Of a QTM it keeps what the channels and quads are told; a quad is at first not oversampled and fans
its inputs out, as on the dummy cluster of `qblox-instruments`, and every input reads low, since nothing
drives it.

The emulator keeps the external trigger input, the LED brightness and the predistortion filters, with the
net-zero pulse, and plays none of them. Until they are set, the LEDs are `HIGH`, every filter state is
`enabled` and every coefficient 0, as on the dummy cluster of `qblox-instruments`; the trigger input has no
delay, is not enabled and has address 1. No trigger is counted by the trigger monitor, and no filter delays
an output. The status of the clock is an empty object.

### qblox-scheduler

On top of the driver, the `InstrumentCoordinator` of `qblox-scheduler` 1.1.1 runs a schedule on the emulator,
or on [the twin](./twin.md), with a `ClusterComponent` of the `Cluster`:

```python
coordinator = InstrumentCoordinator("coordinator")
coordinator.add_component(ClusterComponent(cluster))
coordinator.prepare(SerialCompiler("compiler").compile(schedule, device.generate_compilation_config()))
coordinator.start()
acquisitions = coordinator.retrieve_acquisition()
```

`tests/reference/qblox_scheduler_run.py` runs loops of the instrument, traces and a conditional reset of
schedules of pulses so, with versions 1.3.1 and 1.4.2 of `qblox-instruments`.

The coordinator starts the sequencers module by module and reads states in between. So, as a cluster does
with its SYNQ network, a sequencer that was started with `sync_en` and whose program has a `wait_sync`
stays `RUNNING`, without playing, while another with `sync_en` is armed and not yet started. They then play
from one start. Clusters joined by SYNQ do so together, [as the twin documents](./twin.md#several-clusters).

`retrieve_hardware_logs` does not work: the logs of a cluster are files that are not read over SCPI, and the
emulator has no IP configuration to say where they are.

## The protocol

Commands are lines of text over TCP port 5025, ending in a line feed. Answers end in a carriage
return and a line feed. Binary data travels as an IEEE 488.2 block: `#`, one digit giving the
number of length digits, the length, then that many bytes.

| Step | Commands |
| --- | --- |
| Identify | `*IDN?`, `*DESCribe?`, `*MODS?`, `BP:MODules?`, `STATus:GENeral:STATE?` |
| Error queue | `SYSTem:ERRor:COUNt?`, `SYSTem:ERRor:NEXT?` |
| Program | `SLOT<s>:SEQuencer<q>:PROGram <block>`, then `SLOT<s>:STATus:ASSEMbler:SUCCess?` and `...:LOG?` |
| Waveforms | `...:AWG:WLISt:WAVeform:DELete "all"`, `:NEW "<name>",<length>,0`, `:DATA "<name>",<block>`, `:INDex "<name>",<index>` |
| Weights | The same under `...:ACQ:WLISt:WEIght` |
| Acquisitions | `...:ACQ:ALISt:ACQuisition:DELete "all"`, `:NEW "<name>",<bins>`, `:INDex "<name>",<index>` |
| Run | `...:ARM`, `...:START`, `...:STOP`, `...:STATE?`, `...:CLR:FLAGS`; `SLOT:SEQuencer:START` and `:STOP` for all, `SLOT<s>:SEQuencer:START` and `:STOP` for those of a module |
| Read back | `...:AWG:WLISt?`, `...:ACQ:WLISt?` |
| Results | `...:ACQ:ALISt?`, `...:ACQ:ALISt:ACQuisition:DATA "<name>"`, `:DATA:DELete "all"` |
| Sequencer settings | `SLOT<s>:SEQuencer<q>:CONFiguration` and `?`, a JSON block; `...:CHANnelmap`, `...:ACQ:CHANnelmap` |
| Module settings | `SLOT<s>:AFE:ATT:OUT<n>`, `:ATT:IN<n>`, `:GAIN:INAMP<n>`, `:OFFSet:DAC<n>`, `:OFFSet:OUTAMP<n>`, `SLOT<s>:AFE:ATT:OUT<n>:MAX?`, `SLOT<s>:MRK<n>:INVert:ENAble`, `SLOT<s>:STATus:QUEStionable:FREQuency:LO<n>`, `SLOT<s>:ACQ:SCOpe:CONFiguration` |
| Reference | `STATus:QUEStionable:FREQuency:REFerence:SRC` |
| Trigger input and LEDs | `TRG:IN:DLY`, `TRG:IN:MAP:ENAble`, `TRG:IN:MAP:ADDRess`, `STATus:QUEStionable:LED:BRIGHTness` |
| Filters | `SLOT<s>:PREDISTortion:CONFiguration`, a JSON block of which what is named is set; `...:NETZero:PULSE:AMPlitude`, `:SLEWRate`, `:ENable` |

Samples are 32-bit floats, least significant byte first. The program is sent without comments
or blank lines. These commands are the same in every SCPI version up to 1.2.
