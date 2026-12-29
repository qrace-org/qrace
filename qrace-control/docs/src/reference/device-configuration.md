# Device configuration

A device configuration says what a gate is on each qubit: the amplitude and length of its pulses, the
ports they go to and the frequencies of the clocks they are on. It is what calibration produces;
qrace-control reads it.

It is the file `qblox-scheduler` writes for a `QuantumDevice`, as JSON or YAML, and
`qrace_control::schedule::QuantumDevice` in Rust.

```json
{
  "name": "one_transmon",
  "elements": {
    "q0": {
      "element_type": "BasicTransmonElement",
      "reset": {"duration": 200e-6},
      "rxy": {"amp180": 0.25, "beta": 2e-10, "duration": 20e-9},
      "measure": {"pulse_amp": 0.1, "pulse_duration": 1e-6, "acq_delay": 100e-9,
                  "integration_time": 1e-6, "acq_label": 0},
      "ports": {"microwave": "q0:mw", "flux": "q0:fl", "readout": "q0:res"},
      "clock_freqs": {"f01": 5.1e9, "readout": 7.2e9}
    }
  }
}
```

```rust
use qrace_control::schedule::QuantumDevice;

let device = QuantumDevice::from_json_or_yaml(&text)?;  // or from_json, from_yaml
```

| Field | Meaning |
| --- | --- |
| `name` | Free text. Optional. |
| `elements` | The qubits, by name. Each has an `element_type`, which is `BasicTransmonElement`. |
| `edges` | The couplings between two qubits, by name. Each has an `edge_type`, which is `CompositeSquareEdge`. See [Edges](#edges). |
| `scheduling_strategy` | `asap`, as soon as possible, if left out; or `alap`, [as late as possible](./schedule.md#as-late-as-possible). |
| `hardware_config` | A hardware configuration, when the file carries one. Kept as it is; pass a [hardware configuration](./qblox-compiler.md#hardware-configuration) to the Qblox compiler yourself. |
| `cfg_sched_repetitions`, `keep_original_schedule` | Read so that a file that has them is not refused. A schedule has its own repetitions. |

A file as `qblox-scheduler` writes it is read as it is:

- A value that is not set is `NaN`, which is not JSON, in a JSON file and `.nan` in a YAML file. Both
  are read as not set, and so is `null`, for a number and for weights.
- Every group repeats its `name`. It is ignored, except that an element's must be the name it is under.
- A YAML file names Python classes in tags, such as `!BasicTransmonElement`. The tag of an element is
  its `element_type`; other tags are ignored.
- Weights are a list of numbers, or a numpy array as it is written: `{"data": ..., "shape": [n],
  "dtype": "float64"}`, where `data` is base64 in JSON and a list in YAML.

A file of `quantify-scheduler`, which has `deserialization_type` in it, is `Unsupported`:
convert it with `qblox-scheduler migrate-configs`.

## The transmon element

| Value | Unit | Used by | Meaning |
| --- | --- | --- | --- |
| `reset.duration` | s | `Reset` | How long to wait for the qubit to relax. |
| `rxy.amp180` | | rotations about x and y, `H` | The amplitude of a rotation by 180 degrees. |
| `rxy.beta` | | the same | The DRAG coefficient. |
| `rxy.duration` | s | the same | The length of the pulse. |
| `rxy.samples` | | the same | The waveform of a rotation by 180 degrees, a `[real, imag]` pair per nanosecond, played instead of a DRAG pulse; `amp180`, `beta` and `duration` are then not used. A qrace-control extension. |
| `rz.phase_direction` | | `Rz` and the gates made of it | `ahead`, which it is if left out, or `behind`: which way a positive shift of the `<element>.01` clock moves the carrier. `behind` negates the shift. An extension. |
| `rz.duration` | s | the same | How long the drive is held for each shift of its phase. 0 if left out; if not, an angle is not wrapped to one turn. An extension. |
| `measure.pulse_type` | | `Measure` | `SquarePulse`, which it is if left out. Anything else is `Unsupported`. |
| `measure.pulse_amp` | | `Measure` | The amplitude of the readout pulse. |
| `measure.pulse_duration` | s | `Measure` | The length of the readout pulse. |
| `measure.acq_delay` | s | `Measure` | From the start of the pulse to the start of the acquisition. May be negative. |
| `measure.integration_time` | s | `Measure` | How long the acquisition lasts. |
| `measure.acq_label` | | `Measure` | The label of a result when the `Measure` has none. `0` if left out. |
| `measure.reset_clock_phase` | | `Measure` | Whether the phase of the readout clock is reset before the pulse. `true` if left out. |
| `measure.acq_weights_a`, `measure.acq_weights_b` | | `Measure` with weights | The weights, a sample per nanosecond. None if left out. |
| `measure.acq_rotation` | degrees | thresholded `Measure` | 0 if left out. |
| `measure.acq_threshold` | | thresholded `Measure` | 0 if left out. |
| `measure.acq_weight_type` | | | Read; not used. |
| `ports.microwave` | | rotations about x and y, `H` | `<element>:mw` if left out. |
| `ports.flux` | | `CZ`, `CNOT` | `<element>:fl` if left out. |
| `ports.readout` | | `Measure` | `<element>:res` if left out. |
| `clock_freqs.f01` | Hz | every gate but `Reset` and `Measure` | The frequency of the clock `<element>.01`. |
| `clock_freqs.f12` | Hz | | The frequency of the clock `<element>.12`. |
| `clock_freqs.readout` | Hz | `Measure` | The frequency of the clock `<element>.ro`. |

**A number that sets what is played has no default.** Amplitudes, durations, the delay and the
frequencies may be left out of the file, and a schedule that does not need them compiles: an element
with its `element_type` and `reset.duration` is enough for a `Reset`. A gate that needs one that is
not set is refused, with a message that names it:

```text
invalid input: Y90 on 'q0' needs 'rxy.amp180', which the device configuration does not set
```

## What a gate becomes

| Gate | Operations of the [timed schedule](./timed-schedule.md#operations) |
| --- | --- |
| `Rxy(theta, phi)` | A `DRAGPulse` on `ports.microwave` and `<element>.01`, of `rxy.duration`, with `amplitude` `rxy.amp180 * theta / 180`, `beta` `rxy.beta` and `phase` `phi`. |
| `X`, `Y`, `X90`, `Y90` | `Rxy(180, 0)`, `Rxy(180, 90)`, `Rxy(90, 0)`, `Rxy(90, 90)`. |
| `Rz(theta)` | A `ShiftClockPhase` of `<element>.01` by `-theta`. It takes no time. |
| `Z`, `Z90`, `S`, `SDagger`, `T`, `TDagger` | `Rz` of 180, 90, 90, -90, 45, -45. |
| `H` | `Z`, then `Y90` at the same instant. |
| `Reset` | An `IdlePulse` of `reset.duration`. |
| `Measure` | A `ResetClockPhase` of `<element>.ro` if `measure.reset_clock_phase`; at the same instant a `SquarePulse` on `ports.readout` and `<element>.ro`, of `measure.pulse_amp` and `measure.pulse_duration`; and `measure.acq_delay` after the start of the pulse, the acquisition, of `measure.integration_time`. |

A `Measure` lasts until the later of the end of its pulse and the end of its acquisition. The
acquisition is an `IQIntegration`, with the device's weights for the protocol
`NumericalSeparatedWeightedIntegration`; a `ThresholdedIQIntegration` with `measure.acq_rotation` and
`measure.acq_threshold`; or a `Trace`.

## Edges

An edge joins a parent and a child element, and is what `CZ` and `CNOT` on the two are compiled with,
whichever of them is the control. An edge from the control to the target is used before one from the
target to the control. Of several edges from the same parent to the same child, the one named
`<parent>_<child>` is used, as in `qblox-scheduler`; if none has that name, the gate is refused.

```json
"edges": {
  "q0_q1": {
    "edge_type": "CompositeSquareEdge",
    "name": "q0_q1",
    "parent_element_name": "q0",
    "child_element_name": "q1",
    "cz": {"square_amp": 0.1, "square_duration": 40e-9,
           "parent_phase_correction": 10, "child_phase_correction": 11}
  }
}
```

| Field | Meaning |
| --- | --- |
| `name` | The key of the edge. |
| `parent_element_name`, `child_element_name` | Two elements of the device, not the same one. The flux pulse is on the parent's. |
| `cz.square_amp`, `cz.square_duration` | The amplitude and the length, in seconds, of the flux pulse. Needed by a `CZ`. |
| `cz.parent_phase_correction`, `cz.child_phase_correction` | Degrees each qubit's clock is shifted by. 0 if left out. |
| `cz.flux_pulse` | An extension, instead of `square_amp` and `square_duration`: `samples`, a `[real, imag]` pair per nanosecond; `wait_time`, seconds of idling before and after them; and `port` and `clock`, `<parent>:fl` and `cl0.baseband` if left out. The phase corrections follow the second wait, one after the other, each taking its element's `rz.duration` and following its `phase_direction`. |

| Gate | Operations of the [timed schedule](./timed-schedule.md#operations) |
| --- | --- |
| `CZ` | A `SquarePulse` on the parent's `ports.flux`, or `<parent>:fl` if it has none, and the clock `cl0.baseband`, of `cz.square_amp` and `cz.square_duration`; and at its start a `ShiftClockPhase` of `<parent>.01` by `cz.parent_phase_correction` and of `<child>.01` by `cz.child_phase_correction`. |
| `CNOT` | `H` on the target, the `CZ`, `H` on the target. |

`device_overrides` of a `CZ` or a `CNOT` may give `square_amp`, `square_duration`, `square_port`,
`square_clock`, `virt_z_parent_qubit_phase`, `virt_z_parent_qubit_clock`, `virt_z_child_qubit_phase`
and `virt_z_child_qubit_clock`.

A flux line is wired as a [real output](./qblox-compiler.md#hardware-configuration) of a baseband
module, and its bias is set on an [SPI rack](./spi-rack.md).

## Program rules

`program_rules`, a qrace-control extension beside `elements` and `edges`, says how a program of
[OpenQASM](./openqasm.md) is converted for the device. It is used when a conversion is given the
device (`ConversionOptions::device`, `convert_to_schedule(..., device=device)` in Python). Each
field has a default that changes nothing.

| Field | Meaning |
| --- | --- |
| `qubits` | The element that qubit `i` of a program is, declared or written `$i`. A program may then use both ways. A qubit the list does not reach is refused. |
| `shot_start_delay` | Seconds every qubit and frame waits at the start of each repetition. |
| `shot_end_delay` | Seconds every qubit and frame waits after the last statement of each repetition. |
| `frame_grid` | Seconds that what is done on a published frame ends on: a play is followed by a wait to the next point, and a delay is rounded up. |
| `capture_holds_frame` | Whether a capture on a published frame holds the frame until it ends; else the frame is free for the next operation as soon as the capture starts. |
| `scalar_index` | Whether a qubit or bit that is not in a register may be indexed as a register of one is: with `qubit q;`, `q[0]` and `q[-1]` are `q`, as `c[0]` is `c` after `bit c;`. Any other index is refused. |
| `delay_grid` | Seconds a `delay` on qubits is rounded to: to the nearest point, of two the even one. One that rounds to 0 is left out. |
| `gates` | `built_in`, the default, or `cz_and_rotations`: every gate becomes `Rxy`, `Rz` and `CZ`. The gates of `stdgates.inc` are decomposed as `qelib1.inc` of OpenQASM 2 does it, `h` is `rz(pi); ry(pi/2)`, `cx` is a `CZ` between two `h` on the target, `swap` three `cx`, and a rotation by a whole turn is kept. The body of a definition or a modifier is converted gate by gate. |
| `measurements` | `per_statement`, the default, or `runs`: the measurements of consecutive statements start together, up to one into a bit that the run already measures into. |
| `acquisitions` | `per_bit`, the default, or `numbered`: each acquisition is integrated and not discriminated, under `m[0]`, `m[1]` for measurements and `p[0]`, `p[1]` for captures, and the schedule's `acquisitions` says which bit each is for. Loops are written out. A branch on such a result is refused, and `output` values are not worked out from them. |
| `waveforms` | `cluster`, the default: functions such as `gaussian` are sampled as a cluster plays them. `openpulse`: at the middle of each nanosecond, from their definitions as written. |
| `frames` | Frames a program's calibrations play on without declaring them, by name: `port`, `clock`, `frequency` (Hz, set again at the start of a repetition if a program changes it), `elements` the frame is of, and `negates_phase`, which negates what a program gives `shift_phase` and `set_phase`. A device that has any refuses a program that declares ports or frames. A calibration holds the elements of the frames it plays on until it ends, and a `cal` that plays on none is a barrier on everything. A gate keeps the frames of its clocks, and of its coupler, busy, so that a `barrier` on one waits for it. |
| `frame_update_duration` | Seconds a published frame is held for each change of its phase or frequency. |
| `capture_grid` | Seconds the duration of a capture on a published frame is rounded up to. |

## Clocks

The timed schedule has the frequency of every clock of the schedule's `clocks`, and of every clock of
the device that an operation is on. A clock that is in both has the schedule's frequency. A clock with
two frequencies in the schedule and its inner schedules is refused, and so is an operation on a clock
that has none.

## Where this comes from

`qblox-scheduler` 1.1.1 names the element type in its files and ships an example of one, but the class
that reads them, and that says which pulses a gate is, is in `qblox-applications`, which is not
published. The fields here are those of the shipped example. What a gate becomes is what the transmon
element of `quantify-scheduler`, its predecessor, made of it, built from `qblox-scheduler`'s own pulse
and measurement factories. The tests compare against `qblox-scheduler`'s device passes given exactly
that.

Unlike `qblox-scheduler`, which plays nothing for a pulse whose amplitude is not set, qrace-control refuses
the gate.
