/*
 * This code is part of rfqontrol.
 *
 * (C) Copyright Chalmers Next Labs 2026
 *
 * This code is licensed under the Apache License, Version 2.0. You may
 * obtain a copy of this license in the LICENSE file in the root directory
 * of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
 *
 * Any modifications or derivative works of this code must retain this
 * copyright notice, and modified files need to carry a notice indicating
 * that they have been altered from the originals.
 */

/* Generated from the Rust source by cbindgen. Do not edit: see CONTRIBUTING.md. */

#ifndef RFQONTROL_H
#define RFQONTROL_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

// What a call came to. Anything but `RFQ_OK` is a failure.
enum RfqStatus
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  RFQ_OK = 0,
  // The instrument could not be reached, or the connection broke.
  RFQ_CONNECTION_ERROR = 1,
  // The instrument did not answer in time.
  RFQ_TIMEOUT = 2,
  // The instrument answered with something its protocol does not allow.
  RFQ_PROTOCOL_ERROR = 3,
  // The instrument reported an error of its own.
  RFQ_INSTRUMENT_ERROR = 4,
  // The instrument, or something asked of it, is not supported.
  RFQ_UNSUPPORTED = 5,
  // The caller passed a value that cannot be used.
  RFQ_INVALID_INPUT = 6,
  // A fault in rfqontrol itself.
  RFQ_INTERNAL_ERROR = 7,
  // The caller stopped what was being done before it was done.
  RFQ_STOPPED = 8,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum RfqStatus RfqStatus;
#else
typedef int32_t RfqStatus;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// An open connection to a Qblox cluster. Use it from one thread at a time.
typedef struct RfqQbloxCluster RfqQbloxCluster;

// What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
// from any thread, also while another uses the rack, and after the rack is closed.
typedef struct RfqRampControl RfqRampControl;

// An open connection to an SPI rack. It is used by one thread at a time.
typedef struct RfqSpiRack RfqSpiRack;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Reads the text of a qblox-scheduler hardware configuration, JSON or YAML, and writes it to
// `*json` as the JSON `rfq_qblox_compile` and `rfq_compile` take. A configuration that has an
// attribute it should not, or one of the wrong type, is refused. Free `*json` with
// `rfq_free_string`.
//
// # Safety
//
// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
// to.
RfqStatus rfq_read_hardware_config(const char *text, char **json);

// Reads the text of a qblox-scheduler device configuration, as `rfq_read_hardware_config` reads
// a hardware configuration. Its JSON is what `rfq_compile_to_device` and `rfq_compile` take.
//
// # Safety
//
// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
// to.
RfqStatus rfq_read_device_config(const char *text, char **json);

// Reads the JSON of a schedule of gates and pulse-level operations, and writes it to `*json` as
// the JSON `rfq_compile_to_device` takes.
//
// # Safety
//
// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
// to.
RfqStatus rfq_read_schedule(const char *text, char **json);

// Reads the JSON of a timed schedule, and writes it to `*json` as the JSON `rfq_qblox_compile`
// takes.
//
// # Safety
//
// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
// to.
RfqStatus rfq_read_timed_schedule(const char *text, char **json);

// The message of the last failure on the calling thread, or an empty string.
//
// The library owns the string: do not free it. It is valid until the calling thread next
// calls a function of this library. Never null.
const char *rfq_last_error_message(void);

// The line of the program text that the last failure on the calling thread is in, from 1.
//
// 0 if the failure is not at a place in a program: only parsing and converting one give a
// place.
uint32_t rfq_last_error_line(void);

// The column of the program text that the last failure on the calling thread is at, from 1
// and in characters, or 0 as `rfq_last_error_line` is.
uint32_t rfq_last_error_column(void);

// Parses an OpenQASM 3 program.
//
// `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
// an object with its type under `node`. Free it with `rfq_free_string`.
//
// # Safety
//
// `qasm` must be a zero-terminated string. `json` must point to memory a pointer can be
// written to.
RfqStatus rfq_qasm_parse(const char *qasm, char **json);

// Converts an OpenQASM 3 program to a schedule of gates that is run once.
//
// `*json` becomes the schedule, which `rfq_compile_to_device` takes. Free it with
// `rfq_free_string`.
//
// # Safety
//
// `qasm` must be a zero-terminated string. `json` must point to memory a pointer can be
// written to.
RfqStatus rfq_convert_to_schedule(const char *qasm, char **json);

// Converts an OpenQASM 3 program to a schedule of gates, with the values of its inputs and
// the files it includes.
//
// `options` is JSON: `{"inputs": {"theta": 0.5}, "includes": {"my.inc": "gate ..."},
// "time_step": 1e-9}`, any of which may be left out. An input is a number, `true` or `false`,
// or a list of these for an array; a duration is a number of seconds. `time_step` is how long `1dt` is, in seconds. `*json` becomes the schedule, as with `rfq_convert_to_schedule`. Free it with
// `rfq_free_string`.
//
// # Safety
//
// `qasm` and `options` must be zero-terminated strings. `json` must point to memory a
// pointer can be written to.
RfqStatus rfq_convert_to_schedule_with(const char *qasm,
                                       const char *options,
                                       char **json);

// Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
//
// `device_config` and `hardware_config` are the texts of a qblox-scheduler device
// configuration file and hardware configuration file, each JSON or YAML. `*json` becomes an
// object from cluster name to that cluster's instructions, each of which `rfq_qblox_prepare`
// takes. Free it with `rfq_free_string`.
//
// # Safety
//
// `qasm`, `device_config` and `hardware_config` must be zero-terminated strings. `json` must
// point to memory a pointer can be written to.
RfqStatus rfq_compile(const char *qasm,
                      const char *device_config,
                      const char *hardware_config,
                      uint32_t repetitions,
                      char **json);

// Compiles an OpenQASM 3 program to instructions, with the values of its inputs and the
// files it includes.
//
// `options` is as for `rfq_convert_to_schedule_with`, and the rest as for `rfq_compile`.
//
// # Safety
//
// `qasm`, `device_config`, `hardware_config` and `options` must be zero-terminated strings.
// `json` must point to memory a pointer can be written to.
RfqStatus rfq_compile_with(const char *qasm,
                           const char *device_config,
                           const char *hardware_config,
                           uint32_t repetitions,
                           const char *options,
                           char **json);

// Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
//
// `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
// On success `*cluster` is a handle to close with `rfq_qblox_close`; on failure it is null.
//
// # Safety
//
// `address` must be a zero-terminated string. `cluster` must point to memory a pointer can be
// written to.
RfqStatus rfq_qblox_connect(const char *address,
                            uint32_t timeout_ms,
                            struct RfqQbloxCluster **cluster);

// Closes a connection and frees its handle. Passing null does nothing.
//
// # Safety
//
// `cluster` must be null or a handle from `rfq_qblox_connect` that was not closed before.
void rfq_qblox_close(struct RfqQbloxCluster *cluster);

// Writes the cluster's identity to `*json`: `manufacturer`, `model`, `serial`,
// `firmware_version` and `scpi_version` (`major`, `minor`). Free it with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_identity(const struct RfqQbloxCluster *cluster, char **json);

// Writes the cluster's modules to `*json`: an object from slot to `slot`, `model` and `is_rf`.
// Free it with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_modules(const struct RfqQbloxCluster *cluster, char **json);

// Empties the cluster's error queue. Fails with `RFQ_INSTRUMENT_ERROR` if it held anything.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_check_error_queue(struct RfqQbloxCluster *cluster);

// Replaces the sequence of a sequencer. `sequence_json` has the layout of a qblox-instruments
// sequence file: `program`, `waveforms`, `weights` and `acquisitions`.
//
// # Safety
//
// `cluster` must be an open handle. `sequence_json` must be a zero-terminated string.
RfqStatus rfq_qblox_upload_sequence(struct RfqQbloxCluster *cluster,
                                    uint32_t slot,
                                    uint32_t sequencer,
                                    const char *sequence_json);

// Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_arm_sequencer(struct RfqQbloxCluster *cluster,
                                  uint32_t slot,
                                  uint32_t sequencer);

// Starts an armed sequencer.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_start_sequencer(struct RfqQbloxCluster *cluster,
                                    uint32_t slot,
                                    uint32_t sequencer);

// Stops a sequencer.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_stop_sequencer(struct RfqQbloxCluster *cluster,
                                   uint32_t slot,
                                   uint32_t sequencer);

// Starts every armed sequencer of every module together.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_start_all_sequencers(struct RfqQbloxCluster *cluster);

// Stops every sequencer of every module, armed ones included.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_stop_all_sequencers(struct RfqQbloxCluster *cluster);

// Clears what a sequencer acquired, keeping its acquisitions.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_delete_acquisition_data(struct RfqQbloxCluster *cluster,
                                            uint32_t slot,
                                            uint32_t sequencer);

// Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
// `rfq_qblox_get_acquisitions` finds it.
//
// # Safety
//
// `cluster` must be an open handle. `name` must be a zero-terminated string.
RfqStatus rfq_qblox_store_scope_acquisition(struct RfqQbloxCluster *cluster,
                                            uint32_t slot,
                                            uint32_t sequencer,
                                            const char *name);

// Writes a sequencer's status to `*json`: `status` (`OKAY`, `WARNING`, `ERROR`), `state`
// (`IDLE`, `ARMED`, `RUNNING`, `Q1_STOPPED`, `STOPPED`), `exit_code`, `info_flags`,
// `warn_flags`, `err_flags` and `log`. Free it with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_sequencer_status(struct RfqQbloxCluster *cluster,
                                         uint32_t slot,
                                         uint32_t sequencer,
                                         char **json);

// Waits until a sequencer is no longer running, then writes its status to `*json` as
// `rfq_qblox_get_sequencer_status` does. Fails with `RFQ_TIMEOUT` if it is still running after
// `timeout_ms`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_wait_for_sequencer(struct RfqQbloxCluster *cluster,
                                       uint32_t slot,
                                       uint32_t sequencer,
                                       uint32_t timeout_ms,
                                       char **json);

// Writes everything a sequencer acquired to `*json`, by acquisition name, in the layout
// qblox-instruments returns. A bin nothing was acquired into is `null`. Free it with
// `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_acquisitions(struct RfqQbloxCluster *cluster,
                                     uint32_t slot,
                                     uint32_t sequencer,
                                     char **json);

// Compiles a timed schedule for the Qblox clusters of a hardware configuration.
//
// `schedule_json` is a timed schedule: `name`, `repetitions`, `clocks` and `operations`.
// `hardware_config` is the text of a qblox-scheduler hardware configuration file, JSON or YAML.
// `*json` becomes an object from cluster name to that cluster's instructions, each of which
// `rfq_qblox_prepare` takes. Free it with `rfq_free_string`.
//
// # Safety
//
// `schedule_json` and `hardware_config` must be zero-terminated strings. `json` must point to
// memory a pointer can be written to.
RfqStatus rfq_qblox_compile(const char *schedule_json, const char *hardware_config, char **json);

// Sets the cluster up to run instructions: its settings, and each sequencer's program,
// waveforms, weights and acquisitions. `instructions_json` is one cluster's instructions from
// `rfq_qblox_compile`.
//
// # Safety
//
// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
RfqStatus rfq_qblox_prepare(struct RfqQbloxCluster *cluster, const char *instructions_json);

// Starts the sequencers of prepared instructions together. Anything still running on the
// cluster is stopped first, and what the sequencers acquired before is cleared.
//
// # Safety
//
// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
RfqStatus rfq_qblox_start(struct RfqQbloxCluster *cluster, const char *instructions_json);

// Waits until every sequencer of the instructions has stopped. Fails with `RFQ_TIMEOUT`
// if one is still running after `timeout_ms`, and with `RFQ_INSTRUMENT_ERROR` if one stopped
// on an error.
//
// # Safety
//
// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
RfqStatus rfq_qblox_wait_done(struct RfqQbloxCluster *cluster,
                              const char *instructions_json,
                              uint32_t timeout_ms);

// Writes what a run of the instructions measured to `*json`: an object from acquisition label
// to `protocol`, `bin_mode`, `repetitions` and `values`. A value is `[I, Q]`, or a number for a
// thresholded acquisition and a count of triggers; one nothing was acquired for is `null`. The
// values of a distribution of counts are an object of `counts` and `occurrences`. Call it after
// `rfq_qblox_wait_done`. Free `*json` with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
// `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_results(struct RfqQbloxCluster *cluster,
                                const char *instructions_json,
                                char **json);

// Joins the bits of a register into one number for each repetition: bit `k` of the number is
// what `register[k]` was measured as.
//
// `results_json` is what `rfq_qblox_get_results` returned. `register` is the name of a
// register of bits, or of one bit. `*json` becomes an array of whole numbers, one for each
// repetition. Free it with `rfq_free_string`.
//
// # Safety
//
// `results_json` and `register` must be zero-terminated strings. `json` must point to memory
// a pointer can be written to.
RfqStatus rfq_qblox_join_bits(const char *results_json, const char *register_, char **json);

// Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
//
// # Safety
//
// `cluster` must be an open handle.
RfqStatus rfq_qblox_set_reference_source(struct RfqQbloxCluster *cluster, bool is_internal);

// Sets a setting of a module that is one number.
//
// `parameter` is `output_attenuation` or `input_attenuation` (decibels), `input_gain`
// (decibels), `dac_offset` or `input_offset` (volts), `output_amplifier_offset` (millivolts),
// `lo_frequency` (hertz) or `lo_enabled` (1 or 0). `index` says which output, input or
// oscillator of the module.
//
// # Safety
//
// `cluster` must be an open handle. `parameter` must be a zero-terminated string.
RfqStatus rfq_qblox_set_module_parameter(struct RfqQbloxCluster *cluster,
                                         uint32_t slot,
                                         const char *parameter,
                                         uint32_t index,
                                         double value);

// Writes a setting of a module to `*value`. The parameters are those of
// `rfq_qblox_set_module_parameter`.
//
// # Safety
//
// `cluster` must be an open handle. `parameter` must be a zero-terminated string. `value` must
// point to memory a double can be written to.
RfqStatus rfq_qblox_get_module_parameter(struct RfqQbloxCluster *cluster,
                                         uint32_t slot,
                                         const char *parameter,
                                         uint32_t index,
                                         double *value);

// Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
// with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_sequencer_config(struct RfqQbloxCluster *cluster,
                                         uint32_t slot,
                                         uint32_t sequencer,
                                         char **json);

// Sets some values of a sequencer's configuration and leaves the rest as it is.
//
// `changes_json` is an object: each key is a JSON pointer into the configuration, such as
// `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `RFQ_INVALID_INPUT` if
// the configuration has no such value.
//
// # Safety
//
// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
RfqStatus rfq_qblox_update_sequencer_config(struct RfqQbloxCluster *cluster,
                                            uint32_t slot,
                                            uint32_t sequencer,
                                            const char *changes_json);

// Writes to `*json` the outputs a sequencer's paths are connected to: two lists, those of
// path 0 (I) and those of path 1 (Q), such as `[[0], [1]]`. Free it with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_channel_map(struct RfqQbloxCluster *cluster,
                                    uint32_t slot,
                                    uint32_t sequencer,
                                    char **json);

// Connects a sequencer's paths to the module's outputs; `[[], []]` disconnects it.
// `map_json` is as `rfq_qblox_get_channel_map` writes it.
//
// # Safety
//
// `cluster` must be an open handle. `map_json` must be a zero-terminated string.
RfqStatus rfq_qblox_set_channel_map(struct RfqQbloxCluster *cluster,
                                    uint32_t slot,
                                    uint32_t sequencer,
                                    const char *map_json);

// Writes to `*json` the inputs a sequencer's acquisition paths are connected to, as
// `rfq_qblox_get_channel_map` does for outputs. Readout modules only.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_acquisition_channel_map(struct RfqQbloxCluster *cluster,
                                                uint32_t slot,
                                                uint32_t sequencer,
                                                char **json);

// Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
//
// # Safety
//
// `cluster` must be an open handle. `map_json` must be a zero-terminated string.
RfqStatus rfq_qblox_set_acquisition_channel_map(struct RfqQbloxCluster *cluster,
                                                uint32_t slot,
                                                uint32_t sequencer,
                                                const char *map_json);

// Writes to `*json` the configuration of a readout module's scope, which records raw input.
// Free it with `rfq_free_string`. Fails with `RFQ_INVALID_INPUT` on a module that does not
// acquire.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_scope_config(struct RfqQbloxCluster *cluster, uint32_t slot, char **json);

// Sets some values of a scope's configuration, as `rfq_qblox_update_sequencer_config` does
// for a sequencer.
//
// # Safety
//
// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
RfqStatus rfq_qblox_update_scope_config(struct RfqQbloxCluster *cluster,
                                        uint32_t slot,
                                        const char *changes_json);

// Writes to `*json` the configuration of a channel of a QTM. Free it with `rfq_free_string`.
// Fails with `RFQ_INVALID_INPUT` on a module that is not a QTM.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_io_channel_config(struct RfqQbloxCluster *cluster,
                                          uint32_t slot,
                                          uint32_t channel,
                                          char **json);

// Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
// `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
// set it to. Fails with `RFQ_INVALID_INPUT` if the configuration has no such value.
//
// # Safety
//
// `cluster` must be an open handle. `changes_json` must be a zero-terminated string.
RfqStatus rfq_qblox_update_io_channel_config(struct RfqQbloxCluster *cluster,
                                             uint32_t slot,
                                             uint32_t channel,
                                             const char *changes_json);

// Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
// JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
// channel's `scope_mode` says. Free it with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_io_channel_scope_data(struct RfqQbloxCluster *cluster,
                                              uint32_t slot,
                                              uint32_t channel,
                                              char **json);

// Compiles a schedule of gates and pulse-level operations to a timed schedule.
//
// `schedule_json` is a schedule: `name`, `repetitions`, `clocks` and `operations`.
// `device_config` is the text of a qblox-scheduler device configuration file, JSON or YAML.
// `*json` becomes the timed schedule, which `rfq_qblox_compile` takes. Free it with
// `rfq_free_string`.
//
// # Safety
//
// `schedule_json` and `device_config` must be zero-terminated strings. `json` must point to
// memory a pointer can be written to.
RfqStatus rfq_compile_to_device(const char *schedule_json, const char *device_config, char **json);

// Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
// unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
// the TCP socket of an emulated rack.
//
// `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
// handle to close with `rfq_spi_rack_close`; on failure it is null.
//
// # Safety
//
// `port` must be a zero-terminated string. `rack` must point to memory a pointer can be written
// to.
RfqStatus rfq_spi_rack_connect(const char *port, uint32_t timeout_ms, struct RfqSpiRack **rack);

// Closes a connection and frees its handle. What the rack outputs stays as it is. Passing
// null does nothing.
//
// # Safety
//
// `rack` must be null or a handle from `rfq_spi_rack_connect` that was not closed before.
void rfq_spi_rack_close(struct RfqSpiRack *rack);

// Writes the firmware version of the controller to `*text`, as plain text. Free it with
// `rfq_free_string`.
//
// # Safety
//
// `rack` must be an open handle. `text` must point to memory a pointer can be written to.
RfqStatus rfq_spi_rack_get_firmware_version(struct RfqSpiRack *rack, char **text);

// Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
//
// # Safety
//
// `rack` must be an open handle. `temperature` must point to memory a double can be written to.
RfqStatus rfq_spi_rack_get_temperature(struct RfqSpiRack *rack, double *temperature);

// Writes the positive and the negative battery voltage, in volts, to `*positive` and
// `*negative`.
//
// # Safety
//
// `rack` must be an open handle. `positive` and `negative` must each point to memory a double
// can be written to.
RfqStatus rfq_spi_rack_get_battery_voltages(struct RfqSpiRack *rack,
                                            double *positive,
                                            double *negative);

// Says that the module at `address`, 1 to 15, is of `module_type`, `S4g` or `D5a`, and reads
// its DACs. Nothing they output changes. A module is added before its DACs are used.
//
// # Safety
//
// `rack` must be an open handle. `module_type` must be a zero-terminated string.
RfqStatus rfq_spi_rack_add_spi_module(struct RfqSpiRack *rack,
                                      uint8_t address,
                                      const char *module_type);

// Writes the modules that were added to `*json`: an object from address to `S4g` or `D5a`.
// Free it with `rfq_free_string`.
//
// # Safety
//
// `rack` must be an open handle. `json` must point to memory a pointer can be written to.
RfqStatus rfq_spi_rack_get_modules(struct RfqSpiRack *rack, char **json);

// Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
// must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
// done.
//
// # Safety
//
// `rack` must be an open handle.
RfqStatus rfq_spi_rack_set_current(struct RfqSpiRack *rack,
                                   uint8_t module,
                                   uint8_t dac,
                                   double current);

// Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
//
// # Safety
//
// `rack` must be an open handle. `current` must point to memory a double can be written to.
RfqStatus rfq_spi_rack_get_current(struct RfqSpiRack *rack,
                                   uint8_t module,
                                   uint8_t dac,
                                   double *current);

// Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
// be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
//
// # Safety
//
// `rack` must be an open handle.
RfqStatus rfq_spi_rack_set_voltage(struct RfqSpiRack *rack,
                                   uint8_t module,
                                   uint8_t dac,
                                   double voltage);

// Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
//
// # Safety
//
// `rack` must be an open handle. `voltage` must point to memory a double can be written to.
RfqStatus rfq_spi_rack_get_voltage(struct RfqSpiRack *rack,
                                   uint8_t module,
                                   uint8_t dac,
                                   double *voltage);

// Changes the span of a DAC to `span`, such as `range_max_bi` or `range_4V_bi`, keeping what
// it outputs. Fails if the span does not hold that.
//
// # Safety
//
// `rack` must be an open handle. `span` must be a zero-terminated string.
RfqStatus rfq_spi_rack_set_span(struct RfqSpiRack *rack,
                                uint8_t module,
                                uint8_t dac,
                                const char *span);

// Writes the name of the span of a DAC to `*text`, as plain text. Free it with
// `rfq_free_string`.
//
// # Safety
//
// `rack` must be an open handle. `text` must point to memory a pointer can be written to.
RfqStatus rfq_spi_rack_get_span(struct RfqSpiRack *rack, uint8_t module, uint8_t dac, char **text);

// Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
//
// # Safety
//
// `rack` must be an open handle. `stepsize` must point to memory a double can be written to.
RfqStatus rfq_spi_rack_get_stepsize(struct RfqSpiRack *rack,
                                    uint8_t module,
                                    uint8_t dac,
                                    double *stepsize);

// Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
// `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
// to cross the widest span of the module is taken for a mistake, and refused.
//
// # Safety
//
// `rack` must be an open handle.
RfqStatus rfq_spi_rack_set_ramp(struct RfqSpiRack *rack,
                                uint8_t module,
                                uint8_t dac,
                                double rate,
                                double max_step);

// Makes a DAC go to each new value at once, which is how a DAC starts.
//
// # Safety
//
// `rack` must be an open handle.
RfqStatus rfq_spi_rack_clear_ramp(struct RfqSpiRack *rack, uint8_t module, uint8_t dac);

// Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
//
// # Safety
//
// `rack` must be an open handle. `rate` and `max_step` must each point to memory a double can
// be written to.
RfqStatus rfq_spi_rack_get_ramp(struct RfqSpiRack *rack,
                                uint8_t module,
                                uint8_t dac,
                                double *rate,
                                double *max_step);

// Sets every DAC of every module that was added to 0, each by its ramp if it has one.
//
// # Safety
//
// `rack` must be an open handle.
RfqStatus rfq_spi_rack_set_dacs_zero(struct RfqSpiRack *rack);

// Writes a handle to what stops the ramps of a rack to `*control`. Free it with
// `rfq_ramp_control_free`; on failure it is null.
//
// Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
// holds it until it is done. The control is then used from another thread.
//
// # Safety
//
// `rack` must be an open handle. `control` must point to memory a pointer can be written to.
RfqStatus rfq_spi_rack_get_ramp_control(struct RfqSpiRack *rack, struct RfqRampControl **control);

// Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
// on, and the call that ramps returns `RFQ_STOPPED`. `rfq_spi_rack_set_dacs_zero` is stopped
// as a whole. Does nothing if no ramp is under way.
//
// # Safety
//
// `control` must be a handle from `rfq_spi_rack_get_ramp_control` that was not freed.
RfqStatus rfq_ramp_control_stop(const struct RfqRampControl *control);

// Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
// that has a ramp, or `rfq_spi_rack_set_dacs_zero`.
//
// # Safety
//
// `control` must be a handle from `rfq_spi_rack_get_ramp_control` that was not freed.
// `is_ramping` must point to memory a bool can be written to.
RfqStatus rfq_ramp_control_is_ramping(const struct RfqRampControl *control, bool *is_ramping);

// Frees a handle from `rfq_spi_rack_get_ramp_control`. Passing null does nothing.
//
// # Safety
//
// `control` must be null or a handle from `rfq_spi_rack_get_ramp_control` that was not freed
// before, and that no other thread is using.
void rfq_ramp_control_free(struct RfqRampControl *control);

// Frees a string this library returned. Passing null does nothing.
//
// # Safety
//
// `text` must be null or a string returned by a function of this library through an output
// parameter, and not freed before.
void rfq_free_string(char *text);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* RFQONTROL_H */
