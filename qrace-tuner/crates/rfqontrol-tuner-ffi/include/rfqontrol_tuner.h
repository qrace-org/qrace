/*
 * This code is part of rfqontrol-tuner.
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

#ifndef RFQONTROL_TUNER_H
#define RFQONTROL_TUNER_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

// What a function did: `RFQ_TUNER_OK`, or why it failed, which `rfq_tuner_last_error_message` says.
enum RfqTunerStatus
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  RFQ_TUNER_OK = 0,
  // An instrument could not be reached, or the connection broke.
  RFQ_TUNER_CONNECTION_ERROR = 1,
  // An instrument did not answer in time.
  RFQ_TUNER_TIMEOUT = 2,
  // An instrument answered with something its protocol does not allow.
  RFQ_TUNER_PROTOCOL_ERROR = 3,
  // An instrument reported an error of its own.
  RFQ_TUNER_INSTRUMENT_ERROR = 4,
  // An instrument, or something asked of it, is not supported.
  RFQ_TUNER_UNSUPPORTED = 5,
  // The caller passed a value that cannot be used.
  RFQ_TUNER_INVALID_INPUT = 6,
  // A fault in rfqontrol-tuner itself.
  RFQ_TUNER_INTERNAL_ERROR = 7,
  // The caller stopped what was being done before it was done.
  RFQ_TUNER_STOPPED = 8,
  // A file could not be read or written.
  RFQ_TUNER_IO_ERROR = 9,
  // An analysis could not find what it looks for.
  RFQ_TUNER_ANALYSIS_FAILED = 10,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum RfqTunerStatus RfqTunerStatus;
#else
typedef int32_t RfqTunerStatus;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// A calibration session: the device state, and the clusters it opened.
typedef struct RfqTunerSession RfqTunerSession;

// Told, with `context`, as each node of a tune starts and ends: `event` is JSON, valid during the call.
typedef void (*RfqTunerProgress)(const char *event, void *context);

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// The reason the calling thread's last call failed. It is never null, and the library owns it: do not free
// it. It is valid until the thread next calls the library, and a call that succeeds leaves it as it was.
const char *rfq_tuner_last_error_message(void);

// Frees a string the library returned. Null is ignored.
//
// # Safety
//
// `text` is null, or a string an output of this library returned that is not yet freed.
void rfq_tuner_free_string(char *text);

// Opens a session from its JSON, connecting to each cluster: see `SessionConfig::from_json`. The session is
// the caller's, to close with `rfq_tuner_close`.
//
// # Safety
//
// `session_json` is a zero-terminated string; `session` can be written to.
RfqTunerStatus rfq_tuner_open(const char *session_json,
                              struct RfqTunerSession **session);

// Closes a session and frees it. Null is ignored.
//
// # Safety
//
// `session` is null, or a session `rfq_tuner_open` gave that is not yet closed and is not in use.
void rfq_tuner_close(struct RfqTunerSession *session);

// Runs `target` and the nodes it depends on, for each element not yet calibrated for them. `on_progress`,
// if not null, is told with `context` as each node starts, `{"event": "started", "node", "elements"}`,
// and ends, `{"event": "finished", "node", "fits"}`, on the calling thread.
//
// # Safety
//
// `session` is an open session; `target` is a zero-terminated string; `on_progress` is null or a
// function that may be called with `context` while this call lasts.
RfqTunerStatus rfq_tuner_tune(const struct RfqTunerSession *session,
                              const char *target,
                              RfqTunerProgress on_progress,
                              void *context);

// Runs one node for every qubit, or every coupler, calibrated or not, and gives each one's fits as JSON:
// `{"q06": {"fits": {"frequency": {"value": 6.5e9, "error": null}}}}`, or `{"q06": {"error":
// {"kind": "AnalysisFailed", "message": "..."}}}` for one that failed. A list is a fit `name[]`, its
// length, and a fit `name[i]` of each item. The text is the caller's, to free with `rfq_tuner_free_string`.
//
// # Safety
//
// `session` is an open session; `node` is a zero-terminated string; `fits_json` can be written to.
RfqTunerStatus rfq_tuner_run_node(const struct RfqTunerSession *session,
                                  const char *node,
                                  char **fits_json);

// Analyses a recorded dataset, the folder at `dataset_path`, for one element, with no instrument, and
// gives its fits as JSON: `{"frequency": {"value": 6.5e9, "error": null}}`. The text is the caller's, to
// free with `rfq_tuner_free_string`.
//
// # Safety
//
// `node`, `dataset_path` and `element` are zero-terminated strings; `fits_json` can be written to.
RfqTunerStatus rfq_tuner_analyse(const char *node,
                                 const char *dataset_path,
                                 const char *element,
                                 char **fits_json);

// The device state as tergite-tuner's `results.json`. The text is the caller's, to free with
// `rfq_tuner_free_string`.
//
// # Safety
//
// `session` is an open session; `json` can be written to.
RfqTunerStatus rfq_tuner_get_results(const struct RfqTunerSession *session, char **json);

// The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
// run the calibrated gates through rfqontrol. The text is the caller's, to free with
// `rfq_tuner_free_string`.
//
// # Safety
//
// `session` is an open session; `openpulse` can be written to.
RfqTunerStatus rfq_tuner_get_device_file(const struct RfqTunerSession *session, char **openpulse);

// Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
// `rfq_tuner_run_node`, before its next current: the call then returns `RFQ_TUNER_STOPPED`, and the
// couplers' currents are put back. It may be called from any thread, and from a progress callback. While
// neither runs, it does nothing. Null is ignored.
//
// # Safety
//
// `session` is null or an open session.
void rfq_tuner_stop(const struct RfqTunerSession *session);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* RFQONTROL_TUNER_H */
