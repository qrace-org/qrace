# What a program is refused for

Every failure has a kind and a message, and one in a program its line and column. A refusal of a
program that a caller may want to word itself also has a **detail**: what it is about, in parts,
so that the message need not be read.

- Rust: `Error::detail`, a `Detail`.
- Python: `ControlError.detail`, an object of a class of `qrace.control.errors`, or None.
  `ControlError.reason` is the message without the kind and the place.
- Go: `Error.Detail`, a `*control.Detail` with a `Kind`, or nil.
- C: `qrace_control_last_error_detail()`, a JSON object with its `kind` and fields, or null.
- C++ `detail()`, C# `Detail`, Java `getDetail()`, and `detail` in Dart, R, Ruby and Swift: that JSON as text, or nothing.
- JavaScript: `detail`, that object, or null.

Not every refusal has one. Messages are not an interface; details are.

| `kind` | Python class | Fields | When |
| --- | --- | --- | --- |
| `uncoupled_qubits` | `UncoupledQubits` | `gate`, `qubits` (two elements) | A two-qubit gate on qubits that no edge joins. It has a line and a column if a program is compiled, and none if a schedule is. `gate` is that of the schedule, as `CZ`. |
| `repeated_qubit` | `RepeatedQubit` | `gate`, `qubit` | A gate on one qubit twice. |
| `gate_arity` | `GateArity` | `gate`, `takes_arguments`, `takes_qubits`, `given_arguments`, `given_qubits` | A built-in, defined or `defcal` gate given another number of arguments or qubit operands; a register is one operand. With modifiers, the qubits that control the gate count among its qubits. |
| `no_calibration` | `NoCalibration` | `gate`, `qubits` | A gate that only `defcal`s define, none for these qubits and arguments, though one takes as many. |
| `unknown_gate` | `UnknownGate` | `name` | A gate that is not built in, defined or given a `defcal`. |
| `argument_count` | `ArgumentCount` | `function`, `takes` (the numbers it may take), `given` | A waveform, `play`, `capture_v1` or another function of a calibration. |
| `computation` | `Computation` | `fault` (`division_by_zero`, `overflow`, `not_finite`), `gate` | An expression with no value. `gate` is set for an argument of a gate without modifiers. |
| `unknown_value` | `UnknownValue` | `name`, `gate`, `function`, `is_duration` | A name used as a value that is no constant or variable: `function` is the function of a calibration whose argument it is, and `is_duration` says that a duration is needed there. |
| `measured_value` | `MeasuredValue` | `name`, `gate` | A value from what is measured, where it has to be known. |
| `index_out_of_range` | `IndexOutOfRange` | `name`, `is_of_bits`, `size`, `index`, `of_capture` | An index past a register or an alias; `of_capture` says that it is of what a capture is assigned to. |
| `undeclared_qubit` | `UndeclaredQubit` | `name` | |
| `undeclared_bit` | `UndeclaredBit` | `name`, `of_capture` | `of_capture` says that it is what a capture is assigned to. |
| `qubit_not_on_device` | `QubitNotOnDevice` | `number`, `device_qubits` | A qubit past those of a device with `program_rules`. |
| `unknown_frame` | `UnknownFrame` | `name` | |
| `frame_declaration` | `FrameDeclaration` | `name` | A port or frame declared for a device that publishes frames. |
| `unknown_waveform` | `UnknownWaveform` | `name` | |
| `empty_waveform` | `EmptyWaveform` | | A waveform, or its sigma, of no length. |
| `unknown_function` | `UnknownFunction` | `name` | |
| `unknown_extern` | `UnknownExtern` | `name` | |
| `discarded_capture` | `DiscardedCapture` | `function` | A capture, converted or not, whose result is kept nowhere. |
| `unsupported_capture` | `UnsupportedCapture` | `function` | A capture that is not converted, assigned to a bit. |
| `not_a_capture` | `NotACapture` | `function` | An instruction on a frame, such as `play`, assigned as if it measured. |
| `negative_frequency` | `NegativeFrequency` | `frame`, `hertz` | A frame given a frequency below 0 Hz; `hertz` is what it would have. |
| `not_a_number` | `NotANumber` | `gate` | What is given as an argument of a gate, and is no number. |
| `not_a_waveform` | `NotAWaveform` | `found`, `name` | What is played and is no waveform; `found` is how it is written: `name`, `integer`, `float`, `imaginary`, `duration`, `boolean`, `bitstring`, `unary`, `binary`, `index`, `cast`, `concatenation`, `durationof` or `sizeof`. |
| `not_a_register` | `NotARegister` | `name`, `is_of_bits`, `of_capture` | An index on a qubit or bit that is not in a register. |
| `capture_target` | `CaptureTarget` | `name`, `size` | A capture assigned to `size` bits, and not to one. |
| `register_sizes_differ` | `RegisterSizesDiffer` | `gate`, `sizes` | A gate on registers of different sizes; `sizes` are the qubits of each operand. |
| `not_a_duration` | `NotADuration` | | |
| `missing_input` | `MissingInput` | `name` | |
| `missing_include` | `MissingInclude` | `file` | |
| `unknown_grammar` | `UnknownGrammar` | `name` | |
| `measurement_size` | `MeasurementSize` | `qubits`, `bits` (numbers) | |
| `register_size` | `RegisterSize` | `name`, `written` | From `inspect_program`. |
| `too_many_operations` | `TooManyOperations` | `max` | See `max_operations`. |
| `too_deep` | `TooDeep` | `max` | Blocks, calls, gate definitions, calibrations and includes inside one another, or boxes whose stretches are solved, more than [`max` of them](./openqasm.md#limits). |
| `too_much_work` | `TooMuchWork` | `max` | Converting takes more than [`max` steps](./openqasm.md#limits). |
| `unthresholded_condition` | `UnthresholdedCondition` | `bit` | An `if` on a measurement of a device with numbered acquisitions. |
