# Qblox compiler

`qrace_control::qblox::compile` turns a [timed schedule](./timed-schedule.md) and a hardware
configuration into what each cluster needs to run it: per sequencer a Q1ASM program, waveforms,
weights and acquisitions, and the settings of the sequencers and modules.

For the schedules it supports, the instructions are the ones `qblox-scheduler` 1.1.1 compiles.

## Compile and run

```rust
use std::time::Duration;

use qrace_control::qblox::{Cluster, HardwareConfig, compile};
use qrace_control::schedule::TimedSchedule;

fn main() -> qrace_control::Result<()> {
    let timeout = Duration::from_secs(10);
    let schedule = TimedSchedule::from_json(&std::fs::read_to_string("schedule.json").unwrap())?;
    let config = HardwareConfig::from_json_or_yaml(&std::fs::read_to_string("hardware.yaml").unwrap())?;

    let compiled = compile(&schedule, &config)?;
    let instructions = &compiled.clusters["cluster0"];

    let mut cluster = Cluster::connect("192.168.0.2", timeout)?;
    cluster.prepare(instructions)?; // settings, programs, waveforms
    cluster.start(instructions)?; // all sequencers together
    cluster.wait_done(instructions, timeout)?;
    for (label, result) in cluster.get_results(instructions)? {
        println!("{label}: {:?}", result.values);
    }
    Ok(())
}
```

`examples/run_schedule.rs` in the `qrace-control` crate does this from two files, against the
emulator or a cluster:

```sh
cargo run -p qrace-twin --bin qrace-instruments-emulator -- qblox --module 2=qcm-rf --module 4=qrm-rf
cargo run --example run_schedule -- 127.0.0.1:5025 \
    crates/interface/rust/examples/data/schedule.json crates/interface/rust/examples/data/hardware_config.json
```

| Call | What it does |
| --- | --- |
| `compile(&schedule, &config)` | Returns `CompiledInstructions`: `clusters`, by cluster name. Touches no instrument. |
| `cluster.prepare(&instructions)` | Sets the reference source, the module and sequencer settings, the channel maps and the scope, uploads each sequence, then has the modules [calibrate the mixers](#automatic-mixer-calibration) that call for it. Fails with `InvalidInput` if the cluster lacks a module that was compiled for. |
| `cluster.start(&instructions)` | Stops everything on the cluster, clears what the sequencers acquired, arms them and starts them together. |
| `cluster.wait_done(&instructions, timeout)` | Waits for every sequencer. Fails with `Timeout`, with `Instrument` if one stopped on an error, or with `Stopped` if the run was [stopped](#stopping-a-run). Stores a recorded trace with its acquisition. |
| `cluster.get_results(&instructions)` | Returns what was measured, by acquisition label: see [Results](#results). |

To run again, call `start` and `wait_done` again; `prepare` is needed once per set of instructions.

### Stopping a run

A run is stopped from another thread, through what `get_run_control` gives:

```rust
let control = cluster.get_run_control();    // before the wait, which holds the cluster until it is done
let waiting = thread::spawn(move || cluster.wait_done(&instructions, timeout));
// ...
control.stop();
let result = waiting.join().unwrap();    // Err, of the kind Stopped
```

- `stop()` stops every sequencer of the cluster, and `wait_done` or `wait_for_sequencer` fails with `Stopped`.
- It is of the run that was armed last: the next `start`, `arm` or `arm_sequencer` is not stopped.
- In Python, Ruby and R an interrupt, such as Ctrl-C, stops the run too. In Go the `context.Context` of the call does. In C,
  `qrace_control_qblox_get_run_control` gives the handle that `qrace_control_run_control_stop` takes.

On a cluster each repetition starts with 4 ns in which the clock phases are reset, so it lasts
4 ns longer than the schedule.

## Hardware configuration

The file `qblox-scheduler` reads, as JSON or YAML: `HardwareConfig::from_json`, `from_yaml` or
`from_json_or_yaml`.

```json
{
  "hardware_description": {
    "cluster0": {
      "instrument_type": "Cluster",
      "ref": "internal",
      "modules": {"2": {"instrument_type": "QCM_RF"}, "4": {"instrument_type": "QRM_RF"}}
    }
  },
  "hardware_options": {
    "modulation_frequencies": {
      "q0:mw-q0.01": {"interm_freq": 80e6},
      "q0:res-q0.ro": {"lo_freq": 7.1e9}
    },
    "output_att": {"q0:mw-q0.01": 10, "q0:res-q0.ro": 20},
    "input_att": {"q0:res-q0.ro": 4}
  },
  "connectivity": {
    "graph": [
      ["cluster0.module2.complex_output_0", "q0:mw"],
      ["cluster0.module4.complex_output_0", "q0:res"],
      ["cluster0.module4.complex_input_0", "q0:res"]
    ]
  }
}
```

- `hardware_description` lists each cluster, its reference source (`internal` or `external`) and
  the module in each slot.
- `connectivity.graph` wires a module channel to a port. A port that is acquired from is wired to
  an output and an input of the same module, or to an input alone. A channel is
  `complex_output_<n>` or `complex_input_<n>`, or on a baseband module `real_output_<n>` or
  `real_input_<n>`, one output or input on its own: outputs 0 to 3 on a QCM, and outputs and
  inputs 0 and 1 on a QRM. A flux line is wired to a real output and played with the clock
  `cl0.baseband`.
- `digital_output_<n>` is a marker of the module, which a [`MarkerPulse`](#marker-pulses) holds
  high: 0 to 3 on a QCM and a QRM, 0 and 1 on a QCM_RF and a QRM_RF. Its port is wired to nothing
  else.
- Real input 0 is acquired on path I and real input 1 on path Q, as `qblox-scheduler` connects
  them.
- `hardware_options` are by `"<port>-<clock>"`:

| Option | Fields | Meaning |
| --- | --- | --- |
| `modulation_frequencies` | `interm_freq`, `lo_freq` | On an RF module, the clock frequency is `lo_freq + interm_freq`; give one and the other follows. Every port and clock on an RF module needs one of them, `cl0.baseband` included: a pulse with no clock on `q0:mw` needs an entry for `q0:mw-cl0.baseband`. On a baseband module the sequencer is modulated at the clock frequency, unless its port is wired through an [IQ mixer](#external-local-oscillators) outside the cluster. |
| `mixer_corrections` | `dc_offset_i`, `dc_offset_q`, `amp_ratio`, `phase_error`, `auto_lo_cal`, `auto_sideband_cal` | Offsets in volts, on an RF module too, where they are set in millivolts. An RF module finds them itself with [`auto_lo_cal` and `auto_sideband_cal`](#automatic-mixer-calibration). |
| `latency_corrections` | seconds | Delays one port and clock against the others. Rounded to a whole nanosecond. |
| `input_gain` | `gain_I`, `gain_Q`, or one number | Decibels, baseband readout modules: the two of a complex input, or the one of a real input. |
| `output_att`, `input_att` | decibels | RF modules. |
| `sequencer_options` | `init_offset_awg_path_I`, `init_offset_awg_path_Q`, `init_gain_awg_path_I`, `init_gain_awg_path_Q`, `ttl_acq_threshold` | The sequencer's offsets and gains before the program changes them. On a QRM, what a real input rises above to be a trigger that is [counted](#counting-triggers), between -1 and 1 of its full scale. |
| `nco_prop_delay_comp` | nanoseconds | Compensates the delay between output and input. |
| [`crosstalk`](#crosstalk) | by port and clock, then by the one it reaches | Compensated in the pulses. |
| [`distortion_corrections`](#distortion-corrections) | a filter | Run on the waveforms when compiling. |

- A module and its channels take options of their own in `hardware_description`:
  [`rf_output_on`](#switching-rf-outputs) of an RF module, and
  [`mix_lo` and `downconverter_freq`](#mix_lo-and-downconverter_freq) of a channel.

### Switching RF outputs

`rf_output_on` of a QCM_RF or a QRM_RF is `true`, the default, `false` or `"auto"`. With
`"auto"` the marker that switches an output on is set for its pulses, as `qblox-scheduler` does:

```json
"modules": {"2": {"instrument_type": "QCM_RF", "rf_output_on": "auto"}}
```

- The output is on from 15 ns before a pulse to its end. Pulses of one port that are 35 ns or
  less apart share one span, from 15 ns before the first to the end of the last.
- A pulse starts 15 ns or later into the schedule, or into the body of the loop or conditional it
  is in, and is not the last operation listed there: add an `IdlePulse` after it.
- The pulses of a port that share a span are listed in the order of their times. Otherwise
  `qblox-scheduler` leaves the earlier one without its output on, which is `InvalidInput` here.
- An `rf_output_on` of `"auto"` on a module that is not an RF one is `InvalidInput`.
- With `false` or `"auto"`, a [`MarkerPulse`](#marker-pulses) on a port of an RF output switches
  the output on.
- `compiler_options.retime_allowed`, with which `qblox-scheduler` moves operations to make room,
  is `Unsupported`.

### `mix_lo` and `downconverter_freq`

```json
"modules": {"2": {"instrument_type": "QCM", "complex_output_0": {"mix_lo": false, "downconverter_freq": 9e9}}}
```

- `downconverter_freq` is that of a downconverter after a complex output. The frequencies are
  compiled for `downconverter_freq` less the clock's frequency, which is not below 0.
- With `mix_lo: false` the [local oscillator](#external-local-oscillators) of a baseband module is
  at the clock's frequency, whatever `lo_freq` says, and the sequencer at the `interm_freq`,
  which is needed.
- An RF module mixes whatever `mix_lo` says. A baseband module with no local oscillator reads
  neither option.
- A `SetClockFrequency` shifts the modulation by its frequency less the clock's own, not by what a
  downconverter makes of it, as in `qblox-scheduler`.

### Crosstalk

`crosstalk` says how much of what is played on one port and clock reaches another:

```json
"crosstalk": {
  "q0:fl-cl0.baseband": {"q1:fl-cl0.baseband": 0.1},
  "q1:fl-cl0.baseband": {"q0:fl-cl0.baseband": -0.08}
}
```

- A value is a number, or a complex one such as `"0.1-0.02j"`. The matrix of them, with 1 from
  each port and clock to itself, is inverted. A pulse asked for on one port and clock is played
  on each with its amplitude times the entry of the inverse.
- Every port and clock that a pulse is on is named. One that only compensates takes a sequencer,
  and its clock has a frequency.
- Offsets held by the program are compensated with their pulse; markers are not.
- A pulse in a `LoopOperation` or a `ConditionalOperation` is `Unsupported`:
  `qblox-scheduler` plays it uncompensated.
- Unlike `qblox-scheduler`, each pulse is scaled once: it scales pulses that are equal again for
  each time they are played. It also drops path Q of complex numerical samples, which is kept
  here.

### Distortion corrections

A software correction names a filter that each waveform of a port and clock goes through:

```json
"distortion_corrections": {
  "q0:fl-cl0.baseband": {
    "filter_func": "scipy.signal.lfilter",
    "input_var_name": "x",
    "kwargs": {"b": [1.05, -0.98], "a": [1, -0.93]},
    "clipping_values": [-0.55, 0.55],
    "sampling_rate": 1e9
  }
}
```

- `filter_func` is `scipy.signal.lfilter`, with `b` and `a`, or `scipy.signal.sosfilt`, with
  `sos`. The filter starts at rest for each pulse. Another function is `Unsupported`.
- A pulse is sampled at `sampling_rate` (1 GHz by default), filtered, clipped to
  `clipping_values` if given, and played as a `NumericalPulse` of what came out.
- Pulses that overlap are added before the filter. Of a square pulse of 100 ns or more, held by
  an offset, only the short pulse that ends it is filtered, as in `qblox-scheduler`.
- A ramp longer than 2 µs is `Unsupported`.
- Unlike `qblox-scheduler`, a corrected pulse keeps its `phase`.
- Corrections by the filters of the module's outputs (`exp0_coeffs` to `exp3_coeffs`,
  `fir_coeffs`, `ihp_coeffs`, one set or two) are `Unsupported`, as is
  `distortion_correction_latency_compensation`.

### Automatic mixer calibration

An RF module measures the leakage of a local oscillator and the unwanted sideband of a sequencer
through its mixer, and sets the corrections itself.

```json
"mixer_corrections": {
  "q0:mw-q0.01": {"auto_lo_cal": "on_lo_interm_freq_change", "auto_sideband_cal": "on_interm_freq_change"}
}
```

| Option | Values | The module calibrates |
| --- | --- | --- |
| `auto_lo_cal` | `off`, `on_lo_freq_change`, `on_lo_interm_freq_change` | The leakage of the local oscillator of the port's output, when its frequency changes, or also when the intermediate frequency of a sequencer on that output does. It sets the offsets of the output. |
| `auto_sideband_cal` | `off`, `on_interm_freq_change` | The sideband of the port and clock's sequencer, when its intermediate frequency changes. It sets the sequencer's gain ratio and phase offset. |

- `prepare` calibrates after it has set the frequencies and uploaded the sequences: the local
  oscillators first, then the sidebands.
- A frequency has changed if this connection did not set it to the same value before, so the first
  `prepare` after connecting calibrates every mixer that is asked for.
- The settings are `out0_lo_freq_cal_type_default` and `out1_lo_freq_cal_type_default` of a module,
  and `auto_sideband_cal` of a sequencer.
- `auto_lo_cal` with a `dc_offset_i` or `dc_offset_q`, `auto_sideband_cal` with an `amp_ratio` or
  `phase_error`, either of them on a baseband module, and two values of `auto_lo_cal` other than
  `off` on one output are `InvalidInput`. `off`, and no value, beside another value on the same
  output leave that value, as in `qblox-scheduler`.
- In Rust, `cluster.calibrate_lo(slot, index)` and `cluster.calibrate_sidebands(slot, sequencer)` calibrate
  at once. The index is that of the output on a QCM_RF, and 1 on a QRM_RF.

### External local oscillators

A baseband module reaches a microwave frequency through an IQ mixer and a local oscillator outside
the cluster. Both are listed in `hardware_description`, and the connectivity wires a channel to
the `if` of the mixer, the `output` of the oscillator to its `lo`, and its `rf` to the ports.

```json
{
  "hardware_description": {
    "cluster0": {"instrument_type": "Cluster", "ref": "internal", "modules": {"2": {"instrument_type": "QCM"}}},
    "lo0": {"instrument_type": "LocalOscillator", "power": 20},
    "iq0": {"instrument_type": "IQMixer"}
  },
  "hardware_options": {"modulation_frequencies": {"q0:mw-q0.01": {"interm_freq": 50e6}}},
  "connectivity": {
    "graph": [
      ["cluster0.module2.complex_output_0", "iq0.if"],
      ["lo0.output", "iq0.lo"],
      ["iq0.rf", "q0:mw"]
    ]
  }
}
```

- The clock frequency is `lo_freq + interm_freq`, as on an RF module: give one and the other
  follows.
- The ports and clocks on one oscillator share its frequency. One of them gives it, and the
  sequencers of the others are modulated at what is left of their clocks.
- qrace-control does not drive the oscillator. What to set it to is compiled under `generic`, beside
  the clusters: `{"lo0.frequency": 5.05e9, "lo0.power": 20}`. Set it with the driver of the
  instrument before the cluster is started.
- `frequency_param` and `power_param` of the oscillator name what is set, in place of `frequency`
  and `power`. A `power` that is not given is not compiled.
- `mixer_corrections` are those of the module's output and sequencer.
- A mixer on an RF module, on no channel or no oscillator, a port on two oscillators, and
  frequencies that do not reach the clock or that two ports give differently are `InvalidInput`.

## Compiled instructions

```text
CompiledInstructions
├─ generic: the settings of the local oscillators outside the clusters, if there are any
└─ clusters[name]: ClusterInstructions
   ├─ repetitions
   ├─ settings: reference_source
   └─ modules[slot]: ModuleInstructions
      ├─ instrument_type: QCM, QRM, QCM_RF, QRM_RF or QTM
      ├─ settings: offsets, input gains, attenuations, local oscillator frequencies
      └─ sequencers[index]: SequencerInstructions
         ├─ settings: port, clock, channel, modulation frequency, mixer corrections, integration length, ...
         ├─ sequence: program, waveforms, weights, acquisitions
         └─ acq_hardware_mapping: where each acquisition label's results are
```

Settings carry `qblox-scheduler`'s names. A setting that is `null` is left as it is on the
instrument. The instructions are serde types: write them as JSON to keep them, or to pass them to
another language. As JSON, the clusters are by name at the top, with `generic` beside them, as in
`qblox-scheduler`; a cluster is not called `generic` when there are such settings.

`acq_hardware_mapping` leads from a schedule's `acq_label` to the sequencer's raw results;
`get_results` follows it for you:

| Field | Meaning |
| --- | --- |
| `acq_label` | The label in the schedule. |
| `protocol` | `SSBIntegrationComplex`, `NumericalSeparatedWeightedIntegration`, `ThresholdedIQIntegration`, `Trace`, `TriggerCount`, `ThresholdedTriggerCount`, `Timetag` or `TimetagTrace`. |
| `qblox_acq_index` | The acquisition on the sequencer. As text, it is the key in what `get_acquisitions` returns. |
| `bin_mode` | `average`: one bin per acquisition, averaged over the repetitions. `append`: one bin per acquisition per repetition. `distribution`, of a `TriggerCountDistribution`: one bin per count of triggers. |
| `qblox_acq_bin` | The bin of the first repetition. |
| `bins_per_repetition` | With `append`, how far apart the bins of successive repetitions are. |
| `count_threshold` | Of a `ThresholdedTriggerCount` only: its `threshold`, and the `condition` a count is 1 on, `greater_than_equal_to` or `less_than`. |

## The program

The program is the one `qblox-scheduler` writes, so some of it is not what the schedule says
line by line:

- A square pulse of 100 ns or more is played as an offset that is set, held and cleared, with
  a 4 ns waveform at its end, so it takes no waveform memory.
- A ramp longer than 2 µs is played in parts of 2 µs by a loop: each part is a ramp from zero on
  an offset that a register steps up, and what is left after the last whole part is a ramp of its
  own, of 4 ns or more: a ramp that leaves 1 to 3 ns is `InvalidInput`. So it takes the waveform memory of two parts at most, and a register for the rest of the
  program.
- A pulse's amplitude is a gain on a waveform scaled to full scale; equal shapes share one.
- A sequencer on a real output is in real mode, `real_mode_enabled`, if something it plays is on
  path Q as `qblox-scheduler` tells it: a `GaussPulse` or a `DRAGPulse` with an amplitude that is
  not zero, a `SquarePulse` or a `NumericalPulse` with an `amplitude` that has an imaginary part,
  or a `VoltageOffset` on path Q. Samples of a `NumericalPulse` that have one do not count.
- Waits longer than 65535 ns are split, and many of them become a loop.
- A bin counter is stepped around each acquisition.
- Pulses that overlap on one port and clock are added to one another, and what they add up to is
  within full scale, as one pulse is: the time they take is cut
  where one of them starts or ends, and each piece is one pulse. A piece in which every pulse is
  square is a square pulse; any other is a waveform of its own, a `SimpleNumericalPulse` in the
  comments. Every pulse of that port and clock is then cut out so, also one that overlaps nothing.

### Loops

A [`LoopOperation`](./timed-schedule.md#loops) is a loop in the program of every sequencer that
does something in it: `move 100,R2`, a label, the first pass, and `loop R2,@label`. A sequencer
that does nothing in it waits for as long.

- Each pass of an acquisition has a bin of its own, so the
  [results](#results) are those of the loop written out: a loop of 100 passes with one acquisition
  is 100 values under its label, for each repetition if they are not averaged.
- While a loop runs, what its port and clock do is in the loop: an operation outside it that is
  during it is `InvalidInput`. Other ports and clocks do what they do meanwhile, in loops of their
  own or not.
- A parameter that is set as a pass ends, such as a phase shift after the last pulse, needs 4 ns
  after it in the pass, or it is `InvalidInput`.
- Acquisitions are 300 ns apart or more, also from the last of a pass to the first of the next.
- A `Trace` in a loop is `InvalidInput`: a module records one trace.
- A [`ConditionalOperation`](#conditional-playback) in a loop plays on a result acquired before
  it in the same pass of that loop, as active reset in every pass does. One on a result acquired
  outside its loop, or in a loop it is not in, is `Unsupported`.

#### Parameters in registers

A [parameter that steps](./timed-schedule.md#parameters-that-step) is kept in registers, set before
the loop and changed at the end of each pass:

| What steps | In each pass |
| --- | --- |
| The amplitude of a pulse | `asr R,16,Rx` for each path, `set_awg_gain Rx,Ry`, `play`, and `add` |
| The amplitude of a long square pulse | the same with `set_awg_offs` |
| A frequency | `set_freq R`, in quarters of a hertz, and `add` |
| A phase shift | `set_ph_delta R`, of a billion steps in a turn, and `add`, wrapped at a turn |
| A delay | `wait R`; a wait that becomes longer than 65535 ns is several `wait`s in a loop |

- A gain is kept as 32 bits of which the upper 16 are the gain, so that each pass has the gain it
  has written out, or one step of 1/32768 from it.
- A frequency step is a whole number of quarters of a hertz, or `InvalidInput`.
- A delay that steps waits 4 ns or more in every pass, after what else takes its time.
- An amplitude or a phase steps over at most 65536 passes.
- A pulse with a stepped amplitude overlaps no other on its port and clock, and is not filtered by
  a [distortion correction](#distortion-corrections). A `RampPulse` longer than 2 µs has no stepped
  amplitude. These are `Unsupported`.
- The [QTM](#the-qtm) has no stepped phase or frequency.

### Marker pulses

A `MarkerPulse` on a port that is wired to a digital output sets the marker for as long as it
lasts, 4 ns or more:

```text
set_mrk 4 # set markers to 4 (marker pulse)
upd_param 1000
set_mrk 0 # set markers to 0 (default, marker pulse)
```

- The port and clock have a sequencer that sets markers and plays nothing: no output of the
  module is connected to it, and it is not modulated, whatever its clock. A pulse, an offset or
  an acquisition on such a port is `InvalidInput`, and so is a `MarkerPulse` on any other but an
  RF output that it switches.
- On an RF module the markers that switch its outputs on stay as they are. On one whose
  [`rf_output_on`](#switching-rf-outputs) is not `true`, a `MarkerPulse` on a port of an output
  switches that output on.
- The marker pulses of a port are one after the other: one that starts while another lasts is
  `InvalidInput`. One may follow another at once, or 4 ns or more later.
- A marker that goes low as the schedule ends does so as the next repetition starts, and stays
  high after the last.

### Counting triggers

A QRM counts the triggers on a real input: the times the input rises above `ttl_acq_threshold`.
`TriggerCount`, `TriggerCountDistribution` and `ThresholdedTriggerCount` compile for a port that
is wired to one real input, on a clock of the schedule or on `digital`, which is not modulated:

```text
acquire_ttl 0,R0,1,996 # Enable TTL acquisition of acq_label:c0, store in bin:R0
acquire_ttl 0,R0,0,4 # Disable TTL acquisition of acq_label:c0, store in bin:R0
add R0,1,R0
```

- The window is open for the count's duration, which is 8 ns or more: its last 4 ns close it.
- The sequencer's settings say which input is counted, `ttl_acq_input_select`, above what,
  `ttl_acq_threshold`, and whether as a distribution, `ttl_acq_auto_bin_incr_en`.
- A `TriggerCount` and a `ThresholdedTriggerCount` have a bin as an integration has, among those
  of the integrations of their port and clock. A count has a window of its own length, and does
  not set the integration length.
- A `TriggerCountDistribution` has an acquisition of 4096 bins for each label, and the sequencer
  steps the bin of every count that is reached. A port and clock counts as a distribution or not:
  both is `InvalidInput`.
- A `ThresholdedTriggerCount` is compared with its threshold when the [results](#results) are
  read. One with a `feedback_trigger_label` is also [played on](#conditional-playback).
- A count on a port that is not wired to one real input is `InvalidInput`.

## The QTM

A QTM sets digital outputs and times the triggers on digital inputs. It has eight channels, each
an output or an input, and no waveforms:

```json
{
  "hardware_description": {
    "cluster0": {"instrument_type": "Cluster", "ref": "internal",
                 "modules": {"5": {"instrument_type": "QTM"}}}
  },
  "hardware_options": {
    "digitization_thresholds": {"qe0:in-digital": {"analog_threshold": 0.5}}
  },
  "connectivity": {
    "graph": [
      ["cluster0.module5.digital_output_0", "qe0:switch"],
      ["cluster0.module5.digital_input_4", "qe0:in"]
    ]
  }
}
```

- A channel is `digital_output_<n>` or `digital_input_<n>`, 0 to 7, and is one of the two. A
  port is wired to one channel, and a channel has one port and clock.
- The sequencer of a port has the number of its channel. It is not modulated, whatever its clock.
- `digitization_thresholds` gives the volts an input rises above to be a trigger,
  `analog_threshold`. A port on a QTM takes it and `latency_corrections`, and no other hardware
  option.

| Operation | On | Compiles to |
| --- | --- | --- |
| `MarkerPulse` | an output | `set_digital 1,1,<fine>` and, when it ends, `set_digital 0,1,<fine>`. |
| `Timestamp` | an input | `set_time_ref`: the moment the time tags with `time_ref: timestamp` are counted from. |
| `Timetag` | an input | A window, and the time of one of its triggers. |
| `TimetagTrace` | an input | A window, and the times of all its triggers. |
| `TriggerCount`, `ThresholdedTriggerCount` | an input | A window, and how many triggers it had. |
| `Trace` | an input | The level of the input each nanosecond. |

```text
set_time_ref
upd_param 100
move 128,R3
nop
acquire_timetags 0,R0,1,R3,996 # Enable timetag acquisition of acq_label:t, store in bin:R0
acquire_timetags 0,R0,0,R3,4 # Disable timetag acquisition of acq_label:t, store in bin:R0
add R0,1,R0
```

- A `fine_start_delay` and a `fine_end_delay` move an edge of a marker pulse or of a window by 0
  to 15.99 ns, in steps of 1/128 ns: the `<fine>` of `set_digital`, and the registers of
  `acquire_timetags`.
- A window lasts 8 ns or more: its last 4 ns close it.
- `time_source` is which trigger of the window is the time tag: `first`, `second` or `last`.
  `time_ref` is what its time is counted from: the `start` or the `end` of the window, its
  `first` trigger, the last `Timestamp`, or with `port` the first trigger on `time_ref_port`.
- The settings of the channel are under `timetag` in the sequencer's settings: `analog_threshold`,
  `time_source`, `time_ref`, `time_ref_channel`, `scope_trace_type`, `trace_acq_duration`, and
  the addresses and thresholds a count is [played on](#conditional-playback) with.
- A `ThresholdedTriggerCount` with a `feedback_trigger_label` sends one trigger when the count is
  on the side of its threshold that its condition names. The sequencers that play on it wait for
  one trigger, where they count those of a QRM.

These are `InvalidInput`:

- A pulse, an offset, a frequency or a phase on a QTM, a `MarkerPulse` on an input, and a
  `Timestamp` or an acquisition on an output.
- A `Timetag`, a `TimetagTrace`, a `Timestamp`, a digital input, a fine delay or
  `digitization_thresholds` on another module.
- An integration and a `TriggerCountDistribution` on a QTM.
- Two edges of marker pulses, or of windows, less than 7 ns apart, unless they are a whole number
  of nanoseconds apart.
- Time tags of one port with two of `time_source`, `time_ref` or `time_ref_port`; a `time_ref` of
  `timestamp` on a port with no `Timestamp`; and a `time_ref_port` that the schedule acquires
  nothing on, or that is on another module.
- A `TimetagTrace` with another acquisition on its port, or under two labels; a `Trace` with
  another acquisition on its port, a second `Trace` included, since a channel has one scope; a
  `TriggerCount` and a `ThresholdedTriggerCount` on one port; and counts of one port with two
  thresholds or conditions.

`prepare` sets up each channel in use: its `out_mode` (`sequencer` for an output, `disabled` for
an input), its threshold, what its time tags are and are counted from, what its scope records, and
whether it sends a trigger. A value the instructions do not give, such as the threshold of an
input with no `digitization_thresholds`, stays as it is on the instrument. `get_io_channel_config(slot, channel)` reads the configuration of a
channel, `update_io_channel_config(slot, channel, changes)` sets some of its values by name, such
as `{"out_mode": "high"}`, and `get_io_channel_scope_data(slot, channel)` reads what its scope
recorded.

## Conditional playback

An acquisition with a `feedback_trigger_label` sends its result to an address of the cluster's
trigger network, and a [`ConditionalOperation`](./timed-schedule.md#operations) with that label is
played by sequencers that count the triggers at that address:

```text
 set_latch_en 1,4                             count triggers
 ...
 latch_rst 4       # reset trigger count      4 ns after the acquisition starts; with the wait after it
 ...
 set_cond 1,1,0,4  # start conditional playback
 play 0,1,20                                  played if a trigger was counted, else 4 ns
 set_cond 1,1,1,4  # else wait
 upd_param 20                                 so that it lasts as long if none was
 set_cond 0,0,0,0  # stop conditional playback
```

- `set_cond` has what to play on: the addresses, as a mask with bit *n* − 1 for address *n*, and
  the operator, 0 to 5 for `or`, `nor`, `and`, `nand`, `xor` and `xnor`. The `set_cond` before the
  wait has the operator that holds when the first does not. A conditional on `q0` and `q1` with
  `and` is `set_cond 1,3,2,4`, and `set_cond 1,3,3,4` for its wait.
- Each label has an address, 1 to 15, in the order the schedule has them. The sequencer that
  acquires has `thresholded_acq_trigger_write_en` and `thresholded_acq_trigger_write_address`;
  each that plays has `thresholded_acq_trigger_read_settings` for the address.
- A conditional is played by the sequencer of every port and clock it has a pulse on, and of every
  port of a clock whose phase or frequency it changes.
- A conditional needs an acquisition with its label before it, and plays on the last one. Each
  sequencer that plays it forgets its count when an acquisition it plays on starts, so a conditional
  on an earlier result than the last one its sequencers play on is `InvalidInput`. Several
  conditionals may play on one result.
- A result is counted 364 ns after its acquisition ends, so one that is not to be played on may be
  counted after the next acquisition has started: that of an earlier acquisition on the port, or of
  the last one of the repetition or the pass before. A sequencer then sets its count back later, once
  such results have been counted and before the one it plays on is. The program's timing stays as it
  is. It is `InvalidInput` if there is no such time, when the sequencer is free for 4 ns and the
  conditional has not started, or if a result would be counted while the conditional is played. A
  result of the last repetition of an earlier run is not reckoned with.
- A conditional on several labels needs each of them so. Its results are acquired at once: a
  sequencer has forgotten the first of two that are acquired one after the other.
- A sequencer that sends results sends that of every acquisition it does: its acquisitions have one
  label, and another acquisition on its port and clock between a result and a conditional on it is
  `InvalidInput`.
- While a conditional lasts, nothing else is on its ports and clocks.
- A conditional lasts at most 65535 ns.
- What a conditional sets last, such as a phase at its very end, takes effect right after it, or at
  the start of the next repetition if it ends the schedule.
- An acquisition in a conditional is acquired on the condition. Its bin is there either way: a
  value that was not acquired is NaN, and an average is over the repetitions that acquired it.
  One with a `feedback_trigger_label` is `Unsupported`. What a conditional acquires on a port and
  clock that sends results is sent too, so no later conditional plays on the result it played on.
- A `ThresholdedTriggerCount` with a `feedback_trigger_label` sends each trigger it counts, and a
  conditional on it plays if they are as many as its `threshold`, or fewer with the condition
  `less_than`. The acquisitions that send under one label have one threshold and condition, or
  are all integrations.

## Results

`get_results` returns an `AcquisitionResult` per acquisition label:

| Field | Meaning |
| --- | --- |
| `protocol` | As in `acq_hardware_mapping`. |
| `bin_mode` | `average`, `append` or, of a `TriggerCountDistribution`, `distribution`. |
| `repetitions` | How many repetitions `values` holds: 1 with `average`. |
| `values` | Repetition by repetition; within one, the label's acquisitions in the order they come in the schedule. |

| Protocol | A value is |
| --- | --- |
| `SSBIntegrationComplex` | A point in the IQ plane: the integrated input divided by the integration length in nanoseconds. A constant full-scale input gives 1. |
| `NumericalSeparatedWeightedIntegration` | A point in the IQ plane: the input integrated against the weights, not divided. |
| `ThresholdedIQIntegration` | 0 or 1. With `average`, the fraction of repetitions that were 1. |
| `Trace` | A point per nanosecond: the raw input, averaged over the repetitions. |
| `TriggerCount` | The triggers that were counted. With `average`, those of all repetitions together. With `distribution`, see below. |
| `ThresholdedTriggerCount` | 0 or 1: whether the count is on the side of its threshold that its condition names. With `average`, of the count of all repetitions together. |
| `Timetag` | Nanoseconds: the time of the window's time tag, counted from its `time_ref`. With `average`, the mean of the repetitions. |
| `TimetagTrace` | A list of nanoseconds for each window: the times of all its triggers. The first is counted from the window's `time_ref`, and the others are as long after it as they came. A window with no trigger has an empty list. |

On a [QTM](#the-qtm) a `Trace` is the level of the input each nanosecond, 0 or 1, as the real part
of a point. It is what the scope of the channel holds when the results are read, and is not
averaged.

In Rust, `values` is `AcquisitionValues::Iq(Vec<Complex64>)`, `::Thresholded(Vec<f64>)`,
`::Counts(Vec<f64>)`, `::Distribution { counts, occurrences }`, `::Times(Vec<f64>)` or
`::TimeTraces(Vec<Vec<f64>>)`; in JSON, a point is `[I, Q]`. A value nothing was acquired for is
NaN, `null` in JSON. `qblox-scheduler` returns -1 for a thresholded value, a count or a time of a
QTM that is missing; qrace-control returns NaN there too. A count that a QRM did not acquire is 0, as
the cluster has it.

The values of a distribution are how many repetitions counted each number of triggers:
`{"counts": [1, 3], "occurrences": [6, 2]}` is 6 repetitions that counted one trigger and 2 that
counted three. A count that no repetition had is left out, and so are the repetitions that
counted none.

The `output` variables of an OpenQASM program are worked out from these, repetition by repetition,
by `compute_outputs`: see [Outputs](./openqasm.md#outputs).

### The bits of a register

`join_bits(&results, "c")` joins the bits of a register of an
[OpenQASM program](./openqasm.md#measured-bits) into one number for each repetition: bit `k` of the number
is what `c[k]` was measured as, so `c[0]` is the lowest bit.

```rust
let results = cluster.get_results(instructions)?;
// bit[2] c; c[0] = measure q[0]; c[1] = measure q[1];
for number in join_bits(&results, "c")? {
    println!("{number:02b}"); // 00, 01, 10 or 11: c[1] then c[0]
}
```

- A bit that is not measured into is 0. One that is measured into several times in a repetition
  has what it was last measured as.
- A bit that is declared alone, `bit c;`, is a register of one bit.
- A register has at most 64 bits that are joined.
- It is `InvalidInput` if the results have no bit of the register, if a bit is not 0 or 1 in
  every repetition (a cluster that measured nothing gives NaN), or if a result of that
  name is not a bit: it is averaged, or measured with another protocol.

Every language has it, such as `qrace.control.qblox.join_bits` in Python, `qblox.JoinBits` in Go and
`qrace_control_qblox_join_bits(results, count, register, &numbers)` in C. All take what `get_results` returned.

## Limits

The compiler refuses what a cluster cannot do, with `InvalidInput`:

- Times and durations are whole nanoseconds, and operations on one sequencer are at least 4 ns
  apart.
- Acquisitions on one sequencer are at least 300 ns apart, and share one integration length.
- A trace is at most 16384 ns, and a module records one trace. On a QTM each channel records
  one, and its length is not checked.
- A module holds 3,000,000 bins: one for each acquisition of each pass of the loops it is in. The
  compiled instructions name each bin, so a loop of many passes that acquires is as many entries.
- A sequencer's waveforms hold at most 16384 samples together.
- A sequencer's program is at most 16384 instructions on a QCM and a QTM, and 12288 on a QRM.
- A module has six sequencers: at most six port and clock pairs. A QTM has eight, one for each
  channel.
- A modulation frequency is at most 500 MHz either way.

## Not supported yet

These fail with `Unsupported`:

- A ramp longer than 2 µs in a `ConditionalOperation`, or with anything else on its port and
  clock while it plays. One that overlaps another pulse is added to it, sample by sample, and
  is not played in parts.
- Optical modulators, QRC and QSM modules, and their hardware options: there is no
  documentation of them to follow.
- [Distortion corrections](#distortion-corrections) by hardware filters or by another function,
  `distortion_correction_latency_compensation`, and `compiler_options.retime_allowed`.
- A pulse in a loop or a conditional with [`crosstalk`](#crosstalk).
- An acquisition with a `feedback_trigger_label` in a `ConditionalOperation`.
- A `ConditionalOperation` on a result acquired in another `LoopOperation` than it is in, or in
  none: it plays on a result of its own loop, or of a loop that is written out.

Some rules are stricter than `qblox-scheduler`'s:

- An acquisition label is used on one port and clock.
- The acquisitions of one port and clock send their results under one `feedback_trigger_label`, and
  none comes between a result and a conditional on it. `qblox-scheduler` compiles both, and the
  cluster then counts results it was not meant to.
- Integration weights are between -1 and 1.
- `output_att` is for a port on an output of an RF module, `mixer_corrections` for one on a
  complex output, and `ttl_acq_threshold` for one on a QRM. On another port they are refused, not
  left unused.
- `auto_lo_cal` with offsets, and `auto_sideband_cal` with an `amp_ratio` or `phase_error`, are
  refused. `qblox-scheduler` warns and leaves the corrections out. It also takes both options on a
  baseband module, where they do nothing.
- A `fine_start_delay` or `fine_end_delay` of a count of triggers or of a `MarkerPulse` is
  refused on a QCM and a QRM, which cannot do it. `qblox-scheduler` leaves it out without saying
  so.
- A hardware option of a port on a [QTM](#the-qtm) other than `digitization_thresholds` and
  `latency_corrections` is refused. `qblox-scheduler` leaves it unused.
- A `Trace` on a port of a QTM is the one acquisition of that port. `qblox-scheduler` fails on a
  second one, or on a `Timetag` beside it, without saying why.
- A count of a QTM is compared with its threshold when the results are read, as a QRM's is.
  `qblox-scheduler` returns what the module kept of the comparison.
- A digital output takes marker pulses only, and they do not overlap. `qblox-scheduler` plays a
  pulse on one as on a real output, and sets the marker low when the first of two marker pulses
  that overlap ends.

Some are looser, or differ:

- The windows of a `TimetagTrace` are matched to their bins by the loop they are in.
  `qblox-scheduler` 1.1.1 takes them in the order of the bins of the acquisition, which is another
  order when a port has several in a repetition.
- An `input_gain` of one number is that of the real input its port is wired to. `qblox-scheduler`
  1.1.1 gives it to the input with the number of the port's output, if it has one.
- A `ConditionalOperation` plays on several results and on what an operator makes of them.
  `qblox-scheduler` plays on one result that is 1.
- A `ConditionalOperation` needs its result on the sequencers that play it only. `qblox-scheduler`
  refuses an acquisition with a label while a result with another label was not played on, so two
  qubits cannot be read out and reset at once there.
- A conditional that only shifts a phase is conditional. `qblox-scheduler` 1.1.1 shifts the phase
  whatever was measured.
- Several conditionals play on one result, a conditional ends with a phase shift, and a qubit is
  measured and played on twice under one `acq_label`, so also in a loop that is written out.
  `qblox-scheduler` 1.1.1 refuses each of the three.
- A conditional that plays nothing, such as one with only an `IdlePulse`, is a wait.
- Every pass of an acquisition in a `LoopOperation` has a bin of its own. `qblox-scheduler` 1.1.1
  averages the passes into one bin. The programs are the same but for that: a loop with no
  acquisition is the program `qblox-scheduler` writes, line by line.
- A pulse keeps its `phase` when it is added to one that overlaps it. `qblox-scheduler` 1.1.1 adds
  it as if it had none.
- A ramp longer than 2 µs has its `phase`. `qblox-scheduler` 1.1.1 fails on one that has a phase.
- A sequencer that plays on an address is set to count one trigger as a result of 1.
  `qblox-scheduler` leaves that to what the cluster starts with, which is the same.

- An external local oscillator's `frequency_param` and `power_param` name what is compiled.
  `qblox-scheduler` 1.1.1 reads them and writes `frequency` and `power` whatever they are. A
  `power` that is not given is left out; `qblox-scheduler` writes it as `null`.
- A port through a mixer whose oscillator no port and clock gives a frequency for is
  `InvalidInput`. `qblox-scheduler` 1.1.1 fails on it with a `KeyError`.

A `lo_freq` for a port of a baseband module that is not wired through an IQ mixer is not used:
such a module has no local oscillator.

Mixers are calibrated in another order: `qblox-scheduler` 1.1.1 calibrates the sidebands before it
sets the frequency of the local oscillator, and qrace-control after it, as a module that calibrates on
its own does.

## How it is checked

`crates/interface/rust/tests/qblox/fixtures` holds schedules with what `qblox-scheduler` compiled them
to, or the fact that it refused them. The tests compare programs line by line, waveforms and
weights sample by sample, and the settings. `tests/reference/qblox_compile_fixtures.py`
regenerates the fixtures; see [Contributing](../../../CONTRIBUTING.md).
