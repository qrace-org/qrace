# C ABI

`rfqontrol-ffi` builds a static and a shared library, `librfqontrol_ffi`, with the header
`crates/interface/c/include/rfqontrol.h`. Any language that can call C can use it.

```sh
cargo build --release -p rfqontrol-ffi   # target/release/librfqontrol_ffi.{a,so,dylib}
```

```c
#include <stdio.h>
#include "rfqontrol.h"

int main(void) {
    RfqQbloxCluster *cluster = NULL;
    /* The address is a host or a host:port; 10000 is the timeout in milliseconds. */
    if (rfq_qblox_connect("192.168.0.2", 10000, &cluster) != RFQ_OK) {
        fprintf(stderr, "%s\n", rfq_last_error_message());
        return 1;
    }

    RfqSequence *sequence = NULL;
    RfqSequencerReport *report = NULL;
    RfqSequencerStatus status;
    if (rfq_sequence_new("wait 100\nstop", NULL, 0, NULL, 0, NULL, 0, &sequence) != RFQ_OK ||
        rfq_qblox_upload_sequence(cluster, 2, 0, sequence) != RFQ_OK ||
        rfq_qblox_arm_sequencer(cluster, 2, 0) != RFQ_OK ||
        rfq_qblox_start_sequencer(cluster, 2, 0) != RFQ_OK ||
        rfq_qblox_wait_for_sequencer(cluster, 2, 0, 10000, &report) != RFQ_OK ||
        rfq_sequencer_report_get(report, &status) != RFQ_OK) {
        fprintf(stderr, "%s\n", rfq_last_error_message());
        rfq_sequencer_report_free(report);
        rfq_sequence_free(sequence);
        rfq_qblox_close(cluster);
        return 1;
    }
    printf("%d %d\n", status.status, status.state);
    rfq_sequencer_report_free(report);
    rfq_sequence_free(sequence);
    rfq_qblox_close(cluster);
    return 0;
}
```

## Rules

- **Every function returns an `RfqStatus`.** `RFQ_OK` is 0. On anything else,
  `rfq_last_error_message()` returns the reason: a string the library owns, valid until the
  calling thread next calls the library. Read it on the thread that made the failing call.
  `rfq_last_error_line()` and `rfq_last_error_column()` are where in the text of a program that
  failure is, from 1, or 0 if it is not at a place in one, and `rfq_last_error_detail()` what a
  program is [refused for](./errors.md), as JSON, or null.
- **Documents are handles, read and checked once.** A hardware configuration, a device
  configuration, a schedule, a timed schedule and a cluster's instructions
  are each read from text with their `rfq_X_read(text, format, &handle)`, which refuses one that
  is wrong in any way: an attribute it does not have, one of the wrong type or one out of its
  range. What compiles takes those handles and returns handles, so nothing is read twice and
  nothing unchecked is compiled or run. `rfq_X_to_json` writes one as JSON, and `rfq_X_free` frees
  it.
- **`RfqFormat` is the format of text.** `RFQ_FORMAT_JSON` (0), `RFQ_FORMAT_YAML` (1) or
  `RFQ_FORMAT_TOML` (2): the same enum, with the same values, in both headers. A document read
  from a format it is not written in fails with `RFQ_INVALID_INPUT`.
- **Other values are typed.** A sequence and the options of a conversion are built from their
  parts into handles, checked as they are built. What an instrument answers, and results, come out
  as `#[repr(C)]` structs whose pointers are into a handle, or into the cluster's, until it is
  freed. A bin nothing was acquired into is NaN. A channel map and results go in as structs and
  arrays.
- **Only what has no fixed shape is JSON text**: the syntax tree of `rfq_qasm_parse`, the
  configurations of a sequencer, a scope and a channel of a QTM and the changes to them, and what
  the scope of a channel of a QTM recorded. `rfq_X_to_json` writes a document as JSON too.
- **Free what the library returns.** A `char **json` output is yours to free with
  `rfq_free_string`. A handle is yours to free with its `_free`, or `rfq_qblox_close`. All accept
  null. On a failure, the output is set to null.
- **One thread at a time per handle.** Different handles may be used from different threads. Several threads may
  read one handle that nothing changes: a device configuration, a hardware configuration, the instructions of a
  cluster, and a chip and a wiring of the twin. Free it once none of them uses it.
- **Null is an error, not a crash.** A null argument gives `RFQ_INVALID_INPUT`.
- **Timeouts are milliseconds.**

## Functions

| Function | Does |
| --- | --- |
| `rfq_qblox_connect(address, timeout_ms, &cluster)` | Connects and identifies the cluster. |
| `rfq_qblox_close(cluster)` | Closes the connection and frees the handle. |
| `rfq_qblox_get_identity(cluster, &identity)` | What the cluster said it is, as an `RfqIdentity`; a serial or firmware version it did not report is null. |
| `rfq_qblox_get_module_count(cluster, &count)`, `rfq_qblox_get_module(cluster, index, &module)` | The modules, in the order of their slots, as `RfqModule`s. |
| `rfq_sequence_new(program, waveforms, waveform_count, weights, weight_count, acquisitions, acquisition_count, &sequence)`, `rfq_sequence_free(sequence)` | A sequence of a Q1ASM program, `RfqWaveform`s, weights and `RfqAcquisitionSpec`s, checked: the program is ASCII, names are ones a cluster holds, given once, and samples are -1 to 1. |
| `rfq_sequence_read(text, format, &sequence)` | The same from a sequence file of qblox-instruments, JSON: `program`, `waveforms`, `weights` and `acquisitions`, where a map that is `null` counts as left out. An attribute a sequence lacks and a name given twice are refused, with where they are. |
| `rfq_qblox_upload_sequence(cluster, slot, sequencer, sequence)` | Replaces a sequencer's sequence. |
| `rfq_qblox_arm_sequencer`, `_start_sequencer`, `_stop_sequencer` `(cluster, slot, sequencer)` | Control one sequencer. |
| `rfq_qblox_start_all_sequencers`, `_stop_all_sequencers` `(cluster)` | Start every armed sequencer together; stop every sequencer. |
| `rfq_qblox_delete_acquisition_data(cluster, slot, sequencer)` | Clears what a sequencer acquired, keeping its acquisitions. |
| `rfq_qblox_store_scope_acquisition(cluster, slot, sequencer, name)` | Moves the trace the module's scope recorded into an acquisition. |
| `rfq_qblox_get_sequencer_status(cluster, slot, sequencer, &report)` | Status, state and flags, as an `RfqSequencerReport`. |
| `rfq_qblox_wait_for_sequencer(cluster, slot, sequencer, timeout_ms, &report)` | The status once it is no longer running. |
| `rfq_sequencer_report_get(report, &status)`, `rfq_sequencer_report_free(report)` | The status as an `RfqSequencerStatus`: an `RfqSequencerStatuses`, an `RfqSequencerStates`, the exit code, the flags and the log. |
| `rfq_qblox_get_acquisitions(cluster, slot, sequencer, &acquisitions)` | Everything acquired. |
| `rfq_acquisitions_get_count(acquisitions, &count)`, `rfq_acquisitions_get(acquisitions, index, &acquisition)`, `rfq_acquisitions_free(acquisitions)` | The acquisitions, in the order of their names, as `RfqAcquisition`s: name, index, the scope traces and the bins. |
| `rfq_qblox_check_error_queue(cluster)` | Empties the cluster's error queue; fails if it held anything. |
| `rfq_qblox_set_reference_source(cluster, is_internal)` | Picks the cluster's 10 MHz reference. |
| `rfq_qblox_set_module_parameter(cluster, slot, parameter, index, value)`, `rfq_qblox_get_module_parameter(cluster, slot, parameter, index, &value)` | One number of a module. `parameter` is an `RfqModuleParameter`: `RFQ_OUTPUT_ATTENUATION`, `RFQ_INPUT_ATTENUATION`, `RFQ_INPUT_GAIN`, `RFQ_DAC_OFFSET`, `RFQ_OUTPUT_AMPLIFIER_OFFSET`, `RFQ_INPUT_OFFSET`, `RFQ_LO_FREQUENCY` or `RFQ_LO_ENABLED`; `index` is the output, input or oscillator. |
| `rfq_qblox_get_sequencer_config(cluster, slot, sequencer, &json)`, `rfq_qblox_update_sequencer_config(cluster, slot, sequencer, changes_json)` | A sequencer's settings. `changes_json` is an object from JSON pointer to value, such as `{"/awg/0/nco/freq_hz": 50e6}`; the rest is kept. |
| `rfq_qblox_get_channel_map`, `rfq_qblox_get_acquisition_channel_map` `(cluster, slot, sequencer, &channels)`; `rfq_qblox_set_channel_map`, `rfq_qblox_set_acquisition_channel_map` `(cluster, slot, sequencer, &map)` | Which outputs, or inputs, each of a sequencer's two paths is connected to, as an `RfqChannelMap`. |
| `rfq_channels_get(channels, &map)`, `rfq_channels_free(channels)` | The map a cluster answered with. |
| `rfq_qblox_get_scope_config(cluster, slot, &json)`, `rfq_qblox_update_scope_config(cluster, slot, changes_json)` | What a readout module's scope records, and when. |
| `rfq_qblox_get_io_channel_config(cluster, slot, channel, &json)`, `rfq_qblox_update_io_channel_config(cluster, slot, channel, changes_json)` | The configuration of a channel of a [QTM](./qblox-compiler.md#the-qtm). `changes_json` is an object from the name of a value to what to set it to: `{"out_mode": "high"}`. |
| `rfq_qblox_get_io_channel_scope_data(cluster, slot, channel, &json)` | What the scope of a channel of a QTM recorded since it was last read, as a JSON list. |
| `rfq_hardware_config_read(text, format, &config)` | Reads a [hardware configuration](./qblox-compiler.md#hardware-configuration), JSON or YAML. |
| `rfq_device_config_read(text, format, &config)` | Reads a [device configuration](./device-configuration.md), JSON or YAML. |
| `rfq_schedule_read(text, format, &schedule)`, `rfq_timed_schedule_read(text, format, &schedule)` | Read a [schedule](./schedule.md) or a [timed schedule](./timed-schedule.md), JSON. |
| `rfq_schedule_with_repetitions(schedule, repetitions, &repeated)` | A copy of a schedule that is run `repetitions` times, at least once. |
| `rfq_operation_gate(gate, qubits, qubit_count, overrides, override_count, &operation)` | A gate that is no more than its qubits, an `RfqGate` such as `RFQ_GATE_X90`, `RFQ_GATE_H` or `RFQ_GATE_CZ`. `overrides` are `RfqDeviceOverride`s: values that replace the device configuration's for this gate, each a number, text or a flag as its `kind` says. |
| `rfq_operation_rxy`, `_rz`, `_measure`, `_conditional_reset` | The gates with more than qubits. |
| `rfq_operation_idle_pulse`, `_square_pulse`, `_drag_pulse`, `_gauss_pulse`, `_ramp_pulse`, `_soft_square_pulse`, `_numerical_pulse`, `_voltage_offset`, `_shift_clock_phase`, `_set_clock_phase`, `_reset_clock_phase`, `_set_clock_frequency`, `_iq_integration`, `_thresholded_iq_integration`, `_trace`, `_trigger_count`, `_trigger_count_distribution`, `_thresholded_trigger_count`, `_timetag`, `_timetag_trace`, `_marker_pulse`, `_timestamp` | The pulse-level operations of a [schedule](./schedule.md), with qblox-scheduler's fields in its order and units. A string, a number or a bool that is optional is passed as a pointer, null for the default; an enum is passed as a number, 0 for the default. |
| `rfq_operation_schedule(schedule, &operation)`, `rfq_operation_loop(body, repetitions, strategy, &operation)`, `rfq_operation_conditional(body, labels, label_count, operator, &operation)` | A schedule done as one operation; an operation done `repetitions` times, as an `RfqLoopStrategy` says; one done if the measurements with the labels came to 1, as an `RfqTriggerOperator` says. |
| `rfq_operation_free(operation)` | Frees an operation. Each function that makes one checks it, and fails with `RFQ_INVALID_INPUT` for a value it cannot have. |
| `rfq_schedule_builder_new(name, repetitions, &builder)`, `rfq_schedule_builder_free(builder)` | A schedule being built. |
| `rfq_schedule_builder_set_clock(builder, clock, frequency)`, `rfq_schedule_builder_set_duration(builder, duration)` | The schedule's clocks and length. |
| `rfq_schedule_builder_add(builder, operation, placement, constraints, constraint_count)` | Adds a copy of an operation where an `RfqPlacement` says (a label, `rel_time`, `ref_op`, and `ref_pt` and `ref_pt_new`, each an `RfqReferencePoint`), or where the one before it ends if `placement` is null. `RfqTimingConstraint`s are more places it may go. |
| `rfq_schedule_builder_build(builder, &schedule)` | The schedule of the operations added so far, as an `RfqSchedule`, checked: each label an operation is placed against is one an operation has. |
| `rfq_conversion_options_new(&options)`, `rfq_conversion_options_free(options)` | The options of a conversion, empty. |
| `rfq_conversion_options_add_bools`, `_add_integers`, `_add_floats` `(options, name, values, count, dimensions, dimension_count)` | The value of one of the program's [inputs](./openqasm.md#inputs): one value with no dimensions, else an array of those dimensions, its values with the last dimension varying fastest. |
| `rfq_conversion_options_set_max_operations(options, count)` | The most operations the schedule may have; more is `RFQ_STATUS_UNSUPPORTED`. |
| `rfq_conversion_options_add_include(options, name, text)`, `rfq_conversion_options_set_time_step(options, seconds)` | A [file it includes](./openqasm.md#included-files), and how long [`1dt`](./openqasm.md#the-unit-dt) is. |
| `rfq_cluster_instructions_read(text, format, &instructions)` | Reads one cluster's instructions, JSON, as `rfq_cluster_instructions_to_json` writes them. |
| `rfq_X_to_json(handle, &json)`, `rfq_X_free(handle)` | For each `X` above: write it as JSON; free it. |
| `rfq_qasm_inspect(qasm, options, &json)` | What a program declares, from parsing it: see [`inspect_program`](./python.md). `options` gives the files it includes, and may be null. |
| `rfq_qasm_parse(qasm, &json)` | Parses a program. `json` is the [syntax tree](./openqasm.md#the-syntax-tree). |
| `rfq_convert_to_schedule(qasm, options, &schedule)` | Converts an [OpenQASM 3](./openqasm.md) program to a [schedule](./schedule.md) that is run once. `options` may be null. |
| `rfq_compile_to_device(schedule, device_config, &timed)` | Compiles a schedule of gates to an `RfqTimedSchedule`. Needs no cluster. |
| `rfq_qblox_compile(timed, hardware_config, &compiled)` | Compiles a timed schedule to an `RfqCompiledInstructions`. Needs no cluster. |
| `rfq_compile(qasm, device_config, hardware_config, repetitions, options, &compiled)` | Compiles a program, to be run `repetitions` times, to an `RfqCompiledInstructions`. `options` may be null. Needs no cluster. |
| `rfq_compiled_instructions_get_name_count(compiled, &count)`, `rfq_compiled_instructions_get_name(compiled, index, &name)` | The names of the clusters compiled for. |
| `rfq_compiled_instructions_get_cluster(compiled, name, &instructions)` | One cluster's instructions, by cluster name, as an `RfqClusterInstructions`. |
| `rfq_compiled_instructions_get_generic_count(compiled, &count)`, `rfq_compiled_instructions_get_generic(compiled, index, &name, &value)` | What to set the [external local oscillators](./qblox-compiler.md#external-local-oscillators) to; none if there are none. |
| `rfq_compiled_instructions_to_json(compiled, &json)`, `rfq_compiled_instructions_free(compiled)` | An object from cluster name to that cluster's instructions, with the settings of [external local oscillators](./qblox-compiler.md#external-local-oscillators) under `generic` if there are any; free it. |
| `rfq_qblox_prepare(cluster, instructions)` | Sets the cluster up for one cluster's instructions: settings, programs, waveforms. |
| `rfq_qblox_start(cluster, instructions)` | Starts the instructions' sequencers together. |
| `rfq_qblox_wait_done(cluster, instructions, timeout_ms)` | Waits until every one of them has stopped. |
| `rfq_qblox_get_results(cluster, instructions, &results)` | What was measured, by acquisition label, as an `RfqResults`: see [Results](./qblox-compiler.md#results). |
| `rfq_results_get_count(results, &count)`, `rfq_results_get(results, index, &result)` | How many labels the results hold, and the label at an index, in the order of the labels, as an `RfqAcquisitionResult`: its `label`, `protocol` (an `RfqAcquisitionProtocol`), `bin_mode` (an `RfqBinMode`), `repetitions`, and its values as arrays the results hold until freed, by its `kind` (an `RfqValuesKind`). Points in the IQ plane are `values` (I) and `imaginary` (Q), `length` of each; thresholded values, counts and times are `values`; a distribution is `counts` and `occurrences`, `distribution_length` of each; time traces are `values` one after the other, the window `k` ending at `trace_ends[k]`, of `trace_count`. A value nothing was acquired for is NaN. |
| `rfq_results_free(results)` | Frees results. |
| `rfq_qblox_join_bits(results, count, register, &numbers)` | [The bits of a register](./qblox-compiler.md#the-bits-of-a-register) of an array of `RfqAcquisitionResult`s, one number for each repetition. Needs no cluster. |
| `rfq_numbers_get(numbers, &values, &length)`, `rfq_numbers_free(numbers)` | Those numbers. |
| `rfq_compute_outputs(qasm, options, results, count, repetitions, &outputs)` | The [outputs](./openqasm.md#outputs) of a program from an array of `RfqAcquisitionResult`s, as `RfqOutputs`. Needs no cluster. |
| `rfq_outputs_get_count(outputs, &count)`, `rfq_outputs_get(outputs, index, &output)`, `rfq_outputs_free(outputs)` | How many there are, and the one at an index, in the order of the names, as an `RfqOutput`: its `name`, `output_type` (an `RfqOutputType`), `width` (0 if none), `shape` of `dimension_count`, and `length` values in `bools`, `integers` or `floats`, by the type. |
| `rfq_spi_rack_connect(port, timeout_ms, &rack)` | Opens the serial port of an [SPI rack](./spi-rack.md), or the `socket://host:port` of an emulated one, and unlocks it. |
| `rfq_spi_rack_close(rack)` | Closes the connection and frees the handle. The rack outputs what it did. |
| `rfq_spi_rack_get_firmware_version(rack, &text)` | The controller's firmware version, as plain text. |
| `rfq_spi_rack_get_temperature(rack, &temperature)` | The controller's temperature, in degrees Celsius. |
| `rfq_spi_rack_get_battery_voltages(rack, &positive, &negative)` | The battery voltages, in volts. |
| `rfq_spi_rack_add_spi_module(rack, address, module_type)` | Says what the module at an address is, an `RfqSpiModuleType`: `RFQ_SPI_S4G` or `RFQ_SPI_D5A`. |
| `rfq_spi_rack_get_modules(rack, &modules)` | The modules that were added, as an `RfqSpiModules`: `count` of `modules`, at most `RFQ_SPI_MAX_MODULES`, each an `address` and a `module_type`, in the order of the addresses. |
| `rfq_spi_rack_set_current`, `_set_voltage` `(rack, module, dac, value)` | Sets what a DAC outputs, in amperes or volts. |
| `rfq_spi_rack_get_current`, `_get_voltage`, `_get_stepsize` `(rack, module, dac, &value)` | Reads what a DAC outputs, or its step. |
| `rfq_spi_rack_set_span(rack, module, dac, span)`, `rfq_spi_rack_get_span(rack, module, dac, &span)` | Changes or reads the span of a DAC, an `RfqSpan`, such as `RFQ_SPAN_MAX_BI` or `RFQ_SPAN_4V_BI`. |
| `rfq_spi_rack_set_ramp(rack, module, dac, rate, max_step)`, `rfq_spi_rack_clear_ramp(rack, module, dac)` | Makes a DAC go to a new value in steps, or at once. |
| `rfq_spi_rack_get_ramp(rack, module, dac, &rate, &max_step)` | The ramp of a DAC; both 0 if it has none. |
| `rfq_spi_rack_set_dacs_zero(rack)` | Sets every DAC of the modules that were added to 0. |
| `rfq_spi_rack_get_ramp_control(rack, &control)` | A handle to what [stops the ramps](./spi-rack.md#stopping-a-ramp) of a rack. Ask for it before a ramp, and use it from another thread, which the rack handle does not allow. Free it with `rfq_ramp_control_free(control)`; it may outlive the rack. |
| `rfq_ramp_control_stop(control)` | Stops the ramp that is under way, if one is: the call that ramps returns `RFQ_STOPPED`. |
| `rfq_ramp_control_is_ramping(control, &is_ramping)` | Whether a call that ramps is under way. |
| `rfq_last_error_message()` | The message of the calling thread's last failure. |
| `rfq_last_error_line()`, `rfq_last_error_column()` | Where in a program that failure is, or 0. |
| `rfq_last_error_detail()` | What that failure [refuses a program for](./errors.md), JSON, or null. The library owns it. |
| `rfq_free_string(text)` | Frees a string the library returned. |
| `rfq_get_version(&version)` | The version of the library that is loaded, as `2026.12.0`, which may be another than the one a program was built with. |

| Status | Value |
| --- | --- |
| `RFQ_OK` | 0 |
| `RFQ_CONNECTION_ERROR` | 1 |
| `RFQ_TIMEOUT` | 2 |
| `RFQ_PROTOCOL_ERROR` | 3 |
| `RFQ_INSTRUMENT_ERROR` | 4 |
| `RFQ_UNSUPPORTED` | 5 |
| `RFQ_INVALID_INPUT` | 6 |
| `RFQ_INTERNAL_ERROR` | 7 |
| `RFQ_STOPPED` | 8 |

## The twin

The [twin](./twin.md) is a library of its own, `rfqontrol-twin-ffi`, with its own header,
`crates/twin/c/include/rfqontrol_twin.h`, and names, so that a test links it beside
`librfqontrol_ffi`. Build its shared library with `cargo build --release -p rfqontrol-twin-ffi`. It
follows the rules above, with its own status, `RfqTwinStatus`, and its own
`rfq_twin_last_error_message` and `rfq_twin_free_string`. The chip and the wiring are handles,
made of values or read from text, and checked as the documents above are. A program gives and reads
their values as structs, `RfqTwinChipValues` and `RfqTwinWiringValues`: arrays of
`RfqTwinTransmon`, `RfqTwinResonator` and `RfqTwinCoupler`, and of `RfqTwinDrive`,
`RfqTwinFeedline`, `RfqTwinFluxLine` and `RfqTwinBiasLine`, each with its names, and each array
with its count. A number that may be left out is a pointer, null if it is.

| Function | Does |
| --- | --- |
| `rfq_twin_chip_new(&values, &chip)`, `rfq_twin_wiring_new(&values, &wiring)` | Make a chip or a wiring of values, and check it as reading does. A name given twice is refused. |
| `rfq_twin_chip_get_values(chip, &values)`, `rfq_twin_wiring_get_values(wiring, &values)` | The values of one, whose pointers are valid until it is freed. |
| `rfq_twin_chip_read(text, format, &chip)`, `rfq_twin_wiring_read(text, format, &wiring)` | Read a chip or a wiring, JSON, YAML or TOML, and check every value it has. A value of 0 where 0 means it was left out, such as a dispersive shift or a slot, is refused. |
| `rfq_twin_chip_to_json`, `rfq_twin_wiring_to_json` `(handle, &json)`; `rfq_twin_chip_free`, `rfq_twin_wiring_free` `(handle)` | Write one as JSON, with every attribute it has; free it. |
| `rfq_twin_start(chip, wiring, options, &twin)` | Starts a twin of a chip and a wiring, which must fit each other. `options` is null or an `RfqTwinOptions`: `cluster` (null for `"cluster"`), `port` (0 for a free one), `seed` (null for the chip's), `modules` and `module_count` (an array of `RfqTwinModule`, a `slot` and an `RfqTwinModuleType`), `idn` (null for the default), and `other_clusters` and `other_cluster_count` (an array of `RfqTwinCluster`, a `name`, a `port` and `modules` as above, for [a twin of several](./twin.md#several-clusters)). |
| `rfq_twin_get_addresses(twin, &addresses)` | Where it listens, as an `RfqTwinAddresses`: `cluster`, `HOST:PORT`, and `rack_count` of `racks`, each an `RfqTwinRack` of a `name` and an `address`, `socket://HOST:PORT`, and `other_cluster_count` of `other_clusters`, each a `name` and an `address`. Valid until the twin is stopped. |
| `rfq_twin_stop(twin)` | Stops its instruments and frees the handle. Accepts null. |
| `rfq_twin_get_version(&version)` | The version of the twin's library that is loaded, as `2026.12.0`. |

| Status | Value |
| --- | --- |
| `RFQ_TWIN_OK` | 0 |
| `RFQ_TWIN_INVALID_INPUT` | 1: the chip, the wiring or an option is refused, or a pointer is null. |
| `RFQ_TWIN_LISTEN_ERROR` | 2: an instrument cannot listen. |
| `RFQ_TWIN_INTERNAL_ERROR` | 3 |
