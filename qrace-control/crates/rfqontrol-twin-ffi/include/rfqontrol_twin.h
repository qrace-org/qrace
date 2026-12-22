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
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#ifndef RFQ_FORMAT_DEFINED
#define RFQ_FORMAT_DEFINED
/* How the text of a document is written. Defined alike in rfqontrol.h and rfqontrol_twin.h. */
typedef enum RfqFormat {
  RFQ_FORMAT_JSON = 0,
  RFQ_FORMAT_YAML = 1,
  RFQ_FORMAT_TOML = 2,
} RfqFormat;
#endif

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

// The type of a module of a twin's cluster.
typedef enum RfqTwinModuleType {
  RFQ_TWIN_QCM = 0,
  RFQ_TWIN_QCM_RF = 1,
  RFQ_TWIN_QRM = 2,
  RFQ_TWIN_QRM_RF = 3,
  RFQ_TWIN_QTM = 4,
} RfqTwinModuleType;

// A running twin: its cluster and SPI racks, until `rfq_twin_stop`.
typedef struct RfqTwin RfqTwin;

// A chip, checked: each value in its range, and its names matching.
typedef struct RfqTwinChip RfqTwinChip;

// How the instruments are wired to a chip, checked as far as it can be without the chip and the
// cluster, which starting a twin checks.
typedef struct RfqTwinWiring RfqTwinWiring;

// A module of a twin's cluster, in a slot.
typedef struct RfqTwinModule {
  uint32_t slot;
  enum RfqTwinModuleType module_type;
} RfqTwinModule;

// How a twin is started. Zeros and nulls are the defaults.
typedef struct RfqTwinOptions {
  // The name the wiring gives the cluster; `cluster` if null.
  const char *cluster;
  // The cluster's local port; 0 picks a free one.
  uint16_t port;
  // What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
  const uint64_t *seed;
  // `module_count` modules, each in a slot the wiring would give another module. Each other
  // slot the wiring names gets the module it needs.
  const struct RfqTwinModule *modules;
  size_t module_count;
  // The answer to `*IDN?`; that of a cluster if null.
  const char *idn;
} RfqTwinOptions;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
// others, each of its type and in its range, and that its names match.
//
// On success `*chip` is a handle to free with `rfq_twin_chip_free`; on failure it is null.
//
// # Safety
//
// `text` must be a zero-terminated string, `format` one of `RfqFormat`, and `chip` must point to
// memory a pointer can be written to.
RfqTwinStatus rfq_twin_chip_read(const char *text, RfqFormat format, struct RfqTwinChip **chip);

// Writes a chip to `*json`, every attribute of it set. Free it with `rfq_twin_free_string`.
//
// # Safety
//
// `chip` must be a handle of a chip, and `json` must point to memory a pointer can be written to.
RfqTwinStatus rfq_twin_chip_to_json(const struct RfqTwinChip *chip, char **json);

// Frees a chip. Passing null does nothing.
//
// # Safety
//
// `chip` must be null or a handle that was not freed before.
void rfq_twin_chip_free(struct RfqTwinChip *chip);

// Reads a wiring from text of a format, as `rfq_twin_chip_read` reads a chip. Its values are
// checked as far as they can be without the chip and the cluster, which starting a twin checks.
// Free it with `rfq_twin_wiring_free`.
//
// # Safety
//
// As for `rfq_twin_chip_read`.
RfqTwinStatus rfq_twin_wiring_read(const char *text,
                                   RfqFormat format,
                                   struct RfqTwinWiring **wiring);

// Writes a wiring to `*json`. Free it with `rfq_twin_free_string`.
//
// # Safety
//
// `wiring` must be a handle of a wiring, and `json` must point to memory a pointer can be written
// to.
RfqTwinStatus rfq_twin_wiring_to_json(const struct RfqTwinWiring *wiring, char **json);

// Frees a wiring. Passing null does nothing.
//
// # Safety
//
// `wiring` must be null or a handle that was not freed before.
void rfq_twin_wiring_free(struct RfqTwinWiring *wiring);

// Starts a twin of a chip and the wiring of the instruments to it, on free local ports, and
// writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
// be freed once it returns.
//
// `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
// that does not fit the wiring, are `RFQ_TWIN_INVALID_INPUT`.
//
// # Safety
//
// `chip` and `wiring` must be handles of their types. `options` must be null or point to options
// whose strings are null or zero-terminated, whose `seed` is null or points to a number, whose
// `modules` points to `module_count` modules, and whose module types are each one of
// `RfqTwinModuleType`. `twin` must point to memory a pointer can be written to.
RfqTwinStatus rfq_twin_start(const struct RfqTwinChip *chip,
                             const struct RfqTwinWiring *wiring,
                             const struct RfqTwinOptions *options,
                             struct RfqTwin **twin);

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
