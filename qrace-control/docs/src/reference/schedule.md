# Schedule

A schedule says what to do on which qubit, without times, ports or amplitudes. With a
[device configuration](./device-configuration.md) it compiles to a
[timed schedule](./timed-schedule.md).

Write one yourself, or convert it from an [OpenQASM 3](./openqasm.md) program. It is the JSON below,
and `qrace_control::schedule::Schedule` in Rust. It corresponds to
`qblox-scheduler`'s `TimeableSchedule`, and its operations carry the names and arguments of
`qblox-scheduler`'s.

```json
{
  "name": "superpose and read out q0",
  "repetitions": 1024,
  "operations": [
    {"name": "Reset", "qubits": ["q0"]},
    {"name": "H", "qubits": ["q0"]},
    {"name": "Rz", "theta": 90, "qubit": "q0"},
    {"name": "X90", "qubit": "q0"},
    {"name": "Measure", "qubits": ["q0"], "acq_label": "q0"}
  ]
}
```

| Field | Meaning |
| --- | --- |
| `name` | Free text. Optional. |
| `repetitions` | How many times the whole schedule is run. 1 if left out. |
| `clocks` | The frequency, in hertz, of clocks the device configuration does not have, or has with another frequency. Optional. |
| `operations` | The operations, in the order they are added. Each has a `name`. |

## Compiling

```rust
use qrace_control::schedule::{QuantumDevice, Schedule, compile_to_device};

let schedule = Schedule::from_json(&schedule_text)?;
let device = QuantumDevice::from_json_or_yaml(&device_text)?;
let timed = compile_to_device(&schedule, &device)?;
```

Every language has the same call, such as `qrace.control.compile_to_device` in [Python](./python.md),
`schedule.CompileToDevice` in [Go](./go.md) and `qrace_control_compile_to_device` in the [C ABI](./c-abi.md). `examples/run_schedule` in
each language compiles a schedule of gates and runs it on a cluster when given a device configuration.

A schedule or a device configuration that cannot be used fails with `InvalidInput`, and one that needs
what is not implemented with `Unsupported`. The message names the gate, the qubit and the value. No
number of the timed schedule is infinite: a value too large to compute with is refused.

## Placing an operation

An operation starts when the one added before it ends, and the first one at the start of the schedule.
These fields, on any operation, place it elsewhere:

| Field | Meaning |
| --- | --- |
| `label` | A name other operations refer to. No two operations of a schedule have the same. |
| `ref_op` | The label of the operation this one is placed against. The one added before it if left out. |
| `ref_pt` | The point of that operation: `start`, `center` or `end`. `end` if left out. |
| `ref_pt_new` | The point of this operation: `start`, `center` or `end`. `start` if left out. |
| `rel_time` | Seconds from the one point to the other. May be negative. 0 if left out. |

```json
{"name": "X", "qubit": "q0", "label": "pi"},
{"name": "Measure", "qubits": ["q0"], "ref_op": "pi", "ref_pt": "center", "rel_time": 100e-9}
```

An operation that waits for several others has `timing_constraints`: a list of more places, each
with `ref_schedulable`, `ref_pt`, `ref_pt_new` and `rel_time`, read as `ref_op` and the fields above
are. It starts at the latest of all its places. One without `ref_schedulable` is against the start of
the schedule.

```json
{"name": "X", "qubit": "q0", "label": "a"},
{"name": "X", "qubit": "q1", "label": "b", "ref_op": "a", "ref_pt": "start"},
{"name": "CZ", "qC": "q0", "qT": "q1", "ref_op": "a", "timing_constraints": [{"ref_schedulable": "b"}]}
```

An operation may refer to one added after it. Operations that refer to each other in a circle are
refused. If an operation would start before the schedule does, the whole schedule moves so that it starts
at zero. Times are not rounded to the instrument's grid here: the
[Qblox compiler](./qblox-compiler.md) refuses what does not fit it.

## Gates

Angles are degrees.

| `name` | Fields | What it is |
| --- | --- | --- |
| `Rxy` | `theta`, `phi`, `qubit` | A rotation by `theta` about the axis in the equator at the angle `phi` from x. |
| `Rz` | `theta`, `qubit` | A rotation by `theta` about z. |
| `X`, `Y` | `qubit` | A rotation by 180 degrees about x or y. |
| `X90`, `Y90` | `qubit` | A rotation by 90 degrees about x or y. |
| `Z`, `Z90`, `S`, `SDagger`, `T`, `TDagger` | `qubit` | A rotation about z by 180, 90, 90, -90, 45 and -45 degrees. |
| `H` | `qubits` | A Hadamard on each qubit. |
| `Reset` | `qubits` | Waits for each qubit to relax. |
| `Measure` | `qubits`, [`acq_label`], [`acq_protocol`], [`average_segment_repetitions`], [`feedback_trigger_label`] | Reads each qubit out. |
| `ConditionalReset` | `qubit`, [`acq_label`], [`average_segment_repetitions`] | Reads the qubit out and puts it in its ground state: an `X` [if it came to 1](#conditional-playback). |
| `CZ` | `qC`, `qT` | A controlled Z on the control `qC` and the target `qT`, which have an [edge](./device-configuration.md#edges). |
| `CNOT` | `qC`, `qT` | A controlled X: `H` on `qT`, `CZ`, `H` on `qT`. |

`H`, `Reset` and `Measure` take a list and act on all its qubits at the same time. Two gates added one
after the other run one after the other, also when they are on different qubits.

`theta` of `Rxy` is brought into ]-180, 180] and `phi` into [0, 360[, and both are then rounded to
eight decimals, as `qblox-scheduler` does: an angle within 5e-9 of the open end becomes that end.
`theta` of `Rz` is brought into ]-180, 180] and not rounded.

### Measure

| Field | Meaning |
| --- | --- |
| `acq_label` | The label the result is returned under: text, or a whole number, which is read as text. The device configuration's `measure.acq_label` if left out. |
| `acq_protocol` | `IQIntegration` if left out. Also `SSBIntegrationComplex`, which is the same; `NumericalSeparatedWeightedIntegration`, which integrates against the device configuration's weights; `ThresholdedIQIntegration`; and `Trace`. |
| `average_segment_repetitions` | Whether the repetitions of the schedule are averaged into one value. `true` if left out; if `false`, every repetition is kept. |
| `feedback_trigger_label` | The name the result is sent under, for a [`ConditionalOperation`](#conditional-playback) to play on. With `ThresholdedIQIntegration` only. |

Several `Measure` under one label give one value each, in order of time.

### Values of one gate

`device_overrides` on a gate replaces values of the device configuration for that gate alone:

```json
{"name": "X", "qubit": "q0", "device_overrides": {"amp180": 0.3, "duration": 40e-9}}
```

| Gates | Values |
| --- | --- |
| `Rxy` | `amp180`, `beta`, `duration`, `port`, `clock` |
| `X`, `Y`, `X90`, `Y90`, `H` | those, and `theta`, `phi` |
| `Rz` | `clock` |
| `Z`, `Z90`, `S`, `SDagger`, `T`, `TDagger` | `clock`, `theta` |
| `Reset` | `duration` |
| `Measure` | `pulse_amp`, `pulse_duration`, `acq_delay`, `acq_duration`, `acq_rotation`, `acq_threshold`, `reset_clock_phase`, `port`, `clock` |

`acq_duration` replaces the device configuration's `measure.integration_time`. `theta` and `phi`
replace the angle a named gate stands for: `SDagger` with a `theta` of 30 is a rotation about z by 30
degrees.

## Pulse-level operations

Any operation of a [timed schedule](./timed-schedule.md#operations) may stand next to gates, without
its `time`:

```json
{"name": "SquarePulse", "amplitude": 0.2, "duration": 100e-9, "port": "q0:fl"}
```

Its clock has a frequency in the schedule's `clocks` or in the device configuration. A pulse with no
`clock` is on `cl0.baseband`, which has no frequency.

A schedule has one operation more, which qblox-scheduler does not have:

```json
{"name": "SetClockPhase", "phase": 90, "clock": "q0.01"}
```

It sets the phase of a clock, in degrees, whatever the clock was shifted by before. Compiling for a
device makes it the `ShiftClockPhase` from the phase the clock has by then: the sum of the shifts
before it, those of gates too, since the schedule started or the phase was last reset. One that sets
the phase the clock already has is left out. `set_phase` of a calibration is converted to it.

## What is worked out when compiling

These are extensions of qrace-control, for what is known only once the gates have their pulses. Converting
an OpenQASM program makes them for a [stretch outside a box](./openqasm.md#stretches) and for some
[`get_phase`](./openqasm.md#get_phase), and they can be written by hand. A timed schedule has none.

| Operation | Fields | What it is |
| --- | --- | --- |
| `StretchDelay` | `duration`, [`stretches`] | A wait of `duration` seconds and of each stretch in `stretches`, by name, times its factor. |
| `Synchronize` | | A point where lines meet. It lasts no time and plays nothing. |
| `ReadClockPhase` | `clock`, `reading` | Keeps the phase the clock has by then, from 0 to 360 degrees, under the name `reading`. |
| `ShiftClockPhaseByReadings` | `clock`, `readings`, [`phase_shift`] | Shifts the phase by `phase_shift` degrees and by each reading in `readings`, by name, times its factor. |
| `SetClockPhaseByReadings` | `clock`, `readings`, [`phase`] | The same, as a `SetClockPhase`. |

**Stretches.** A line is what is placed one after another between two `Synchronize`, or between one and
the start or the end of its schedule. It starts as soon as what is before it allows, and ends at the next
`Synchronize`, which is as soon as every line into it allows with nothing waited for a stretch. Every line
with a `StretchDelay` in it ends exactly there, one with no `stretches` too. A stretch has one value in
the whole schedule; those the lines leave open are equal where they are in one line. Lengths that do not
fit, or a negative stretch or delay, are `InvalidInput`; a stretch that is not determined, and delays with
a stretch side by side between two `Synchronize`, are `Unsupported`.

```json
{"operations": [
  {"name": "X", "qubit": "q0"},
  {"name": "Synchronize", "label": "start"},
  {"name": "X", "qubit": "q0", "ref_op": "start"},
  {"name": "X", "qubit": "q0", "label": "last"},
  {"name": "StretchDelay", "duration": 0, "stretches": {"a": 1}, "ref_op": "start"},
  {"name": "X", "qubit": "q1"},
  {"name": "Synchronize", "timing_constraints": [{"ref_schedulable": "last"}]}
]}
```

**Phases.** A reading is taken, and used, in the order of time, and at the same time in the order the
operations are written. A reading is used after it is taken: one that is not there is `InvalidInput`, as
is one of a clock whose phase a `ConditionalOperation` shifted. In a `ConditionalOperation`, and in a loop
the instrument runs, these are `Unsupported`.

## A schedule inside a schedule

```json
{"name": "Schedule", "schedule": {"name": "echo", "operations": [
  {"name": "X90", "qubit": "q0"},
  {"name": "X", "qubit": "q0", "rel_time": 1e-6},
  {"name": "X90", "qubit": "q0", "rel_time": 1e-6}
]}, "label": "echo"}
```

The inner schedule is placed as one operation, as long as its operations take together. Labels are its
own.

An inner schedule may be given a `duration`, in seconds: it is then that long, and it is
`InvalidInput` if its operations take longer. qblox-scheduler has no such field. On the outermost
schedule a `duration` is checked the same way, and nothing waits for the rest of it. A
[`box` with a duration](./openqasm.md#boxes-and-gates-of-a-given-length) is converted to one.

```json
{"name": "Schedule", "schedule": {"name": "padded", "duration": 100e-9, "operations": [
  {"name": "X", "qubit": "q0"}
]}}
```

JSON is read to 128 levels, which is some forty schedules inside each other.

## Loops

A `LoopOperation` is its `body`, any operation, done `repetitions` times, one pass after the other:

```json
{"name": "LoopOperation", "repetitions": 8, "body": {"name": "Schedule", "schedule": {"operations": [
  {"name": "X", "qubit": "q0"},
  {"name": "IdlePulse", "duration": 200e-9}
]}}, "label": "train"}
```

- It is placed as one operation, as long as all its passes take together.
- An inner schedule with `repetitions` is a loop of that schedule. Each pass lasts the `duration`
  the schedule is given, if it is given one. The `repetitions` of the outermost schedule are how
  many times the cluster runs it, and are not written out.
- A loop is written out in the timed schedule, pass after pass, unless it has the `strategy`
  `realtime`. So a measurement in a loop of three passes is three acquisitions under its label, and
  the results have three values for each repetition, in order.
- A timed schedule is at most 1,000,000 operations: a schedule that is more with its loops written
  out is `InvalidInput`. Each sequencer holds far fewer
  [instructions](./qblox-compiler.md#limits).
- `repetitions` of 0 is `InvalidInput`.

### A loop the instrument runs

With `"strategy": "realtime"` a loop is one
[`LoopOperation` of the timed schedule](./timed-schedule.md#loops), which holds its first pass,
and the sequencers of the cluster run it as a loop of their programs: a loop of a thousand passes
is as long a program as one of two.

```json
{"name": "LoopOperation", "repetitions": 1000, "strategy": "realtime", "body": {"name": "X", "qubit": "q0"}}
```

- The times and the results are those of the loop written out: every pass of a measurement has a
  value of its own.
- A [`SteppedOperation`](./timed-schedule.md#parameters-that-step) in its body steps an amplitude,
  a frequency, a phase or a delay from pass to pass.
- `"strategy": "unrolled"` is the loop written out, as is no strategy.
- A loop of one pass is written out. One in a loop that is written out is a loop in each pass of
  that one.
- Such a loop in a `ConditionalOperation`, and a `SetClockPhase` in one, are `Unsupported`. A
  pass that takes no time is `InvalidInput`.
- A `ConditionalOperation` in such a loop plays on a measurement of the same pass: the Qblox
  compiler refuses one on a measurement outside the loop.
- The Qblox compiler has [limits of its own](./qblox-compiler.md#loops) on what is in one.

## Conditional playback

A `ConditionalOperation` is its `body`, any operation, played only if the last measurement with its
`feedback_trigger_label` came to 1. If it came to 0, nothing is played for as long.

It may play on more results, and on something else that they make:

| Field | Meaning |
| --- | --- |
| `other_feedback_trigger_labels` | More labels to play on, each once. None by default. |
| `feedback_trigger_operator` | `or` by default: any of the results is 1. `nor`: none is. `and`: all are. `nand`: not all are. `xor`: the two differ. `xnor`: the two are the same. |

`xor` and `xnor` are on two labels. Neither field is in `qblox-scheduler`, which plays on one result
that is 1.

```json
{"name": "Measure", "qubits": ["q0"], "acq_protocol": "ThresholdedIQIntegration",
 "feedback_trigger_label": "q0"},
{"name": "ConditionalOperation", "feedback_trigger_label": "q0", "rel_time": 364e-9,
 "body": {"name": "X", "qubit": "q0"}}
```

- It lasts 4 ns longer than its body: the sequencer needs them to end the condition. The constant
  is `HARDWARE_BUFFER_TIME`.
- A cluster takes 364 ns from the end of an acquisition to send its result to every module, so
  place a conditional that long after its measurement, as the `rel_time` above does. The constant
  is `TRIGGER_DELAY`. Nothing checks it: a conditional that starts sooner plays on no result.
- `ConditionalReset` is the two operations above, with the `acq_label` it is given. The label it
  sends its result under is the name of the qubit.
- A `ShiftClockPhase` in a body, and so an `Rz`, shifts the phase only if the body is played. After
  such a conditional the phase of that clock is not known, so a `SetClockPhase` of it is
  `InvalidInput` until a `ResetClockPhase`. A `SetClockPhase` in a body is `Unsupported`.
- A conditional in a conditional is `Unsupported`. [A program](./openqasm.md#an-if-on-what-is-measured)
  with an `if` in another is converted to conditionals one after another.
- [What a cluster can play on a result](./qblox-compiler.md#conditional-playback) has limits of its
  own.

## As late as possible

With `scheduling_strategy: alap` in the [device configuration](./device-configuration.md), each
operation goes as late as what is placed after it allows. A schedule is read one of two ways, each
schedule inside it on its own.

### In order

A schedule in which an operation is placed against one before it, by `ref_op` or
`timing_constraints`, is in order, as [a converted program](./openqasm.md#what-is-done-when) is.
Each placement then says what an operation follows, and by at least its `rel_time`. The schedule is
timed as soon as possible, and each operation is then moved as late as those placed after it allow.
One that nothing is placed after ends with the schedule, which is as long as it is as soon as
possible.

So a gate ends where the next on any of its qubits starts, and each qubit's last gate ends with the
circuit, as in qiskit's ALAP scheduling:

```qasm
rx(pi) $2;
reset $0;
c[0] = measure $0;
c[2] = measure $2;
```

The `rx` is done right before the measurement of qubit 2, which ends with that of qubit 0, and not at
the start, beside the 200 µs reset in which it would decay.

- A placement that names its own point, `ref_pt_new`, is kept: the two operations stay where they
  are against each other as soon as possible, and move as one. One against the start of the
  schedule then does not move.
- A placement against the start of the first operation, which starts the schedule, is one against
  the start of the schedule. It does not hold the first operation back.
- A gap that a `rel_time` asks for is a gap of at least that much. A `delay`, which is an operation,
  keeps its length.
- What a gate is made of, and a loop, is placed as it always is.

### Against the next

Otherwise operations are placed as qblox-scheduler places them: an operation ends when the one added
after it starts, and the last one at the end of the schedule. What is left out of a place then means
the other end:

| Field | If left out |
| --- | --- |
| `ref_op` | The operation added after this one. |
| `ref_pt` | `start`. |
| `ref_pt_new` | `end`. |

`rel_time` is still from the point of the other operation to the point of this one, so a gap before
the next operation is a negative `rel_time`:

```json
{"name": "X", "qubit": "q0", "rel_time": -20e-9},
{"name": "Measure", "qubits": ["q0"]}
```

- Operations that follow one another without a gap are where they are as soon as possible. The two
  strategies differ where a schedule has operations on several qubits, or a given `duration`: its
  operations then end with it.
- An operation is placed in one place: `timing_constraints` is `Unsupported`.
- A schedule that places an operation against one before it and another against one after it is
  `Unsupported`: which of the two an operation with no `ref_op` is placed against cannot be told.
- What a gate is made of, such as the pulse and the acquisition of a `Measure`, is placed as it
  always is.

## What a converted program adds

A schedule that is converted from an OpenQASM program also says what came from where in it. The compiler does not need it.

### Acquisitions of a program

A schedule converted for a device whose [`program_rules`](./device-configuration.md#program-rules)
number the acquisitions has `acquisitions`: for each, its `label` and the `bit` of the program it is
for, or null.

### Calibrations of a program

A schedule converted for a device with `program_rules` also has `calibration_blocks`: for each
`cal`, and each use of a `defcal`, in the order of the program, the `gate` and `qubits` of the
`defcal`, the `duration` its longest frame takes and the `frames` it names, those that it only waits on
among them. Each frame plays, waits (`delay`) and
captures one thing after the other, and a `barrier` makes the frames it names, or all, meet. The
times are as the program writes them, before any grid, and a change of phase or frequency takes
none. A loop that the instrument runs has its calibrations once; under numbered acquisitions every
loop is written out, and has them pass by pass. In Python, `Schedule.calibration_blocks`.

### Bits of a program that are assigned

A converted schedule also says which bits the program gives a value other than by measuring into
them, as its operations and acquisitions do not: `assigned_bits`, those assigned to (`c = 1;`,
`c ^= 1;`, `c = d;`, and what a subroutine returns that it did not measure), and
`initialized_bits`, those declared with such a value (`bit c = 1;`). Each is a bit's label, `c`
or `c[1]`, with aliases resolved, listed once, in the order first given. A statement that is not
converted, as one after `end` or in a branch a constant leaves out, gives none. In Python,
`Schedule.assigned_bits` and `Schedule.initialized_bits`.

## Differences from qblox-scheduler

Timed schedules equal those of `qblox-scheduler` 1.1.1 to the last bit, except that:

- `T` is a rotation by 45 degrees. `qblox-scheduler` 1.1.1 compiles it as `Z`.
- A `device_overrides` value the gate does not have is refused. `qblox-scheduler` ignores it.
- `Measure` has no `coords`, and its `device_overrides` cannot give weights. A
  `feedback_trigger_label` with a protocol other than `ThresholdedIQIntegration` is refused;
  `qblox-scheduler` ignores it.
- The protocols `IQIntegrationMixed`, `ThresholdedIQIntegrationMixed` and `LongTimeTrace` of a
  `Measure` are `Unsupported`. As in `qblox-scheduler`, a `Measure` is not done with a protocol that
  counts triggers or records their times: those are
  [operations of their own](./timed-schedule.md#operations).
- `DualThresholdedTriggerCount` is not implemented.
- `CNOT` is compiled, as `H`, `CZ`, `H`. The edge of `qblox-scheduler` has no `CNOT` and refuses it.
- The first place of an operation is `ref_op` and the fields beside it; `qblox-scheduler` keeps all in
  `timing_constraints`.
- A qubit named twice in one gate is refused.
- As late as possible, a schedule [in order](#in-order), which places an operation against one before
  it, is compiled. `qblox-scheduler` 1.1.1 refuses it, as a circular reference, or for its
  `timing_constraints`.
- As late as possible, operations on more than one port are compiled: gates on two qubits, or a
  gate and a `Measure` of one. `qblox-scheduler` 1.1.1 refuses them there, as a circular reference,
  so those times have no reference to compare with. It compiles a `Measure` on its own, with the
  acquisition at the end of the pulse; here the acquisition is where it always is.
- A loop has no `domain`, and one with no `strategy` is written out: in `qblox-scheduler` the
  instrument runs it unless it is said to be `unrolled`. An inner schedule with `repetitions` is a
  loop; in `qblox-scheduler` 1.1.1 it is played once and lasts as long as all of them.
- Every pass of an acquisition in a loop that the instrument runs has a value of its own, as in
  one that is written out. `qblox-scheduler` 1.1.1 averages the passes into one.
- A `ConditionalOperation` has no `hardware_buffer_time`: it is always 4 ns. One in another is
  refused here; in `qblox-scheduler` it is its Qblox compiler that refuses it.
- A `ConditionalOperation` has `other_feedback_trigger_labels` and a `feedback_trigger_operator`,
  which `qblox-scheduler` does not.
- A `SetClockPhase` in a conditional, and one after a conditional that shifts the phase of its
  clock, are refused. `qblox-scheduler` has no `SetClockPhase`.
