/*
 * This code is part of alqontrol.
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

#ifndef ALQONTROL_H
#define ALQONTROL_H

#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

// What a call came to. Anything but `ALQ_OK` is a failure.
//
// The numbers are those of rfqontrol's `RfqStatus`, which has more of them: alqontrol has no
// instrument to fail.
enum AlqStatus
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  ALQ_OK = 0,
  // What is asked is not supported: a statement that is not simulated yet, or a circuit of
  // more qubits than fit in memory.
  ALQ_UNSUPPORTED = 5,
  // The caller passed a value that cannot be used.
  ALQ_INVALID_INPUT = 6,
  // A fault in alqontrol itself.
  ALQ_INTERNAL_ERROR = 7,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum AlqStatus AlqStatus;
#else
typedef int32_t AlqStatus;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// The message of the last failure on the calling thread, or an empty string if it has had
// none: the kind of the failure, its line and column if it is in a program, and what is wrong.
//
// The library owns the string: do not free it. It is valid until the next call of the calling
// thread that fails. Never null.
const char *alq_last_error_message(void);

// The kind of the last failure on the calling thread: the status its call returned, or
// `ALQ_OK` if the thread has had no failure.
AlqStatus alq_last_error_kind(void);

// The line of the program that the last failure on the calling thread is in, from 1, or 0 if
// the failure is not at a place in a program.
uint32_t alq_last_error_line(void);

// The column of the program that the last failure on the calling thread is at, from 1 and in
// characters, or 0 as `alq_last_error_line` is.
uint32_t alq_last_error_column(void);

// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
// indented by four spaces. Comments are not kept.
//
// On success `*formatted` is text to free with `alq_free_string`; on failure it is null.
//
// # Safety
//
// `qasm` must be zero-terminated text, and `formatted` must point to memory a pointer can be
// written to.
AlqStatus alq_format_qasm(const char *qasm, char **formatted);

// Frees text this library gave through an output argument. Passing null does nothing.
//
// # Safety
//
// `text` must be null or text this library gave through an output argument, and not freed
// before.
void alq_free_string(char *text);

// The version of the library, as `2026.12.0`: a year, a month and a patch.
//
// The library owns the string: do not free it. Never null.
const char *alq_version(void);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* ALQONTROL_H */
