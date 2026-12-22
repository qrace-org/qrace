# C ABI

`rfqontrol-ffi` builds a static and a shared library, `librfqontrol_ffi`, with the header
`crates/rfqontrol-ffi/include/rfqontrol.h`. Any language that can call C can use it.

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

    const char *sequence = "{\"program\": \"wait 100\\nstop\"}";
    char *status = NULL;
    if (rfq_qblox_upload_sequence(cluster, 2, 0, sequence) != RFQ_OK ||
        rfq_qblox_arm_sequencer(cluster, 2, 0) != RFQ_OK ||
        rfq_qblox_start_sequencer(cluster, 2, 0) != RFQ_OK ||
        rfq_qblox_wait_for_sequencer(cluster, 2, 0, 10000, &status) != RFQ_OK) {
        fprintf(stderr, "%s\n", rfq_last_error_message());
        rfq_qblox_close(cluster);
        return 1;
    }
    printf("%s\n", status); /* JSON */
    rfq_free_string(status);
    rfq_qblox_close(cluster);
    return 0;
}
```

## Rules

- **Every function returns an `RfqStatus`.** `RFQ_OK` is 0. On anything else,
  `rfq_last_error_message()` returns the reason: a string the library owns, valid until the
  calling thread next calls the library. Read it on the thread that made the failing call.
  `rfq_last_error_line()` and `rfq_last_error_column()` are where in the text of a program that
  failure is, from 1, or 0 if it is not at a place in one.
- **Structured values are JSON text.** A sequence, a schedule and instructions go in as JSON;
  identity, modules, status, instructions and acquisitions come out as JSON. A bin nothing was acquired into
  is `null`.
- **Free what the library returns.** A `char **json` output is yours to free with
  `rfq_free_string`. A handle is yours to close with `rfq_qblox_close`. Both accept null.
- **One thread at a time per handle.** Different handles may be used from different threads.
- **Null is an error, not a crash.** A null argument gives `RFQ_INVALID_INPUT`.
- **Timeouts are milliseconds.**

## Functions

| Function | Does |
| --- | --- |
| `rfq_qblox_connect(address, timeout_ms, &cluster)` | Connects and identifies the cluster. |
| `rfq_qblox_close(cluster)` | Closes the connection and frees the handle. |
| `rfq_qblox_get_identity(cluster, &json)` | What the cluster said it is. |
| `rfq_qblox_get_modules(cluster, &json)` | The modules, by slot. |
| `rfq_qblox_upload_sequence(cluster, slot, sequencer, sequence_json)` | Replaces a sequencer's sequence. |
| `rfq_qblox_arm_sequencer`, `_start_sequencer`, `_stop_sequencer` `(cluster, slot, sequencer)` | Control one sequencer. |
| `rfq_qblox_start_all_sequencers`, `_stop_all_sequencers` `(cluster)` | Start every armed sequencer together; stop every sequencer. |
| `rfq_qblox_delete_acquisition_data(cluster, slot, sequencer)` | Clears what a sequencer acquired, keeping its acquisitions. |
| `rfq_qblox_store_scope_acquisition(cluster, slot, sequencer, name)` | Moves the trace the module's scope recorded into an acquisition. |
| `rfq_qblox_get_sequencer_status(cluster, slot, sequencer, &json)` | Status, state and flags. |
| `rfq_qblox_wait_for_sequencer(cluster, slot, sequencer, timeout_ms, &json)` | The status once it is no longer running. |
| `rfq_qblox_get_acquisitions(cluster, slot, sequencer, &json)` | Everything acquired, by name. |
| `rfq_qblox_check_error_queue(cluster)` | Empties the cluster's error queue; fails if it held anything. |
| `rfq_qblox_set_reference_source(cluster, is_internal)` | Picks the cluster's 10 MHz reference. |
| `rfq_qblox_set_module_parameter(cluster, slot, parameter, index, value)`, `rfq_qblox_get_module_parameter(cluster, slot, parameter, index, &value)` | One number of a module. `parameter` is `"output_attenuation"`, `"input_attenuation"`, `"input_gain"`, `"dac_offset"`, `"output_amplifier_offset"`, `"input_offset"`, `"lo_frequency"` or `"lo_enabled"`; `index` is the output, input or oscillator. |
| `rfq_qblox_get_sequencer_config(cluster, slot, sequencer, &json)`, `rfq_qblox_update_sequencer_config(cluster, slot, sequencer, changes_json)` | A sequencer's settings. `changes_json` is an object from JSON pointer to value, such as `{"/awg/0/nco/freq_hz": 50e6}`; the rest is kept. |
| `rfq_qblox_get_channel_map`, `rfq_qblox_get_acquisition_channel_map` `(cluster, slot, sequencer, &json)`; `rfq_qblox_set_channel_map`, `rfq_qblox_set_acquisition_channel_map` `(cluster, slot, sequencer, map_json)` | Which outputs, or inputs, each of a sequencer's two paths is connected to: `[[0], [1]]`. |
| `rfq_qblox_get_scope_config(cluster, slot, &json)`, `rfq_qblox_update_scope_config(cluster, slot, changes_json)` | What a readout module's scope records, and when. |
| `rfq_qblox_get_io_channel_config(cluster, slot, channel, &json)`, `rfq_qblox_update_io_channel_config(cluster, slot, channel, changes_json)` | The configuration of a channel of a [QTM](./qblox-compiler.md#the-qtm). `changes_json` is an object from the name of a value to what to set it to: `{"out_mode": "high"}`. |
| `rfq_qblox_get_io_channel_scope_data(cluster, slot, channel, &json)` | What the scope of a channel of a QTM recorded since it was last read, as a JSON list. |
| `rfq_compile(qasm, device_config, hardware_config, repetitions, &json)` | Compiles an [OpenQASM 3](./openqasm.md) program, to be run `repetitions` times. The configurations are JSON or YAML. `json` is an object from cluster name to that cluster's instructions. Needs no cluster. |
| `rfq_compile_with(qasm, device_config, hardware_config, repetitions, options, &json)` | As `rfq_compile`, with the values of the program's [inputs](./openqasm.md#inputs) and the [files it includes](./openqasm.md#included-files). `options` is JSON, `{"inputs": {"theta": 0.5}, "includes": {"mygates.inc": "gate ..."}, "time_step": 1e-9}`, any of which may be left out; `time_step` is how long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `rfq_qasm_parse(qasm, &json)` | Parses a program. `json` is the [syntax tree](./openqasm.md#the-syntax-tree). |
| `rfq_convert_to_schedule(qasm, &json)` | Converts a program to a [schedule](./schedule.md) that is run once. |
| `rfq_convert_to_schedule_with(qasm, options, &json)` | As `rfq_convert_to_schedule`, with `options` as for `rfq_compile_with`. |
| `rfq_read_hardware_config(text, &json)`, `rfq_read_device_config(text, &json)`, `rfq_read_schedule(text, &json)`, `rfq_read_timed_schedule(text, &json)` | Read the text of a [hardware configuration](./qblox-compiler.md#hardware-configuration), a [device configuration](./device-configuration.md) (each JSON or YAML), a [schedule](./schedule.md) or a [timed schedule](./timed-schedule.md) (each JSON), check it, and write it as the JSON the compile functions take. An attribute it does not have, one of the wrong type or out of range fails with `RFQ_INVALID_INPUT`. The wrappers make their types of these, so that only a document that has been checked is compiled. Needs no cluster. |
| `rfq_compile_to_device(schedule_json, device_config, &json)` | Compiles a [schedule](./schedule.md) of gates to a timed schedule. `device_config` is a [device configuration](./device-configuration.md), JSON or YAML. `json` is the timed schedule. Needs no cluster. |
| `rfq_qblox_compile(schedule_json, hardware_config, &json)` | Compiles a [timed schedule](./timed-schedule.md). `hardware_config` is JSON or YAML. `json` is an object from cluster name to that cluster's instructions, with the settings of [external local oscillators](./qblox-compiler.md#external-local-oscillators) under `generic` if there are any. Needs no cluster. |
| `rfq_qblox_prepare(cluster, instructions_json)` | Sets the cluster up for one cluster's instructions: settings, programs, waveforms. |
| `rfq_qblox_start(cluster, instructions_json)` | Starts the instructions' sequencers together. |
| `rfq_qblox_wait_done(cluster, instructions_json, timeout_ms)` | Waits until every one of them has stopped. |
| `rfq_qblox_get_results(cluster, instructions_json, &json)` | What was measured, by acquisition label: see [Results](./qblox-compiler.md#results). |
| `rfq_qblox_join_bits(results_json, register, &json)` | [The bits of a register](./qblox-compiler.md#the-bits-of-a-register) of those results as an array of whole numbers, one for each repetition. Needs no cluster. |
| `rfq_spi_rack_connect(port, timeout_ms, &rack)` | Opens the serial port of an [SPI rack](./spi-rack.md), or the `socket://host:port` of an emulated one, and unlocks it. |
| `rfq_spi_rack_close(rack)` | Closes the connection and frees the handle. The rack outputs what it did. |
| `rfq_spi_rack_get_firmware_version(rack, &text)` | The controller's firmware version, as plain text. |
| `rfq_spi_rack_get_temperature(rack, &temperature)` | The controller's temperature, in degrees Celsius. |
| `rfq_spi_rack_get_battery_voltages(rack, &positive, &negative)` | The battery voltages, in volts. |
| `rfq_spi_rack_add_spi_module(rack, address, module_type)` | Says that the module at an address is an `S4g` or a `D5a`. |
| `rfq_spi_rack_get_modules(rack, &json)` | The modules that were added: an object from address to type. |
| `rfq_spi_rack_set_current`, `_set_voltage` `(rack, module, dac, value)` | Sets what a DAC outputs, in amperes or volts. |
| `rfq_spi_rack_get_current`, `_get_voltage`, `_get_stepsize` `(rack, module, dac, &value)` | Reads what a DAC outputs, or its step. |
| `rfq_spi_rack_set_span(rack, module, dac, span)`, `rfq_spi_rack_get_span(rack, module, dac, &text)` | Changes or reads the span of a DAC, by name. |
| `rfq_spi_rack_set_ramp(rack, module, dac, rate, max_step)`, `rfq_spi_rack_clear_ramp(rack, module, dac)` | Makes a DAC go to a new value in steps, or at once. |
| `rfq_spi_rack_get_ramp(rack, module, dac, &rate, &max_step)` | The ramp of a DAC; both 0 if it has none. |
| `rfq_spi_rack_set_dacs_zero(rack)` | Sets every DAC of the modules that were added to 0. |
| `rfq_spi_rack_get_ramp_control(rack, &control)` | A handle to what [stops the ramps](./spi-rack.md#stopping-a-ramp) of a rack. Ask for it before a ramp, and use it from another thread, which the rack handle does not allow. Free it with `rfq_ramp_control_free(control)`; it may outlive the rack. |
| `rfq_ramp_control_stop(control)` | Stops the ramp that is under way, if one is: the call that ramps returns `RFQ_STOPPED`. |
| `rfq_ramp_control_is_ramping(control, &is_ramping)` | Whether a call that ramps is under way. |
| `rfq_last_error_message()` | The message of the calling thread's last failure. |
| `rfq_last_error_line()`, `rfq_last_error_column()` | Where in a program that failure is, or 0. |
| `rfq_free_string(text)` | Frees a string the library returned. |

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
`crates/rfqontrol-twin-ffi/include/rfqontrol_twin.h`, and names, so that a test links it beside
`librfqontrol_ffi`. Build its shared library with `cargo build --release -p rfqontrol-twin-ffi`. It
follows the rules above, with its own status, `RfqTwinStatus`, and its own
`rfq_twin_last_error_message` and `rfq_twin_free_string`.

| Function | Does |
| --- | --- |
| `rfq_twin_start(chip, wiring, options, &twin)` | Starts a twin from the text of its chip and its wiring. `options` is null or JSON: `format`, `cluster`, `port`, `seed`, `modules` and `idn`, each optional. |
| `rfq_twin_read_chip(text, format, &json)`, `rfq_twin_read_wiring(text, format, &json)` | Reads text of a `format`, `RFQ_TWIN_FORMAT_JSON`, `_YAML` or `_TOML`, and writes the JSON of the chip or the wiring with every attribute it has, checked. The wrappers' typed classes are read from it. |
| `rfq_twin_check_chip(json)`, `rfq_twin_check_wiring(json)` | Refuse JSON that has an attribute a chip or a wiring does not, or one of the wrong type or out of its range. |
| `rfq_twin_get_addresses(twin, &json)` | `{"cluster": "HOST:PORT", "racks": {"NAME": "socket://HOST:PORT"}}`. |
| `rfq_twin_stop(twin)` | Stops its instruments and frees the handle. Accepts null. |

| Status | Value |
| --- | --- |
| `RFQ_TWIN_OK` | 0 |
| `RFQ_TWIN_INVALID_INPUT` | 1: the chip, the wiring or an option is refused, or a pointer is null. |
| `RFQ_TWIN_LISTEN_ERROR` | 2: an instrument cannot listen. |
| `RFQ_TWIN_INTERNAL_ERROR` | 3 |
