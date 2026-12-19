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

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// The message of the last failure on the calling thread, or an empty string.
//
// The library owns the string: do not free it. It is valid until the calling thread next
// calls a function of this library. Never null.
const char *rfq_last_error_message(void);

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

// Readies a sequencer to start. Its acquisitions are cleared.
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
// thresholded acquisition; one nothing was acquired for is `null`. Call it after
// `rfq_qblox_wait_done`. Free `*json` with `rfq_free_string`.
//
// # Safety
//
// `cluster` must be an open handle. `instructions_json` must be a zero-terminated string.
// `json` must point to memory a pointer can be written to.
RfqStatus rfq_qblox_get_results(struct RfqQbloxCluster *cluster,
                                const char *instructions_json,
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
