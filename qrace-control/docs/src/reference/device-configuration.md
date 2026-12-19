# Device configuration

A device configuration says what a gate is on each qubit: the amplitude and length of its pulses, the
ports they go to and the frequencies of the clocks they are on. It is what calibration produces;
rfqontrol reads it.

It is the file `qblox-scheduler` writes for a `QuantumDevice`, as JSON or YAML, and
`rfqontrol::schedule::QuantumDevice` in Rust.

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
use rfqontrol::schedule::QuantumDevice;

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

| Gate | Operations of the [timed schedule](./timed-schedule.md#operations) |
| --- | --- |
| `CZ` | A `SquarePulse` on the parent's `ports.flux`, or `<parent>:fl` if it has none, and the clock `cl0.baseband`, of `cz.square_amp` and `cz.square_duration`; and at its start a `ShiftClockPhase` of `<parent>.01` by `cz.parent_phase_correction` and of `<child>.01` by `cz.child_phase_correction`. |
| `CNOT` | `H` on the target, the `CZ`, `H` on the target. |

`device_overrides` of a `CZ` or a `CNOT` may give `square_amp`, `square_duration`, `square_port`,
`square_clock`, `virt_z_parent_qubit_phase`, `virt_z_parent_qubit_clock`, `virt_z_child_qubit_phase`
and `virt_z_child_qubit_clock`.

A flux line is wired as a [real output](./qblox-compiler.md#hardware-configuration) of a baseband
module, and its bias is set on an [SPI rack](./spi-rack.md).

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

Unlike `qblox-scheduler`, which plays nothing for a pulse whose amplitude is not set, rfqontrol refuses
the gate.
