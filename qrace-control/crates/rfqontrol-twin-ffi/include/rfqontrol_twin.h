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

#ifndef RFQONTROL_TWIN_H
#define RFQONTROL_TWIN_H

#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>

// The text of a chip or a wiring is JSON.
#define RFQ_TWIN_FORMAT_JSON 0

// The text of a chip or a wiring is YAML.
#define RFQ_TWIN_FORMAT_YAML 1

// The text of a chip or a wiring is TOML.
#define RFQ_TWIN_FORMAT_TOML 2

// What a call came to. Anything but `RFQ_TWIN_OK` is a failure.
enum RfqTwinStatus
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  RFQ_TWIN_OK = 0,
  // The caller passed a value that cannot be used: a chip, a wiring or an option the twin
  // refuses, or a null pointer.
  RFQ_TWIN_INVALID_INPUT = 1,
  // An instrument of the twin could not listen on a port.
  RFQ_TWIN_LISTEN_ERROR = 2,
  // A fault in the twin itself.
  RFQ_TWIN_INTERNAL_ERROR = 3,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum RfqTwinStatus RfqTwinStatus;
#else
typedef int32_t RfqTwinStatus;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// A running twin: its cluster and SPI racks, until `rfq_twin_stop`.
typedef struct RfqTwin RfqTwin;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Starts a twin on free local ports, from the text of its chip and its wiring, and writes its
// handle to `*twin`, or null if it fails.
//
// `options` is null or a JSON object, each field of which may be left out: `format` of the text
// (`json`, `yaml` or `toml`, the default), `cluster`, the name the wiring gives the cluster
// (`cluster`), `port`, the cluster's (0, a free one), `seed`, what the noise starts from in place
// of the chip's `noise_seed`, `modules`, a type (`qcm`, `qcm-rf`, `qrm`, `qrm-rf`, `qtm`) by slot
// for slots the wiring would give another, and `idn`, the answer to `*IDN?`.
//
// # Safety
//
// `chip` and `wiring` must be zero-terminated strings, and `options` null or one. `twin` must
// point to memory a pointer can be written to.
RfqTwinStatus rfq_twin_start(const char *chip,
                             const char *wiring,
                             const char *options,
                             struct RfqTwin **twin);

// Reads the text of a chip, in a format (`RFQ_TWIN_FORMAT_*`), and writes it to `*json` as the
// JSON a chip is checked and started from, every attribute of it set. The chip is checked as it is
// read. Free the string with `rfq_twin_free_string`.
//
// # Safety
//
// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
// to.
RfqTwinStatus rfq_twin_read_chip(const char *text, int format, char **json);

// Reads the text of a wiring, as `rfq_twin_read_chip` reads a chip's. Its values are checked as
// far as they can be without the chip and the cluster, which starting a twin checks.
//
// # Safety
//
// `text` must be a zero-terminated string. `json` must point to memory a pointer can be written
// to.
RfqTwinStatus rfq_twin_read_wiring(const char *text, int format, char **json);

// Checks the JSON of a chip: that it has the attributes of a chip and no others, each of its type,
// and each value in its range.
//
// # Safety
//
// `chip` must be a zero-terminated string.
RfqTwinStatus rfq_twin_check_chip(const char *chip);

// Checks the JSON of a wiring, as `rfq_twin_check_chip` checks a chip's, as far as it can be
// without the chip and the cluster.
//
// # Safety
//
// `wiring` must be a zero-terminated string.
RfqTwinStatus rfq_twin_check_wiring(const char *wiring);

// Writes the twin's addresses to `*json`: `cluster`, the cluster's as `HOST:PORT`, and `racks`,
// each SPI rack's by name as `socket://HOST:PORT`, which a program connects to as to real
// instruments. Free it with `rfq_twin_free_string`.
//
// # Safety
//
// `twin` must be a handle of a running twin. `json` must point to memory a pointer can be
// written to.
RfqTwinStatus rfq_twin_get_addresses(const struct RfqTwin *twin, char **json);

// Stops a twin: its instruments stop listening, and the handle is freed. Passing null does
// nothing.
//
// # Safety
//
// `twin` must be null or a handle of a running twin, not used again.
void rfq_twin_stop(struct RfqTwin *twin);

// The message of the last failure on the calling thread, or an empty string.
//
// The library owns the string: do not free it. It is valid until the calling thread next calls a
// function of this library. Never null.
const char *rfq_twin_last_error_message(void);

// Frees a string this library returned. Passing null does nothing.
//
// # Safety
//
// `text` must be null or a string a function of this library returned through an output
// parameter, not freed before.
void rfq_twin_free_string(char *text);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* RFQONTROL_TWIN_H */
