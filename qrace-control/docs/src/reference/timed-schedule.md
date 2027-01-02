# Timed schedule

A timed schedule says what to play and acquire, on which port and clock, and when. It names no
instrument: the [Qblox compiler](./qblox-compiler.md) turns it into instructions for a cluster.

Write one by hand, or compile it from a [schedule](./schedule.md) of gates and a
[device configuration](./device-configuration.md).

It is the JSON below, and `qrace_control::schedule::TimedSchedule` in Rust. Operations carry the names
and fields of `qblox-scheduler`'s operations.

```json
{
  "name": "excite and read out q0",
  "repetitions": 1024,
  "clocks": {"q0.01": 5.1e9, "q0.ro": 7.2e9},
  "operations": [
    {"time": 0, "name": "IdlePulse", "duration": 200e-6},
    {"time": 200e-6, "name": "DRAGPulse", "amplitude": 0.25, "beta": 2e-10, "duration": 20e-9,
     "port": "q0:mw", "clock": "q0.01"},
    {"time": 200.02e-6, "name": "SquarePulse", "amplitude": 0.1, "duration": 1e-6,
     "port": "q0:res", "clock": "q0.ro"},
    {"time": 200.12e-6, "name": "IQIntegration", "duration": 1e-6, "acq_label": "q0",
     "port": "q0:res", "clock": "q0.ro"}
  ]
}
```

| Field | Meaning |
| --- | --- |
| `name` | Free text. Optional. |
| `repetitions` | How many times the whole schedule is run. 1 if left out. |
| `clocks` | The frequency, in hertz, of each clock an operation is on. |
| `operations` | The operations. Each has a `time`, in seconds from the start of a repetition, and a `name`. |

One repetition lasts until the end of its last operation.

## Units

Times and durations are seconds, frequencies hertz, phases degrees. An amplitude is a fraction of
the output's full scale, between -1 and 1. A complex number is written `[real, imaginary]`; a real
number is accepted in its place. Each part of a complex amplitude is between -1 and 1. The
amplitudes marked complex below take one; any other amplitude is a real number.

## Operations

Fields in brackets may be left out.

| `name` | Fields | What it is |
| --- | --- | --- |
| `IdlePulse` | `duration` | Nothing, for a while. |
| `SquarePulse` | `amplitude` (complex), `duration`, `port`, [`clock`], [`phase`] | A constant level. |
| `DRAGPulse` | `amplitude`, `beta`, `duration`, `port`, `clock`, [`sigma`], [`phase`] | A Gaussian, with its derivative times `beta` on the other quadrature. `sigma` is an eighth of the duration unless given. |
| `GaussPulse` | `amplitude`, `duration`, `port`, [`clock`], [`sigma`], [`phase`] | A Gaussian. |
| `RampPulse` | `amplitude`, `duration`, `port`, [`clock`], [`phase`] | A line from zero to the amplitude. |
| `SoftSquarePulse` | `amplitude`, `duration`, `port`, [`clock`], [`phase`] | A square with Hann-shaped edges. |
| `NumericalPulse` | `samples` (complex list), `t_samples`, `port`, [`clock`], [`amplitude`], [`interpolation`], [`phase`] | Samples of your own, at the times `t_samples`, interpolated onto the instrument's time grid. |
| `VoltageOffset` | `offset_path_I`, `offset_path_Q`, `port`, [`clock`] | Sets a constant level, which holds until it is set again. |
| `MarkerPulse` | `duration`, `port`, [`clock`], [`fine_start_delay`], [`fine_end_delay`] | Holds a digital output high. |
| `ShiftClockPhase` | `phase_shift`, `clock` | Shifts the phase of a clock. |
| `ResetClockPhase` | `clock` | Sets the phase of a clock to zero. |
| `SetClockFrequency` | `clock`, [`frequency`] | Changes the frequency of a clock; `null`, or none, returns it to its own. |
| `IQIntegration` | `port`, `clock`, `acq_label`, [`duration`], [`weights_a`], [`weights_b`], [`average_segment_repetitions`] | Integrates the input, against weights if given. It needs a `duration`, or weights. |
| `ThresholdedIQIntegration` | `port`, `clock`, `duration`, `acq_label`, [`acq_rotation`], [`acq_threshold`], [`average_segment_repetitions`], [`feedback_trigger_label`] | Integrates the input, rotates the result and compares it with a threshold. |
| `Trace` | `duration`, `port`, `clock`, `acq_label` | Records the raw input. |
| `TriggerCount` | `port`, `clock`, `duration`, `acq_label`, [`average_segment_repetitions`], [`fine_start_delay`], [`fine_end_delay`] | Counts the triggers on an input. |
| `TriggerCountDistribution` | `port`, `clock`, `duration`, `acq_label`, [`fine_start_delay`], [`fine_end_delay`] | Counts the triggers on an input, and keeps how many repetitions had each count. |
| `ThresholdedTriggerCount` | `port`, `clock`, `duration`, `threshold`, `acq_label`, [`feedback_trigger_condition`], [`feedback_trigger_label`], [`average_segment_repetitions`] | Counts the triggers and compares the count with `threshold`: 1 if it is `greater_than_equal_to` it, or `less_than` it if the condition says so. |
| `Timestamp` | `port`, [`clock`] | Marks the moment the time tags of its port with `time_ref: timestamp` are counted from. It lasts no time. |
| `Timetag` | `duration`, `port`, `acq_label`, [`clock`], [`time_source`], [`time_ref`], [`time_ref_port`], [`average_segment_repetitions`], [`fine_start_delay`], [`fine_end_delay`] | Records the time of one trigger: the `first`, `second` or `last` of the window. |
| `TimetagTrace` | `duration`, `port`, `acq_label`, [`clock`], [`time_ref`], [`time_ref_port`], [`fine_start_delay`], [`fine_end_delay`] | Records the times of all the triggers of the window. |
| `ConditionalOperation` | `feedback_trigger_label`, `duration`, `operations`, [`other_feedback_trigger_labels`], [`feedback_trigger_operator`] | Plays its `operations` only if the last acquisition with its `feedback_trigger_label` came to 1, or on what its operator makes of the last with each of its labels. |
| `LoopOperation` | `repetitions`, `pass_duration`, `operations` | Does its `operations` `repetitions` times, one pass every `pass_duration`. |

- A `clock` left out is `cl0.baseband`: a signal with no carrier.
- A timed schedule has no `SetClockPhase`: compiling for a device makes each the `ShiftClockPhase`
  it comes to. It has none of the operations that are
  [worked out when compiling](./schedule.md#what-is-worked-out-when-compiling).
- `acq_label` names an acquisition's results. Acquisitions that share a label are numbered in the
  order they come.
- `average_segment_repetitions` is true unless given: the repetitions are averaged into one
  value. If false, each repetition keeps its own.
- `weights_a` and `weights_b` are real numbers between -1 and 1 for the two paths, spread evenly
  over the duration: one per nanosecond if there is no duration. Give both or neither.
- `interpolation` is `linear` (the default), `slinear`, `nearest`, `zero`, `quadratic` or `cubic`, as
  `scipy.interpolate.interp1d` means them; `quadratic` takes 3 samples or more and `cubic` 4.
- The `clock` of a `MarkerPulse`, a `Timestamp`, a `Timetag` and a `TimetagTrace` is `digital`
  unless given: a channel that is not modulated. It needs no frequency.
- A `Timestamp`, a `Timetag` and a `TimetagTrace` compile for a
  [QTM](./qblox-compiler.md#the-qtm) only, and so does a fine delay that is not zero.
- `time_ref` is what a time is counted from: `start` unless given, `end`, `first` (the first trigger
  of the window), `timestamp`, or `port`, the first trigger on `time_ref_port`, which is then
  needed and otherwise refused.
- `fine_start_delay` and `fine_end_delay` move the start and the end of the window, or of a
  `MarkerPulse`, by seconds finer than a nanosecond. They are zero or more.

The five acquisitions that count triggers and record their times are compiled for a device, which
leaves them as they are. A QRM [counts triggers](./qblox-compiler.md#counting-triggers), and a
[QTM](./qblox-compiler.md#the-qtm) counts them and records their times.

A `ConditionalOperation` holds the operations it plays, each with its `time` from the start of the
schedule, as every other has:

```json
{"time": 1.464e-6, "name": "ConditionalOperation", "feedback_trigger_label": "q0", "duration": 24e-9,
 "operations": [
   {"time": 1.464e-6, "name": "DRAGPulse", "amplitude": 0.2, "beta": 1e-10, "duration": 20e-9,
    "port": "q0:mw", "clock": "q0.01"}
 ]}
```

- Its `duration` has the 4 ns the sequencer needs at its end: what it plays is within it but for
  those.
- An acquisition with a `feedback_trigger_label` sends its result under that name.
- It has a label and at least one operation, or it is `InvalidInput`. A conditional in a conditional
  is `Unsupported`.
- Its `other_feedback_trigger_labels` and `feedback_trigger_operator` are those of
  [a schedule](./schedule.md#conditional-playback). A label that is there twice or is empty, and
  `xor` or `xnor` on other than two labels, are `InvalidInput`.
- In a [schedule](./schedule.md#conditional-playback), which has no times, it has a `body` instead.

In Rust, `qblox::get_pulse_samples` gives the samples that a pulse plays, one each nanosecond: for its largest amplitude, or
its energy.

### Loops

A `LoopOperation` is a loop that the instrument runs. It holds the operations of its first pass,
each with its `time` from the start of the schedule, and is done `repetitions` times, a pass every
`pass_duration`:

```json
{"time": 1e-6, "name": "LoopOperation", "repetitions": 100, "pass_duration": 200e-9,
 "operations": [
   {"time": 1e-6, "name": "SquarePulse", "amplitude": 0.25, "duration": 20e-9, "port": "q0:mw", "clock": "q0.01"},
   {"time": 1.04e-6, "name": "ShiftClockPhase", "phase_shift": 30, "clock": "q0.01"}
 ]}
```

- It lasts `repetitions` times `pass_duration`: the next operation of this one is at 21 µs or
  later.
- What it holds starts and ends within its first pass, or it is `InvalidInput`, as are no
  repetitions, no operations and a `pass_duration` shorter than a nanosecond.
- A loop may hold loops and `ConditionalOperation`s. A loop in a `ConditionalOperation` is
  `Unsupported`.
- An acquisition in it has a value for every pass, in the order they are done.
- A loop of a [schedule](./schedule.md#loops) has a `body` instead, and is this operation only with
  the strategy `realtime`: any other is written out as the operations of its passes.

#### Parameters that step

A `SteppedOperation` in a `LoopOperation` is its `operation` with one parameter that is `step` more
in each pass than in the one before. The `operation` has the value of the first pass:

```json
{"time": 1e-6, "name": "SteppedOperation", "step": 0.01,
 "operation": {"name": "SquarePulse", "amplitude": 0.0, "duration": 20e-9, "port": "q0:mw", "clock": "q0.01"}}
```

| `operation` | What steps | `step` is in |
| --- | --- | --- |
| `SquarePulse` of a real amplitude, `DRAGPulse`, `GaussPulse`, `SoftSquarePulse`, `RampPulse` | `amplitude` | full scale |
| `SetClockFrequency` with a `frequency` | `frequency` | Hz |
| `ShiftClockPhase` | `phase_shift` | degrees |
| `IdlePulse` | `duration` | seconds |

- It is one of the operations of the loop itself, not of a loop or a conditional inside it.
  Anywhere else it is `InvalidInput`, as are another `operation`, an amplitude that leaves -1 to 1
  and a duration that becomes negative.
- A delay that steps stretches its pass: what starts as it ends or later starts as much later, and
  the loop lasts what its passes take together. Nothing else of the loop is during it.
- The times in the loop are those of its first pass.
- A loop with the strategy `unrolled` writes out the values of each pass.

## What is checked

`TimedSchedule::from_json`, and compiling, fail with `InvalidInput` unless every time and duration
is a number that is not negative, there is at least one repetition, and every clock an operation
is on has a frequency. `cl0.baseband` needs none.
