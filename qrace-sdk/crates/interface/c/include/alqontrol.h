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

// How a circuit is drawn.
//
// Each option is set by a function of its own, so that an option added later is one more
// function, and a caller of the ones there are is not changed.
typedef struct AlqDrawOptions AlqDrawOptions;

// A quantum circuit: an OpenQASM 3 program, and what is added to it.
//
// A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
// of its place among the bits.
typedef struct AlqQuantumCircuit AlqQuantumCircuit;

// Qubits or bits declared under one name.
typedef struct AlqRegister {
  // Zero-terminated text the circuit owns, valid until the circuit is freed.
  const char *name;
  size_t size;
  // Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
  // `q[1]`. One declared without, as `qubit q;`, is `q`.
  bool is_indexed;
} AlqRegister;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Makes a circuit of `num_qubits` qubits in a register `q` and `num_clbits` bits in a register
// `c`, with the gates of `stdgates.inc`.
//
// On success `*circuit` is a handle to free with `alq_quantum_circuit_free`; on failure it is
// null. More than 65536 qubits, or as many bits, is `ALQ_INVALID_INPUT`.
//
// # Safety
//
// `circuit` must point to memory a pointer can be written to.
AlqStatus alq_quantum_circuit_new(size_t num_qubits,
                                  size_t num_clbits,
                                  struct AlqQuantumCircuit **circuit);

// Reads the circuit an OpenQASM 3 program is. All of the program is kept.
//
// On success `*circuit` is a handle to free with `alq_quantum_circuit_free`; on failure it is
// null.
//
// # Safety
//
// `qasm` must be zero-terminated text, and `circuit` must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_from_qasm(const char *qasm, struct AlqQuantumCircuit **circuit);

// Adds `size` qubits under a name. They are numbered after the qubits there are.
//
// # Safety
//
// `circuit` must be a handle of a circuit that nothing else is using, and `name`
// zero-terminated text.
AlqStatus alq_quantum_circuit_add_quantum_register(struct AlqQuantumCircuit *circuit,
                                                   size_t size,
                                                   const char *name);

// Adds `size` bits under a name. They are numbered after the bits there are.
//
// # Safety
//
// `circuit` must be a handle of a circuit that nothing else is using, and `name`
// zero-terminated text.
AlqStatus alq_quantum_circuit_add_classical_register(struct AlqQuantumCircuit *circuit,
                                                     size_t size,
                                                     const char *name);

// Applies a gate by its name: `U`, a gate of `stdgates.inc`, or one the program defines. It is
// what the `h`, `cx` and `rz` of a wrapper call.
//
// `params` are the angles of the gate, in radians, and `qubits` what it is on, in Qiskit's
// order: controls before targets. `rz` is `("rz", &phi, 1, &qubit, 1)`.
//
// # Safety
//
// `circuit` must be a handle of a circuit that nothing else is using, `name` zero-terminated
// text, `params` an array of `param_count` doubles and `qubits` one of `qubit_count` numbers.
// An array of none may be null.
AlqStatus alq_quantum_circuit_append(struct AlqQuantumCircuit *circuit,
                                     const char *name,
                                     const double *params,
                                     size_t param_count,
                                     const size_t *qubits,
                                     size_t qubit_count);

// Measures a qubit into a bit.
//
// # Safety
//
// `circuit` must be a handle of a circuit that nothing else is using.
AlqStatus alq_quantum_circuit_measure(struct AlqQuantumCircuit *circuit,
                                      size_t qubit,
                                      size_t clbit);

// Measures every qubit into a new register of bits, `meas`, after a barrier.
//
// # Safety
//
// `circuit` must be a handle of a circuit that nothing else is using.
AlqStatus alq_quantum_circuit_measure_all(struct AlqQuantumCircuit *circuit);

// Puts a qubit back to 0.
//
// # Safety
//
// `circuit` must be a handle of a circuit that nothing else is using.
AlqStatus alq_quantum_circuit_reset(struct AlqQuantumCircuit *circuit, size_t qubit);

// Keeps what is before it on these qubits apart from what is after it, in a drawing and when
// gates are merged. With no qubits, `qubit_count` 0, it is on all of them.
//
// # Safety
//
// `circuit` must be a handle of a circuit that nothing else is using, and `qubits` an array of
// `qubit_count` numbers, which may be null if there are none.
AlqStatus alq_quantum_circuit_barrier(struct AlqQuantumCircuit *circuit,
                                      const size_t *qubits,
                                      size_t qubit_count);

// Writes to `*num_qubits` how many qubits the circuit has.
//
// # Safety
//
// `circuit` must be a handle of a circuit, and `num_qubits` must point to memory a `size_t`
// can be written to.
AlqStatus alq_quantum_circuit_num_qubits(const struct AlqQuantumCircuit *circuit,
                                         size_t *num_qubits);

// Writes to `*num_clbits` how many bits the circuit has.
//
// # Safety
//
// `circuit` must be a handle of a circuit, and `num_clbits` must point to memory a `size_t`
// can be written to.
AlqStatus alq_quantum_circuit_num_clbits(const struct AlqQuantumCircuit *circuit,
                                         size_t *num_clbits);

// Writes the circuit as the text of an OpenQASM 3 program.
//
// On success `*qasm` is text to free with `alq_free_string`; on failure it is null.
//
// # Safety
//
// `circuit` must be a handle of a circuit, and `qasm` must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_to_qasm(const struct AlqQuantumCircuit *circuit, char **qasm);

// Frees a circuit. Passing null does nothing.
//
// # Safety
//
// `circuit` must be null or a handle of a circuit that was not freed before.
void alq_quantum_circuit_free(struct AlqQuantumCircuit *circuit);

// Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
//
// On success `*options` is a handle to free with `alq_draw_options_free`; on failure it is
// null.
//
// # Safety
//
// `options` must point to memory a pointer can be written to.
AlqStatus alq_draw_options_new(struct AlqDrawOptions **options);

// Sets the most characters a line has: a longer drawing goes on below, marked with `»` and
// `«`. A `fold` of -1 is for lines as long as the circuit.
//
// # Safety
//
// `options` must be a handle of draw options that nothing else is using.
AlqStatus alq_draw_options_set_fold(struct AlqDrawOptions *options, int32_t fold);

// Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
// a register of bits. Each line ends with a line break.
//
// `options` is null, or how to draw it. On success `*drawing` is text to free with
// `alq_free_string`; on failure it is null.
//
// # Safety
//
// `circuit` must be a handle of a circuit, `options` null or a handle of draw options, and
// `drawing` must point to memory a pointer can be written to.
AlqStatus alq_draw(const struct AlqQuantumCircuit *circuit,
                   const struct AlqDrawOptions *options,
                   char **drawing);

// Frees draw options. Passing null does nothing.
//
// # Safety
//
// `options` must be null or a handle of draw options that was not freed before.
void alq_draw_options_free(struct AlqDrawOptions *options);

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

// Writes to `*count` how many quantum registers the circuit has.
//
// # Safety
//
// `circuit` must be a handle of a circuit, and `count` must point to memory a `size_t` can be
// written to.
AlqStatus alq_quantum_circuit_get_qreg_count(const struct AlqQuantumCircuit *circuit,
                                             size_t *count);

// Writes to `*qreg` the quantum register at `index`, from 0. The registers are in the order
// of their qubits: those of a program that names hardware qubits come first, `$0` and up.
//
// # Safety
//
// `circuit` must be a handle of a circuit, and `qreg` must point to memory an `AlqRegister`
// can be written to.
AlqStatus alq_quantum_circuit_get_qreg(const struct AlqQuantumCircuit *circuit,
                                       size_t index,
                                       struct AlqRegister *qreg);

// Writes to `*count` how many classical registers the circuit has.
//
// # Safety
//
// `circuit` must be a handle of a circuit, and `count` must point to memory a `size_t` can be
// written to.
AlqStatus alq_quantum_circuit_get_creg_count(const struct AlqQuantumCircuit *circuit,
                                             size_t *count);

// Writes to `*creg` the classical register at `index`, from 0. The registers are in the order
// of their bits.
//
// # Safety
//
// `circuit` must be a handle of a circuit, and `creg` must point to memory an `AlqRegister`
// can be written to.
AlqStatus alq_quantum_circuit_get_creg(const struct AlqQuantumCircuit *circuit,
                                       size_t index,
                                       struct AlqRegister *creg);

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
