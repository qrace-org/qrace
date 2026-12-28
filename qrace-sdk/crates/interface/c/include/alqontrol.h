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

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// What a call came to. Anything but ALQ_OK is a failure.
//
// The numbers are those of rfqontrol's RfqStatus, which has more of them: alqontrol has no
// instrument to fail.
enum AlqStatus
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  ALQ_OK = 0,
  // A server could not be reached, or the connection broke.
  ALQ_CONNECTION_ERROR = 1,
  // A server did not answer in time.
  ALQ_TIMEOUT = 2,
  // A server or a quantum computer reported a failure of its own, such as a job that failed.
  ALQ_BACKEND_ERROR = 4,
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

// Which qubits a layer of an ansatz ties together, each pair with a cx.
typedef enum AlqEntanglement {
  // Each qubit with the next, the last pair first. It gives the same as
  // ALQ_ENTANGLEMENT_FULL, with fewer gates.
  ALQ_ENTANGLEMENT_REVERSE_LINEAR = 0,
  // Each qubit with the next, the first pair first.
  ALQ_ENTANGLEMENT_LINEAR = 1,
  // The last qubit with the first, and then as ALQ_ENTANGLEMENT_LINEAR.
  ALQ_ENTANGLEMENT_CIRCULAR = 2,
  // Each qubit with every one after it.
  ALQ_ENTANGLEMENT_FULL = 3,
} AlqEntanglement;

// How far a job is.
typedef enum AlqJobStatus {
  // It waits for its turn.
  ALQ_JOB_QUEUED = 0,
  ALQ_JOB_RUNNING = 1,
  // It ran, and what it measured can be read.
  ALQ_JOB_DONE = 2,
  ALQ_JOB_CANCELLED = 3,
  ALQ_JOB_FAILED = 4,
} AlqJobStatus;

// The page a drawing is made for.
typedef enum AlqTheme {
  // Dark lines on white.
  ALQ_THEME_LIGHT = 0,
  // Light lines on near black.
  ALQ_THEME_DARK = 1,
} AlqTheme;

// A quantum computer that a server knows.
typedef struct AlqBackend AlqBackend;

// The quantum computers a server knew when it was asked.
typedef struct AlqBackends AlqBackends;

// Circuits to be sent as one job.
typedef struct AlqCircuits AlqCircuits;

// A count for each key, in the order of the keys as text: how many shots measured each value
// of the bits, or how many of each operation a circuit has.
typedef struct AlqCounts AlqCounts;

// How a circuit is drawn.
//
// Each option is set by a function of its own, so that an option added later is one more
// function, and a caller of the ones there are is not changed.
typedef struct AlqDrawOptions AlqDrawOptions;

// A circuit fitted to a device, and where its qubits are.
typedef struct AlqFittedCircuit AlqFittedCircuit;

// How fast the value of an observable grows with each parameter of a circuit: a number a
// parameter.
typedef struct AlqGradient AlqGradient;

// How counts are drawn as SVG. Each option is set by a function of its own.
typedef struct AlqHistogramOptions AlqHistogramOptions;

// The instructions of a circuit, or of one side of an if, in the order they are done.
typedef struct AlqInstructions AlqInstructions;

// Circuits that were sent to a quantum computer.
typedef struct AlqJob AlqJob;

// What the circuits of a job measured.
typedef struct AlqJobResult AlqJobResult;

// How a circuit is drawn as LaTeX. Each option is set by a function of its own.
typedef struct AlqLatexOptions AlqLatexOptions;

// What each bit of a circuit was measured as in every shot, by the name of the bit.
typedef struct AlqMeasuredBits AlqMeasuredBits;

// What some qubits of a state were measured as, and the state after that.
typedef struct AlqMeasuredState AlqMeasuredState;

// How noisy the qubits of a simulation are. Each kind of noise is set by a function of its
// own.
//
// A chance is from 0 to 1. What is set is checked when a circuit is simulated with it.
typedef struct AlqNoiseModel AlqNoiseModel;

// A server that knows some quantum computers, and the token or the key it is asked with.
typedef struct AlqProvider AlqProvider;

// A quantum circuit: an OpenQASM 3 program, and what is added to it.
//
// A qubit is the number of its place among the qubits of the circuit, from 0, and a bit that
// of its place among the bits.
typedef struct AlqQuantumCircuit AlqQuantumCircuit;

// How the circuits of a job are run.
typedef struct AlqRunOptions AlqRunOptions;

// What is asked of a simulation.
//
// Each option is set by a function of its own, so that an option added later is one more
// function, and a caller of the ones there are is not changed.
typedef struct AlqSimulationOptions AlqSimulationOptions;

// What a simulation gives: its counts, and the shots and the seed it ran with.
typedef struct AlqSimulationResult AlqSimulationResult;

// A sum of Pauli strings, each with a number: ZZ + 0.5 * XI.
//
// A string has a letter a qubit, I, X, Y or Z, with qubit 0 last, as the bits of a
// count's key are and as Qiskit writes one.
typedef struct AlqSparsePauliOp AlqSparsePauliOp;

// The state of the qubits of a circuit: an amplitude for each value they can have.
typedef struct AlqStatevector AlqStatevector;

// How a circuit is drawn as SVG. Each option is set by a function of its own.
typedef struct AlqSvgOptions AlqSvgOptions;

// A device, as the transpiler sees it.
typedef struct AlqTarget AlqTarget;

// How a circuit is fitted to a device. Each option is set by a function of its own.
typedef struct AlqTranspileOptions AlqTranspileOptions;

// A complex number: a real and an imaginary part.
typedef struct AlqComplex {
  double re;
  double im;
} AlqComplex;

// What a server says of a quantum computer.
typedef struct AlqBackendInfo {
  // Zero-terminated text the backend owns, valid until it is freed, as are the two below.
  const char *name;
  const char *version;
  // What its owners say of it, or empty text.
  const char *description;
  size_t num_qubits;
  bool is_online;
  bool is_simulator;
} AlqBackendInfo;

// One key and its count: a value of the bits and how many shots measured it, or the name of
// an operation and how many of it a circuit has.
typedef struct AlqCount {
  // A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
  // a register last, and the registers apart by a space, the first register last.
  // Zero-terminated text the counts own, valid until the counts are freed.
  const char *key;
  uint64_t count;
} AlqCount;

// One Pauli string of an observable, and the number it is multiplied by.
typedef struct AlqPauliTerm {
  // Zero-terminated text the observable owns, valid until the observable is freed.
  const char *label;
  double coefficient;
} AlqPauliTerm;

// Qubits or bits declared under one name.
typedef struct AlqRegister {
  // Zero-terminated text the circuit owns, valid until the circuit is freed.
  const char *name;
  size_t size;
  // Whether it is declared with a size, as qubit[2] q;, so that its members are q[0] and
  // q[1]. One declared without, as qubit q;, is q.
  bool is_indexed;
} AlqRegister;

// Two qubits of a device that a gate can be on, whichever is the first.
typedef struct AlqCoupling {
  size_t qubit1;
  size_t qubit2;
} AlqCoupling;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Makes the Fourier transform of a state of num_qubits qubits: the amplitude of each number
// y becomes the sum of e^(2πi·x·y/N)/√N times the amplitude of x, over all N numbers
// x. Its inverse undoes it. More than 1024 qubits are ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// circuit must point to memory a pointer can be written to.
AlqStatus alq_qft(size_t num_qubits, struct AlqQuantumCircuit **circuit);

// Makes the circuit that estimates the phase of unitary, on qubits in a state that it turns
// by a part φ of a whole turn and changes in no other way.
//
// The first num_evaluation_qubits qubits are measured afterwards: the number they make,
// divided by 2^num_evaluation_qubits, is φ, or most likely one of the two nearest to it.
// The qubits of unitary follow them. More than 30 evaluation qubits are ALQ_INVALID_INPUT,
// and so is a unitary that is not of gates only. More than 900,000 gates of it are
// ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// unitary must be a handle of a circuit, and circuit must point to memory a pointer can be
// written to.
AlqStatus alq_phase_estimation(size_t num_evaluation_qubits,
                               const struct AlqQuantumCircuit *unitary,
                               struct AlqQuantumCircuit **circuit);

// Makes the circuit that turns the sign of the amplitude of each marked value, and of no
// other: what alq_grover_operator looks for. A value is written as a key of counts is, qubit
// 0 last: 011. More than 400,000 digits together are ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// marked_states must point to marked_state_count pointers to zero-terminated text, and
// circuit to memory a pointer can be written to.
AlqStatus alq_grover_oracle(const char *const *marked_states,
                            size_t marked_state_count,
                            struct AlqQuantumCircuit **circuit);

// Makes one step of a search: oracle, and then what turns the state about the one the search
// starts from. That is what state_preparation makes of qubits at 0, or every value alike if
// it is null.
//
// The search is the start, and then this step as many times as alq_optimal_num_iterations
// says. A circuit that is not of gates only is ALQ_INVALID_INPUT.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// oracle must be a handle of a circuit, state_preparation null or a handle of one, and
// circuit must point to memory a pointer can be written to.
AlqStatus alq_grover_operator(const struct AlqQuantumCircuit *oracle,
                              const struct AlqQuantumCircuit *state_preparation,
                              struct AlqQuantumCircuit **circuit);

// Writes to *num_iterations how many steps of a search make a marked value most likely to be
// measured, where num_solutions of the values of num_qubits qubits are marked and the
// search starts from every value alike. More steps than this make it less likely again.
//
// More than 52 qubits are ALQ_UNSUPPORTED.
//
// num_iterations must point to memory a uint32_t can be written to.
AlqStatus alq_optimal_num_iterations(uint64_t num_solutions,
                                     size_t num_qubits,
                                     uint32_t *num_iterations);

// Makes an ansatz of ry on each qubit, reps times followed by a layer of cx and ry
// again. It has real amplitudes only.
//
// Its parameters are theta_0, theta_1 and on, in the order of the gates: reps + 1 for
// each qubit. An ansatz of more than 100,000 gates is ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// entanglement must be one of AlqEntanglement, and circuit must point to memory a
// pointer can be written to.
AlqStatus alq_real_amplitudes(size_t num_qubits,
                              enum AlqEntanglement entanglement,
                              size_t reps,
                              struct AlqQuantumCircuit **circuit);

// Makes an ansatz as alq_real_amplitudes does, with an rz on each qubit after each layer
// of ry: 2 * (reps + 1) parameters for each qubit.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// entanglement must be one of AlqEntanglement, and circuit must point to memory a
// pointer can be written to.
AlqStatus alq_efficient_su2(size_t num_qubits,
                            enum AlqEntanglement entanglement,
                            size_t reps,
                            struct AlqQuantumCircuit **circuit);

// Makes the ansatz of QAOA for a cost to make the least: every value alike, and then reps
// times the evolution under the cost, e^(-i·gamma·C), and an rx(2·beta) on each qubit.
//
// Its parameters are beta_0, beta_1 and on, and then gamma_0 and on. The strings of a
// cost that do not commute are done one after the other. An ansatz of more than 100,000 gates
// is ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// cost_operator must be a handle of an observable, and circuit must point to memory a
// pointer can be written to.
AlqStatus alq_qaoa_ansatz(const struct AlqSparsePauliOp *cost_operator,
                          size_t reps,
                          struct AlqQuantumCircuit **circuit);

// Makes the circuit that adds a number to another: b becomes a + b, and a stays. Its
// inverse subtracts.
//
// The registers are a and b, of num_state_qubits each with the lowest bit first, then
// carry, one qubit that is flipped where the sum is too large for b, and helper, one
// qubit that has to be 0 and is 0 again after. More than 10,000 qubits a number are
// ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// circuit must point to memory a pointer can be written to.
AlqStatus alq_adder(size_t num_state_qubits, struct AlqQuantumCircuit **circuit);

// Makes the circuit that multiplies two numbers: product becomes a * b, and a and b
// stay.
//
// The registers are a and b, of num_state_qubits each with the lowest bit first, then
// product, twice as long, and helper, one qubit. The last two have to be 0, and helper
// is 0 again after. More than 128 qubits a number are ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// circuit must point to memory a pointer can be written to.
AlqStatus alq_multiplier(size_t num_state_qubits, struct AlqQuantumCircuit **circuit);

// Makes the circuit that gives qubits at 0 a state. amplitudes has an amplitude for each
// value of the qubits, as alq_statevector_get_amplitudes gives them.
//
// The squares of their sizes add up to 1, or they are ALQ_INVALID_INPUT. A state of more
// than 16 qubits is ALQ_UNSUPPORTED.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// amplitudes must point to amplitude_count numbers, and circuit to memory a pointer can
// be written to.
AlqStatus alq_prepare_state(const struct AlqComplex *amplitudes,
                            size_t amplitude_count,
                            struct AlqQuantumCircuit **circuit);

// Writes to *info what the server said of the backend when it was asked for it.
//
// backend must be a handle of a backend, and info must point to memory an AlqBackendInfo can
// be written to.
AlqStatus alq_backend_get_info(const struct AlqBackend *backend, struct AlqBackendInfo *info);

// Asks the server for the gates of the backend and the qubits it couples, as its latest
// calibration has them: what to transpile a circuit to before it is run.
//
// On success *target is a handle to free with alq_target_free; on failure it is null.
//
// backend must be a handle of a backend, and target must point to memory a pointer can be
// written to.
AlqStatus alq_backend_get_target(const struct AlqBackend *backend, struct AlqTarget **target);

// Makes a list of circuits, empty, to be sent as one job.
//
// On success *circuits is a handle to free with alq_circuits_free; on failure it is null.
//
// circuits must point to memory a pointer can be written to.
AlqStatus alq_circuits_new(struct AlqCircuits **circuits);

// Adds a copy of a circuit to the end of the list.
//
// circuits must be a handle of a list of circuits that nothing else uses meanwhile, and
// circuit a handle of a circuit.
AlqStatus alq_circuits_add(struct AlqCircuits *circuits, const struct AlqQuantumCircuit *circuit);

// Makes the options of a job: 1024 shots.
//
// On success *options is a handle to free with alq_run_options_free; on failure it is null.
//
// options must point to memory a pointer can be written to.
AlqStatus alq_run_options_new(struct AlqRunOptions **options);

// Sets how many times each circuit is run.
//
// options must be a handle of options that nothing else uses meanwhile.
AlqStatus alq_run_options_set_shots(struct AlqRunOptions *options, uint64_t shots);

// Sends circuits to be run, as one job, without waiting for it. options may be null for the
// default ones.
//
// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does
// not couple: a circuit of several qubits is best transpiled to alq_backend_get_target first.
//
// On success *job is a handle to free with alq_job_free; on failure it is null.
//
// backend must be a handle of a backend, circuits one of a list of circuits, options null or
// a handle of options, and job must point to memory a pointer can be written to.
AlqStatus alq_backend_run(const struct AlqBackend *backend,
                          const struct AlqCircuits *circuits,
                          const struct AlqRunOptions *options,
                          struct AlqJob **job);

// Frees a backend. Passing null does nothing.
//
// backend must be null or a handle of a backend that was not freed before.
void alq_backend_free(struct AlqBackend *backend);

// Frees a list of circuits, and not the circuits it was given. Passing null does nothing.
//
// circuits must be null or a handle of a list of circuits that was not freed before.
void alq_circuits_free(struct AlqCircuits *circuits);

// Frees the options of a job. Passing null does nothing.
//
// options must be null or a handle of options that was not freed before.
void alq_run_options_free(struct AlqRunOptions *options);

// Makes a circuit of num_qubits qubits in a register q and num_clbits bits in a register
// c, with the gates of stdgates.inc.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null. More than 65536 qubits, or as many bits, is ALQ_INVALID_INPUT.
//
// circuit must point to memory a pointer can be written to.
AlqStatus alq_quantum_circuit_new(size_t num_qubits,
                                  size_t num_clbits,
                                  struct AlqQuantumCircuit **circuit);

// Reads the circuit an OpenQASM 3 program is. All of the program is kept. An OpenQASM 2 program
// is read too, converted first as alq_convert_qasm2 converts one.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// qasm must be zero-terminated text, and circuit must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_from_qasm(const char *qasm, struct AlqQuantumCircuit **circuit);

// Reads the circuit of an OpenQASM 3 program in a file. A file the program includes is read
// from beside it, and its statements are part of the circuit.
//
// path is where the file is, as UTF-8 text. On success *circuit is a handle to free with
// alq_quantum_circuit_free; on failure it is null. A mistake in an included file is at the
// line and column of the include, and its message names the file and the place in it. A
// program that holds a zero byte, where a text of C ends, is refused.
//
// path must be zero-terminated text, and circuit must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_from_qasm_file(const char *path, struct AlqQuantumCircuit **circuit);

// Makes a circuit that is the same as another, and apart from it: a change to one is no change
// to the other. One may then be simulated on a thread while the other is added to.
//
// On success *copy is a handle to free with alq_quantum_circuit_free; on failure it is
// null.
//
// circuit must be a handle of a circuit, and copy must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_copy(const struct AlqQuantumCircuit *circuit,
                                   struct AlqQuantumCircuit **copy);

// Adds size qubits under a name. They are numbered after the qubits there are.
//
// circuit must be a handle of a circuit that nothing else is using, and name
// zero-terminated text.
AlqStatus alq_quantum_circuit_add_quantum_register(struct AlqQuantumCircuit *circuit,
                                                   size_t size,
                                                   const char *name);

// Adds size bits under a name. They are numbered after the bits there are.
//
// circuit must be a handle of a circuit that nothing else is using, and name
// zero-terminated text.
AlqStatus alq_quantum_circuit_add_classical_register(struct AlqQuantumCircuit *circuit,
                                                     size_t size,
                                                     const char *name);

// Applies a gate by its name: U, a gate of stdgates.inc, or one the program defines. It is
// what the h, cx and rz of a wrapper call.
//
// params are the angles of the gate, in radians, and qubits what it is on, in Qiskit's
// order: controls before targets. rz is ("rz", &phi, 1, &qubit, 1).
//
// circuit must be a handle of a circuit that nothing else is using, name zero-terminated
// text, params an array of param_count doubles and qubits one of qubit_count numbers.
// An array of none may be null.
AlqStatus alq_quantum_circuit_append(struct AlqQuantumCircuit *circuit,
                                     const char *name,
                                     const double *params,
                                     size_t param_count,
                                     const size_t *qubits,
                                     size_t qubit_count);

// Applies a gate by its name, with angles written as OpenQASM 3 writes them: theta, or
// 2 * theta + pi / 2.
//
// A name in params that the program does not have is a new parameter of the circuit, for
// alq_quantum_circuit_assign_parameters to give a value.
//
// circuit must be a handle of a circuit that nothing else is using, name zero-terminated
// text, params an array of param_count such texts and qubits one of qubit_count numbers.
// An array of none may be null.
AlqStatus alq_quantum_circuit_append_expressions(struct AlqQuantumCircuit *circuit,
                                                 const char *name,
                                                 const char *const *params,
                                                 size_t param_count,
                                                 const size_t *qubits,
                                                 size_t qubit_count);

// Measures a qubit into a bit.
//
// circuit must be a handle of a circuit that nothing else is using.
AlqStatus alq_quantum_circuit_measure(struct AlqQuantumCircuit *circuit,
                                      size_t qubit,
                                      size_t clbit);

// Measures every qubit into a new register of bits, meas, after a barrier.
//
// circuit must be a handle of a circuit that nothing else is using.
AlqStatus alq_quantum_circuit_measure_all(struct AlqQuantumCircuit *circuit);

// Puts a qubit back to 0.
//
// circuit must be a handle of a circuit that nothing else is using.
AlqStatus alq_quantum_circuit_reset(struct AlqQuantumCircuit *circuit, size_t qubit);

// Keeps what is before it on these qubits apart from what is after it, in a drawing and when
// gates are merged. With no qubits, qubit_count 0, it is on all of them.
//
// circuit must be a handle of a circuit that nothing else is using, and qubits an array of
// qubit_count numbers, which may be null if there are none.
AlqStatus alq_quantum_circuit_barrier(struct AlqQuantumCircuit *circuit,
                                      const size_t *qubits,
                                      size_t qubit_count);

// Makes these qubits wait for a duration in a unit: ns, us, ms or s. With no qubits,
// qubit_count 0, all of them wait. A duration below 0, or one that is no number, is refused.
//
// circuit must be a handle of a circuit that nothing else is using, qubits an array of
// qubit_count numbers, which may be null if there are none, and unit zero-terminated text.
AlqStatus alq_quantum_circuit_delay(struct AlqQuantumCircuit *circuit,
                                    double duration,
                                    const size_t *qubits,
                                    size_t qubit_count,
                                    const char *unit);

// Writes to *num_qubits how many qubits the circuit has.
//
// circuit must be a handle of a circuit, and num_qubits must point to memory a size_t
// can be written to.
AlqStatus alq_quantum_circuit_num_qubits(const struct AlqQuantumCircuit *circuit,
                                         size_t *num_qubits);

// Writes to *num_clbits how many bits the circuit has.
//
// circuit must be a handle of a circuit, and num_clbits must point to memory a size_t
// can be written to.
AlqStatus alq_quantum_circuit_num_clbits(const struct AlqQuantumCircuit *circuit,
                                         size_t *num_clbits);

// Writes the circuit as the text of an OpenQASM 3 program.
//
// On success *qasm is text to free with alq_free_string; on failure it is null.
//
// circuit must be a handle of a circuit, and qasm must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_to_qasm(const struct AlqQuantumCircuit *circuit, char **qasm);

// Frees a circuit. Passing null does nothing.
//
// circuit must be null or a handle of a circuit that was not freed before.
void alq_quantum_circuit_free(struct AlqQuantumCircuit *circuit);

// Makes a circuit with another after it: qubit n of other is qubits[n] of circuit, and
// bit n is clbits[n]. With no qubits given they are the first of circuit, and so with the
// bits.
//
// circuit keeps its program and its parameters. other is written as the instructions it
// comes to, so its parameters need values. On success *composed is a handle to free with
// alq_quantum_circuit_free; on failure it is null. A circuit that defines a gate of
// stdgates.inc itself is ALQ_UNSUPPORTED, and one with an end is ALQ_INVALID_INPUT.
//
// circuit and other must be handles of circuits, qubits must point to qubit_count numbers
// and clbits to clbit_count, and composed to memory a pointer can be written to.
AlqStatus alq_quantum_circuit_compose(const struct AlqQuantumCircuit *circuit,
                                      const struct AlqQuantumCircuit *other,
                                      const size_t *qubits,
                                      size_t qubit_count,
                                      const size_t *clbits,
                                      size_t clbit_count,
                                      struct AlqQuantumCircuit **composed);

// Makes the circuit that undoes another: the inverse of each gate, the last first. A circuit that
// measures, resets, sets a bit or has an if or a switch on a bit is ALQ_INVALID_INPUT.
//
// On success *inverse is a handle to free with alq_quantum_circuit_free; on failure it
// is null.
//
// circuit must be a handle of a circuit, and inverse must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_inverse(const struct AlqQuantumCircuit *circuit,
                                      struct AlqQuantumCircuit **inverse);

// Makes the circuit that does what another does where num_ctrl_qubits more qubits are all 1.
// They are its first qubits, in a register control. A circuit that measures, resets, sets a
// bit or has an if or a switch on a bit is ALQ_INVALID_INPUT.
//
// On success *controlled is a handle to free with alq_quantum_circuit_free; on failure it
// is null.
//
// circuit must be a handle of a circuit, and controlled must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_control(const struct AlqQuantumCircuit *circuit,
                                      size_t num_ctrl_qubits,
                                      struct AlqQuantumCircuit **controlled);

// Makes the circuit that does another exponent times, or its inverse if that is below 0. One of
// more than 1,000,000 instructions is ALQ_UNSUPPORTED.
//
// On success *power is a handle to free with alq_quantum_circuit_free; on failure it
// is null.
//
// circuit must be a handle of a circuit, and power must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_power(const struct AlqQuantumCircuit *circuit,
                                    int32_t exponent,
                                    struct AlqQuantumCircuit **power);

// Makes counts of keys from elsewhere, as those a device measured: values[i] is the count of
// keys[i]. They are drawn and asked of an observable as those of a simulation are.
//
// On success *counts is a handle to free with alq_counts_free; on failure it is null. Keys
// and values that are not as many are ALQ_INVALID_INPUT, and so is a key given twice.
//
// keys must point to key_count pointers to zero-terminated text, values to value_count
// numbers, and counts to memory a pointer can be written to.
AlqStatus alq_counts_from_list(const char *const *keys,
                               size_t key_count,
                               const uint64_t *values,
                               size_t value_count,
                               struct AlqCounts **counts);

// Writes to *count how many keys the counts have: how many values of the bits were
// measured, or how many operations of different names a circuit has.
//
// counts must be a handle of counts, and count must point to memory a size_t can be
// written to.
AlqStatus alq_counts_get_count(const struct AlqCounts *counts, size_t *count);

// Writes to *entry the key at index, from 0, and its count. The keys are in their order
// as text: 00 before 01.
//
// counts must be a handle of counts, and entry must point to memory an AlqCount can be
// written to.
AlqStatus alq_counts_get(const struct AlqCounts *counts, size_t index, struct AlqCount *entry);

// Frees counts. Passing null does nothing.
//
// counts must be null or a handle of counts that was not freed before.
void alq_counts_free(struct AlqCounts *counts);

// Makes the options a drawing has unless told otherwise: lines of at most 80 characters.
//
// On success *options is a handle to free with alq_draw_options_free; on failure it is
// null.
//
// options must point to memory a pointer can be written to.
AlqStatus alq_draw_options_new(struct AlqDrawOptions **options);

// Sets the most characters a line has: a longer drawing goes on below, marked with » and
// «. A fold of -1 is for lines as long as the circuit.
//
// options must be a handle of draw options that nothing else is using.
AlqStatus alq_draw_options_set_fold(struct AlqDrawOptions *options, int32_t fold);

// Draws a circuit as text for a terminal, as Qiskit draws one: a line a qubit, a double line
// a register of bits. Each line ends with a line break.
//
// options is null, or how to draw it. On success *drawing is text to free with
// alq_free_string; on failure it is null. An if on what is measured is drawn
// with both its sides.
//
// circuit must be a handle of a circuit, options null or a handle of draw options, and
// drawing must point to memory a pointer can be written to.
AlqStatus alq_draw(const struct AlqQuantumCircuit *circuit,
                   const struct AlqDrawOptions *options,
                   char **drawing);

// Frees draw options. Passing null does nothing.
//
// options must be null or a handle of draw options that was not freed before.
void alq_draw_options_free(struct AlqDrawOptions *options);

// The message of the last failure on the calling thread, or an empty string if it has had
// none: the kind of the failure, its line and column if it is in a program, and what is wrong.
//
// The library owns the string: do not free it. It is valid until the next call of the calling
// thread that fails. Never null.
const char *alq_last_error_message(void);

// The line of the program that the last failure on the calling thread is in, from 1, or 0 if
// the failure is not at a place in a program.
uint32_t alq_last_error_line(void);

// The column of the program that the last failure on the calling thread is at, from 1 and in
// characters, or 0 as alq_last_error_line is.
uint32_t alq_last_error_column(void);

// Works out how fast the value of an observable that a circuit is expected to measure grows with
// each of its parameters, where the parameter names[i] has the value values[i]. Every
// parameter is given one.
//
// The circuit is one that alq_get_statevector takes, whose gates change smoothly with its
// parameters: any other is ALQ_INVALID_INPUT. It is run once forward and once back, whatever
// the number of its parameters. On success *gradient is a handle to free with
// alq_gradient_free; on failure it is null.
//
// circuit must be a handle of a circuit, names must point to name_count pointers to
// zero-terminated text, values to value_count doubles, observable must be a handle of an
// observable, and gradient must point to memory a pointer can be written to.
AlqStatus alq_get_gradient(const struct AlqQuantumCircuit *circuit,
                           const char *const *names,
                           size_t name_count,
                           const double *values,
                           size_t value_count,
                           const struct AlqSparsePauliOp *observable,
                           struct AlqGradient **gradient);

// Writes to *values the numbers of a gradient, in the order of the circuit's parameters, and to
// *value_count how many there are. The array is the gradient's, and valid until the gradient is
// freed. On a failure neither is written.
//
// gradient must be a handle of a gradient, values must point to memory a pointer can be
// written to, and value_count to memory a size_t can be written to.
AlqStatus alq_gradient_get_values(const struct AlqGradient *gradient,
                                  const double **values,
                                  size_t *value_count);

// Frees a gradient. Passing null does nothing.
//
// gradient must be null or a handle of a gradient that was not freed before.
void alq_gradient_free(struct AlqGradient *gradient);

// Gives the instructions a circuit comes to: its loops are run, its definitions are opened down to
// the gates of stdgates.inc, and its angles are worked out.
//
// On success *instructions is a handle to free with alq_instructions_free; on failure it is
// null. A circuit with parameters that have no value is ALQ_INVALID_INPUT, and one that decides
// anything but an if or a switch by what it measures is ALQ_UNSUPPORTED.
//
// circuit must be a handle of a circuit, and instructions must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_get_instructions(const struct AlqQuantumCircuit *circuit,
                                               struct AlqInstructions **instructions);

// Writes to *count how many instructions there are.
//
// instructions must be a handle of instructions, and count must point to memory a size_t can
// be written to.
AlqStatus alq_instructions_get_count(const struct AlqInstructions *instructions, size_t *count);

// Writes to *name what the instruction at index is called: the name of a gate, or gphase,
// measure, reset, barrier, delay, set_bit or if_else.
//
// It is zero-terminated text the instructions own, valid until they are freed.
//
// instructions must be a handle of instructions, and name must point to memory a pointer can be
// written to.
AlqStatus alq_instructions_get_name(const struct AlqInstructions *instructions,
                                    size_t index,
                                    const char **name);

// Writes to *params the numbers of the instruction at index, and to *param_count how many
// there are: the angles of a gate or a phase in radians, the seconds of a delay, or the 0 or 1 that
// set_bit gives a bit.
//
// The array is the instructions', valid until they are freed.
//
// instructions must be a handle of instructions, params must point to memory a pointer can be
// written to, and param_count to memory a size_t can be written to.
AlqStatus alq_instructions_get_params(const struct AlqInstructions *instructions,
                                      size_t index,
                                      const double **params,
                                      size_t *param_count);

// Writes to *qubits the qubits that the instruction at index is on, and to *qubit_count how
// many there are. The controls of a gate come first, and one of an if_else may come twice.
//
// The array is the instructions', valid until they are freed.
//
// instructions must be a handle of instructions, qubits must point to memory a pointer can be
// written to, and qubit_count to memory a size_t can be written to.
AlqStatus alq_instructions_get_qubits(const struct AlqInstructions *instructions,
                                      size_t index,
                                      const size_t **qubits,
                                      size_t *qubit_count);

// Writes to *clbits the bits that the instruction at index writes, and to *clbit_count how
// many there are. Those an if_else reads come before them, and one may come twice.
//
// The array is the instructions', valid until they are freed.
//
// instructions must be a handle of instructions, clbits must point to memory a pointer can be
// written to, and clbit_count to memory a size_t can be written to.
AlqStatus alq_instructions_get_clbits(const struct AlqInstructions *instructions,
                                      size_t index,
                                      const size_t **clbits,
                                      size_t *clbit_count);

// Writes to *clbits the bits that the if_else at index is decided by, and to *clbit_count
// how many there are: none for any other instruction.
//
// The array is the instructions', valid until they are freed.
//
// instructions must be a handle of instructions, clbits must point to memory a pointer can be
// written to, and clbit_count to memory a size_t can be written to.
AlqStatus alq_instructions_get_condition_clbits(const struct AlqInstructions *instructions,
                                                size_t index,
                                                const size_t **clbits,
                                                size_t *clbit_count);

// Writes to *values the numbers for which the if_else at index does its first block, and to
// *value_count how many there are. The first of the bits that decide is the lowest bit of a
// number. For any other number the else is done.
//
// The array is the instructions', valid until they are freed.
//
// instructions must be a handle of instructions, values must point to memory a pointer can be
// written to, and value_count to memory a size_t can be written to.
AlqStatus alq_instructions_get_condition_values(const struct AlqInstructions *instructions,
                                                size_t index,
                                                const uint64_t **values,
                                                size_t *value_count);

// Gives what the if_else at index does if its condition holds: no instructions for one that is
// no if_else.
//
// On success *block is a handle of its own, to free with alq_instructions_free; on failure it
// is null.
//
// instructions must be a handle of instructions, and block must point to memory a pointer can be
// written to.
AlqStatus alq_instructions_get_if_block(const struct AlqInstructions *instructions,
                                        size_t index,
                                        struct AlqInstructions **block);

// Gives what the if_else at index does if its condition does not hold: no instructions for one
// without an else, or for one that is no if_else.
//
// On success *block is a handle of its own, to free with alq_instructions_free; on failure it
// is null.
//
// instructions must be a handle of instructions, and block must point to memory a pointer can be
// written to.
AlqStatus alq_instructions_get_else_block(const struct AlqInstructions *instructions,
                                          size_t index,
                                          struct AlqInstructions **block);

// Frees instructions. Passing null does nothing.
//
// instructions must be null or a handle of instructions that was not freed before.
void alq_instructions_free(struct AlqInstructions *instructions);

// Writes to *job_id the id that the server knows the job by, for alq_provider_get_job.
//
// It is zero-terminated text the job owns: do not free it. It is valid until the job is freed.
//
// job must be a handle of a job, and job_id must point to memory a pointer can be written to.
AlqStatus alq_job_get_id(const struct AlqJob *job, const char **job_id);

// Asks the server how far the job is, and writes it to *job_status.
//
// job must be a handle of a job, and job_status must point to memory an AlqJobStatus can be
// written to.
AlqStatus alq_job_get_status(const struct AlqJob *job, enum AlqJobStatus *job_status);

// Waits until the job has ended, or for timeout seconds, and writes to *job_status how far it
// is then. A job that has not ended is no failure: it may be waited for again.
//
// job must be a handle of a job, and job_status must point to memory an AlqJobStatus can be
// written to.
AlqStatus alq_job_wait(const struct AlqJob *job, double timeout, enum AlqJobStatus *job_status);

// Waits until the job has ended, and gives what its circuits measured. A job that failed or was
// cancelled is refused with the reason.
//
// On success *result is a handle to free with alq_job_result_free; on failure it is null.
//
// job must be a handle of a job, and result must point to memory a pointer can be written to.
AlqStatus alq_job_get_result(const struct AlqJob *job, struct AlqJobResult **result);

// Asks the backend to cancel the job. At a frontend, only the program that sent a job can.
//
// job must be a handle of a job.
AlqStatus alq_job_cancel(const struct AlqJob *job);

// Writes to *count how many circuits the job had.
//
// result must be a handle of the result of a job, and count must point to memory a size_t
// can be written to.
AlqStatus alq_job_result_get_circuit_count(const struct AlqJobResult *result, size_t *count);

// Gives how many shots gave each value of the bits of the circuit at index, from 0.
//
// On success *counts is a handle to free with alq_counts_free; on failure it is null.
//
// result must be a handle of the result of a job, and counts must point to memory a pointer
// can be written to.
AlqStatus alq_job_result_get_counts(const struct AlqJobResult *result,
                                    size_t index,
                                    struct AlqCounts **counts);

// Writes to *shots how many times each circuit was run.
//
// result must be a handle of the result of a job, and shots must point to memory a uint64_t
// can be written to.
AlqStatus alq_job_result_get_shots(const struct AlqJobResult *result, uint64_t *shots);

// Frees a job, which goes on running. Passing null does nothing.
//
// job must be null or a handle of a job that was not freed before.
void alq_job_free(struct AlqJob *job);

// Frees the result of a job. Passing null does nothing.
//
// result must be null or a handle of the result of a job that was not freed before.
void alq_job_result_free(struct AlqJobResult *result);

// Makes the options a LaTeX drawing has unless told otherwise: rows of at most 25 columns.
//
// On success *options is a handle to free with alq_latex_options_free; on failure it is
// null.
//
// options must point to memory a pointer can be written to.
AlqStatus alq_latex_options_new(struct AlqLatexOptions **options);

// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
// marked with …. A fold of -1 is for one row as long as the circuit.
//
// options must be a handle of LaTeX options that nothing else is using.
AlqStatus alq_latex_options_set_fold(struct AlqLatexOptions *options, int32_t fold);

// Draws a circuit as the text of a LaTeX file, for a paper, with in each column what alq_draw
// has in it. It uses the package quantikz, of version 1 or later.
//
// options is null, or how to draw it. On success *latex is text to free with
// alq_free_string; on failure it is null. An if on what is measured is drawn with both its
// sides.
//
// circuit must be a handle of a circuit, options null or a handle of LaTeX options, and
// latex must point to memory a pointer can be written to.
AlqStatus alq_draw_latex(const struct AlqQuantumCircuit *circuit,
                         const struct AlqLatexOptions *options,
                         char **latex);

// Frees LaTeX options. Passing null does nothing.
//
// options must be null or a handle of LaTeX options that was not freed before.
void alq_latex_options_free(struct AlqLatexOptions *options);

// Makes measured bits with no bit in them.
//
// On success *measured is a handle to free with alq_measured_bits_free; on failure it
// is null.
//
// measured must point to memory a pointer can be written to.
AlqStatus alq_measured_bits_new(struct AlqMeasuredBits **measured);

// Sets what a bit was measured as: under its name, c[0], a 0 or a 1 for every measurement into
// it, shot by shot, as rfqontrol gives it. The bits take a copy.
//
// measured must be a handle of measured bits that nothing else is using, name zero-terminated
// text, and values must point to value_count numbers.
AlqStatus alq_measured_bits_set(struct AlqMeasuredBits *measured,
                                const char *name,
                                const double *values,
                                size_t value_count);

// Counts what the bits of a circuit were at the end of each shot, under the keys a simulation
// counts them under. The circuit is the one that ran: that of a fitted circuit.
//
// On success *counts is a handle to free with alq_counts_free; on failure it is null. A bit
// that is measured into and has no values, or not as many as the others, is
// ALQ_INVALID_INPUT. A circuit that measures into a bit, or sets one, in an if on what it
// measures is ALQ_UNSUPPORTED.
//
// circuit must be a handle of a circuit, measured one of measured bits, and counts must
// point to memory a pointer can be written to.
AlqStatus alq_get_counts_of_shots(const struct AlqQuantumCircuit *circuit,
                                  const struct AlqMeasuredBits *measured,
                                  struct AlqCounts **counts);

// Frees measured bits. Passing null does nothing.
//
// measured must be null or a handle of measured bits that was not freed before.
void alq_measured_bits_free(struct AlqMeasuredBits *measured);

// Makes a noise model without noise, to set the noise of.
//
// On success *noise is a handle to free with alq_noise_model_free; on failure it is null.
//
// noise must point to memory a pointer can be written to.
AlqStatus alq_noise_model_new(struct AlqNoiseModel **noise);

// Sets the chance that a gate flips a qubit it is on: an X after it.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_bit_flip(struct AlqNoiseModel *noise, double chance);

// Sets the chance that a gate flips the phase of a qubit it is on: a Z after it.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_phase_flip(struct AlqNoiseModel *noise, double chance);

// Sets the chance that a gate on one qubit is followed by an X, a Y or a Z, each as likely.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_depolarizing(struct AlqNoiseModel *noise, double chance);

// Sets the same chance as alq_noise_model_set_depolarizing for a gate on two qubits or more,
// for each of its qubits.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_depolarizing_two_qubit(struct AlqNoiseModel *noise, double chance);

// Sets the chance that a gate on two qubits is followed by an error on the pair: an X, a Y, a Z or
// nothing on each, and not nothing on both. Each of these 15 is as likely.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_depolarizing_pair(struct AlqNoiseModel *noise, double chance);

// Sets the chance that a qubit at 0 is read as 1.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_readout_0_as_1(struct AlqNoiseModel *noise, double chance);

// Sets the chance that a qubit at 1 is read as 0.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_readout_1_as_0(struct AlqNoiseModel *noise, double chance);

// Sets how a qubit loses its state as time passes, during a delay and during each gate. All
// three times are in seconds.
//
// t1 is how long a qubit at 1 takes to have fallen to 0 with a chance of 63%, t2 how long
// the phase between 0 and 1 takes to fade to 37%, at most twice t1, and gate_seconds how
// long a gate lasts, 0 for gates that take no time. A qubit keeps its state unless this is set.
//
// noise must be a handle of a noise model that nothing else is using.
AlqStatus alq_noise_model_set_relaxation(struct AlqNoiseModel *noise,
                                         double t1,
                                         double t2,
                                         double gate_seconds);

// Gives some gates or qubits noise of their own, in place of that of the model. Of several that fit,
// the one added last counts.
//
// gate is the name of the gates it is for, such as cx, or null for every gate and for qubits
// that wait or are read. It is for every qubit if qubit_count is 0, for that qubit if it is 1, and
// for the gates on exactly those qubits if it is more. The model takes a copy of local, which has
// no local noise of its own.
//
// noise must be a handle of a noise model that nothing else is using, and local a handle of
// another. gate must be null or zero-terminated text, and qubits must point to qubit_count
// numbers.
AlqStatus alq_noise_model_add_local(struct AlqNoiseModel *noise,
                                    const char *gate,
                                    const size_t *qubits,
                                    size_t qubit_count,
                                    const struct AlqNoiseModel *local);

// Frees a noise model. Passing null does nothing.
//
// noise must be null or a handle of a noise model that was not freed before.
void alq_noise_model_free(struct AlqNoiseModel *noise);

// Makes the sum of some Pauli strings: labels[i] is multiplied by coefficients[i].
//
// The strings are as long as one another, of 1 to 10,000 letters. On success *observable is a
// handle to free with alq_sparse_pauli_op_free; on failure it is null.
//
// labels must point to label_count pointers to zero-terminated text, coefficients to
// coefficient_count doubles, and observable to memory a pointer can be written to.
AlqStatus alq_sparse_pauli_op_from_list(const char *const *labels,
                                        size_t label_count,
                                        const double *coefficients,
                                        size_t coefficient_count,
                                        struct AlqSparsePauliOp **observable);

// Makes an observable that is the same as another, and apart from it: a gradient or an
// expectation value may be worked out with one on a thread while the other is used, or freed.
//
// On success *copy is a handle to free with alq_sparse_pauli_op_free; on failure it is null.
//
// observable must be a handle of an observable, and copy must point to memory a pointer can
// be written to.
AlqStatus alq_sparse_pauli_op_copy(const struct AlqSparsePauliOp *observable,
                                   struct AlqSparsePauliOp **copy);

// Writes to *num_qubits how many qubits the observable is on: how many letters each of its
// strings has.
//
// observable must be a handle of an observable, and num_qubits must point to memory a
// size_t can be written to.
AlqStatus alq_sparse_pauli_op_num_qubits(const struct AlqSparsePauliOp *observable,
                                         size_t *num_qubits);

// Writes to *count how many Pauli strings the observable is the sum of.
//
// observable must be a handle of an observable, and count must point to memory a size_t
// can be written to.
AlqStatus alq_sparse_pauli_op_get_term_count(const struct AlqSparsePauliOp *observable,
                                             size_t *count);

// Writes to *term the Pauli string at index, from 0, and its number. They are in the order
// they were given in.
//
// observable must be a handle of an observable, and term must point to memory an
// AlqPauliTerm can be written to.
AlqStatus alq_sparse_pauli_op_get_term(const struct AlqSparsePauliOp *observable,
                                       size_t index,
                                       struct AlqPauliTerm *term);

// Frees an observable. Passing null does nothing.
//
// observable must be null or a handle of an observable that was not freed before.
void alq_sparse_pauli_op_free(struct AlqSparsePauliOp *observable);

// Writes to *value what a state is expected to measure of an observable: its mean over many
// shots. An observable that is not on as many qubits as the state is ALQ_INVALID_INPUT.
//
// statevector must be a handle of a state, observable a handle of an observable, and
// value must point to memory a double can be written to.
AlqStatus alq_statevector_expectation_value(const struct AlqStatevector *statevector,
                                            const struct AlqSparsePauliOp *observable,
                                            double *value);

// Writes to *value what an observable is expected to measure of the state a circuit leaves: its
// mean over many shots, exactly.
//
// The circuit is one that alq_get_statevector takes, or one of Clifford gates alone, as h, s
// and cx are, on up to 10,000 qubits. The observable is on every qubit of the circuit.
//
// circuit must be a handle of a circuit, observable a handle of an observable, and value
// must point to memory a double can be written to.
AlqStatus alq_get_expectation_value(const struct AlqQuantumCircuit *circuit,
                                    const struct AlqSparsePauliOp *observable,
                                    double *value);

// Writes to *value what an observable is expected to measure of the state a circuit leaves on the
// noisy qubits of the options: the mean of what each of their shots leaves, which is as close as
// they are many.
//
// options is null, or what is asked of the run. The circuit may measure and reset as it goes, and
// what it leaves is then the state after that. The observable is on every qubit of the circuit.
//
// circuit must be a handle of a circuit, observable a handle of an observable, options null
// or a handle of simulation options, and value must point to memory a double can be written to.
AlqStatus alq_estimate_expectation_value(const struct AlqQuantumCircuit *circuit,
                                         const struct AlqSparsePauliOp *observable,
                                         const struct AlqSimulationOptions *options,
                                         double *value);

// Writes to *value the mean of an observable over the shots that were counted.
//
// The observable is of I and Z only, since a count says what each qubit was and nothing of
// its phase: one with an X or a Y is ALQ_INVALID_INPUT. The last character of a key is
// the bit of qubit 0, so qubit i is to be measured into bit i.
//
// counts must be a handle of counts, observable a handle of an observable, and value
// must point to memory a double can be written to.
AlqStatus alq_get_expectation_value_of_counts(const struct AlqCounts *counts,
                                              const struct AlqSparsePauliOp *observable,
                                              double *value);

// Writes to *count how many parameters the circuit has: the inputs of its program that are
// yet to be given a value, as input float theta;.
//
// circuit must be a handle of a circuit, and count must point to memory a size_t can be
// written to.
AlqStatus alq_quantum_circuit_get_parameter_count(const struct AlqQuantumCircuit *circuit,
                                                  size_t *count);

// Writes to *name the name of the parameter at index, from 0. The parameters are in the
// order the program declares them.
//
// The name is zero-terminated text the circuit owns: do not free it. It is valid until the
// circuit is freed.
//
// circuit must be a handle of a circuit, and name must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_get_parameter(const struct AlqQuantumCircuit *circuit,
                                            size_t index,
                                            const char **name);

// Makes the circuit with parameters given values: values[i] is for the parameter
// names[i]. The parameters it is not given stay parameters, and circuit is not changed.
//
// An integer is given as a whole number, and a bool or a bit as 0 or 1. On success
// *assigned is a handle to free with alq_quantum_circuit_free; on failure it is null. A
// name that is no parameter of the circuit is ALQ_INVALID_INPUT, and so are names and values
// that are not as many.
//
// circuit must be a handle of a circuit, names must point to name_count pointers to
// zero-terminated text, values to value_count doubles, and assigned to memory a pointer
// can be written to.
AlqStatus alq_quantum_circuit_assign_parameters(const struct AlqQuantumCircuit *circuit,
                                                const char *const *names,
                                                size_t name_count,
                                                const double *values,
                                                size_t value_count,
                                                struct AlqQuantumCircuit **assigned);

// Makes a provider of the server at url, such as https://api.example.com or
// http://localhost:8002. token is the app token of an account on it, or null for a server
// that asks for none. Nothing is sent yet.
//
// On success *provider is a handle to free with alq_provider_free; on failure it is null.
//
// url must be zero-terminated text, token null or zero-terminated text, and provider must
// point to memory a pointer can be written to.
AlqStatus alq_provider_new(const char *url, const char *token, struct AlqProvider **provider);

// Makes a provider of the backend at url, such as http://192.168.1.20:8000, with no frontend
// in between. The admin of the backend must have registered the public key of client; key_file
// is the path of the PEM file of its private key: RSA, of 3072 to 4096 bits, without a password,
// that not every user of this computer can read. The key signs each request and is never sent.
// Nothing is sent yet.
//
// On success *provider is a handle to free with alq_provider_free; on failure it is null.
//
// url, client and key_file must be zero-terminated text, and provider must point to memory
// a pointer can be written to.
AlqStatus alq_provider_new_with_key(const char *url,
                                    const char *client,
                                    const char *key_file,
                                    struct AlqProvider **provider);

// Gives the same backend as a provider for one of the client's own users: the jobs that it sends and
// finds are that user's alone. It is for a program that sends jobs for others, as a frontend does.
// provider must have been made with a key.
//
// On success *user_provider is a handle to free with alq_provider_free; on failure it is null.
//
// provider must be a handle of a provider, user zero-terminated text, and user_provider must
// point to memory a pointer can be written to.
AlqStatus alq_provider_get_for_user(const struct AlqProvider *provider,
                                    const char *user,
                                    struct AlqProvider **user_provider);

// Asks the server for the quantum computers it knows, those that are offline too.
//
// On success *backends is a handle to free with alq_backends_free; on failure it is null.
//
// provider must be a handle of a provider, and backends must point to memory a pointer can be
// written to.
AlqStatus alq_provider_get_backends(const struct AlqProvider *provider,
                                    struct AlqBackends **backends);

// Asks the server for the quantum computer of a name.
//
// On success *backend is a handle to free with alq_backend_free; on failure it is null.
//
// provider must be a handle of a provider, name zero-terminated text, and backend must point
// to memory a pointer can be written to.
AlqStatus alq_provider_get_backend(const struct AlqProvider *provider,
                                   const char *name,
                                   struct AlqBackend **backend);

// Asks the server for a job that was sent before, by its id, from this program or another. The
// bits of its counts are in one register, unless the server has kept the circuits.
//
// On success *job is a handle to free with alq_job_free; on failure it is null.
//
// provider must be a handle of a provider, job_id zero-terminated text, and job must point
// to memory a pointer can be written to.
AlqStatus alq_provider_get_job(const struct AlqProvider *provider,
                               const char *job_id,
                               struct AlqJob **job);

// Writes to *count how many backends there are.
//
// backends must be a handle of backends, and count must point to memory a size_t can be
// written to.
AlqStatus alq_backends_get_count(const struct AlqBackends *backends, size_t *count);

// Gives the backend at index, from 0, as a handle of its own.
//
// On success *backend is a handle to free with alq_backend_free; on failure it is null.
//
// backends must be a handle of backends, and backend must point to memory a pointer can be
// written to.
AlqStatus alq_backends_get_backend(const struct AlqBackends *backends,
                                   size_t index,
                                   struct AlqBackend **backend);

// Frees a provider. What it gave stays as it is. Passing null does nothing.
//
// provider must be null or a handle of a provider that was not freed before.
void alq_provider_free(struct AlqProvider *provider);

// Frees backends. Passing null does nothing.
//
// backends must be null or a handle of backends that was not freed before.
void alq_backends_free(struct AlqBackends *backends);

// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks
// indented by four spaces. Comments are kept. An OpenQASM 2 program is written as
// OpenQASM 3.
//
// On success *formatted is text to free with alq_free_string; on failure it is null.
//
// qasm must be zero-terminated text, and formatted must point to memory a pointer can be
// written to.
AlqStatus alq_format_qasm(const char *qasm, char **formatted);

// Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on: the version
// becomes 3.0, and qelib1.inc becomes stdgates.inc with definitions of the gates that file
// lacks and the program uses.
//
// On success *converted is text to free with alq_free_string; on failure it is null. A
// program that does not say it is OpenQASM 2 is ALQ_INVALID_INPUT, and one with an opaque
// gate ALQ_UNSUPPORTED.
//
// qasm must be zero-terminated text, and converted must point to memory a pointer can be
// written to.
AlqStatus alq_convert_qasm2(const char *qasm, char **converted);

// Writes to *count how many quantum registers the circuit has.
//
// circuit must be a handle of a circuit, and count must point to memory a size_t can be
// written to.
AlqStatus alq_quantum_circuit_get_qreg_count(const struct AlqQuantumCircuit *circuit,
                                             size_t *count);

// Writes to *qreg the quantum register at index, from 0. The registers are in the order
// of their qubits: those of a program that names hardware qubits come first, $0 and up.
//
// circuit must be a handle of a circuit, and qreg must point to memory an AlqRegister
// can be written to.
AlqStatus alq_quantum_circuit_get_qreg(const struct AlqQuantumCircuit *circuit,
                                       size_t index,
                                       struct AlqRegister *qreg);

// Writes to *count how many classical registers the circuit has.
//
// circuit must be a handle of a circuit, and count must point to memory a size_t can be
// written to.
AlqStatus alq_quantum_circuit_get_creg_count(const struct AlqQuantumCircuit *circuit,
                                             size_t *count);

// Writes to *creg the classical register at index, from 0. The registers are in the order
// of their bits.
//
// circuit must be a handle of a circuit, and creg must point to memory an AlqRegister
// can be written to.
AlqStatus alq_quantum_circuit_get_creg(const struct AlqQuantumCircuit *circuit,
                                       size_t index,
                                       struct AlqRegister *creg);

// Makes the options a simulation has unless told otherwise: 1024 shots, a seed of its own for
// each run, at most 28 qubits, and no noise.
//
// On success *options is a handle to free with alq_simulation_options_free; on failure it
// is null.
//
// options must point to memory a pointer can be written to.
AlqStatus alq_simulation_options_new(struct AlqSimulationOptions **options);

// Sets how many times the circuit is run. A simulation with no shots is refused.
//
// options must be a handle of simulation options that nothing else is using.
AlqStatus alq_simulation_options_set_shots(struct AlqSimulationOptions *options, uint64_t shots);

// Sets what the random numbers start from: the same seed gives the same counts. Options whose
// seed is not set give each run a seed of its own, which its result names.
//
// options must be a handle of simulation options that nothing else is using.
AlqStatus alq_simulation_options_set_seed(struct AlqSimulationOptions *options, uint64_t seed);

// Sets the most qubits a circuit may use, unless its gates are Clifford gates alone. A state
// takes 16 bytes times 2 to the power of its qubits, so each qubit more doubles it: the 28 it
// is unless set are 4 GiB.
//
// options must be a handle of simulation options that nothing else is using.
AlqStatus alq_simulation_options_set_max_qubits(struct AlqSimulationOptions *options,
                                                size_t max_qubits);

// Sets how noisy the qubits are. The options take a copy, so the noise model may be changed or
// freed after. Gates are exact unless this is set.
//
// options must be a handle of simulation options that nothing else is using, and noise a
// handle of a noise model.
AlqStatus alq_simulation_options_set_noise(struct AlqSimulationOptions *options,
                                           const struct AlqNoiseModel *noise);

// Runs a circuit shot by shot, with the noise of the options if they have any, and counts what
// its bits measured.
//
// options is null, or what is asked of the run. On success *result is a handle to free
// with alq_simulation_result_free; on failure it is null. A circuit of more qubits than the
// options allow is ALQ_UNSUPPORTED, and noise whose chances are not from 0 to 1, or whose
// times are not possible, is ALQ_INVALID_INPUT.
//
// circuit must be a handle of a circuit, options null or a handle of simulation options,
// and result must point to memory a pointer can be written to.
AlqStatus alq_simulate(const struct AlqQuantumCircuit *circuit,
                       const struct AlqSimulationOptions *options,
                       struct AlqSimulationResult **result);

// Gives how many shots measured each value of the bits, as counts of their own.
//
// On success *counts is a handle to free with alq_counts_free, which may outlive the
// result; on failure it is null.
//
// result must be a handle of a simulation result, and counts must point to memory a
// pointer can be written to.
AlqStatus alq_simulation_result_get_counts(const struct AlqSimulationResult *result,
                                           struct AlqCounts **counts);

// Writes to *shots how many times the circuit was run.
//
// result must be a handle of a simulation result, and shots must point to memory a
// uint64_t can be written to.
AlqStatus alq_simulation_result_get_shots(const struct AlqSimulationResult *result,
                                          uint64_t *shots);

// Writes to *seed the seed the run used: given again, it gives the same counts again.
//
// result must be a handle of a simulation result, and seed must point to memory a
// uint64_t can be written to.
AlqStatus alq_simulation_result_get_seed(const struct AlqSimulationResult *result, uint64_t *seed);

// Frees simulation options. Passing null does nothing.
//
// options must be null or a handle of simulation options that was not freed before.
void alq_simulation_options_free(struct AlqSimulationOptions *options);

// Frees a simulation result. Passing null does nothing.
//
// result must be null or a handle of a simulation result that was not freed before.
void alq_simulation_result_free(struct AlqSimulationResult *result);

// Writes to *depth how many steps the circuit takes if operations on different qubits are
// done at once: the longest row of operations that each wait for the one before. A barrier is
// no step.
//
// The circuit is evaluated for it, so a circuit that cannot be is refused as it is when it is
// drawn.
//
// circuit must be a handle of a circuit, and depth must point to memory a size_t can be
// written to.
AlqStatus alq_quantum_circuit_depth(const struct AlqQuantumCircuit *circuit, size_t *depth);

// Writes to *size how many operations the circuit has: its gates, measurements, resets and
// delays. The circuit is evaluated for it.
//
// circuit must be a handle of a circuit, and size must point to memory a size_t can be
// written to.
AlqStatus alq_quantum_circuit_size(const struct AlqQuantumCircuit *circuit, size_t *size);

// Gives how many of each operation the circuit has, by name: 1 for the key cx, 2 for
// measure. A barrier is counted too. The circuit is evaluated for it.
//
// On success *counts is a handle to read as the counts of a simulation are and to free with
// alq_counts_free; on failure it is null.
//
// circuit must be a handle of a circuit, and counts must point to memory a pointer can be
// written to.
AlqStatus alq_quantum_circuit_count_ops(const struct AlqQuantumCircuit *circuit,
                                        struct AlqCounts **counts);

// Gives the state a circuit leaves that neither measures nor resets a qubit it has used.
//
// On success *statevector is a handle to free with alq_statevector_free; on failure it is
// null. Any other circuit is ALQ_INVALID_INPUT, since it leaves a different
// state from shot to shot, and one of more than 28 qubits is ALQ_UNSUPPORTED.
//
// circuit must be a handle of a circuit, and statevector must point to memory a pointer
// can be written to.
AlqStatus alq_get_statevector(const struct AlqQuantumCircuit *circuit,
                              struct AlqStatevector **statevector);

// Makes a state with a letter a qubit, qubit 0 last: 0, 1, + for h of a 0, - for h of
// a 1, and r and l for those with an s after the h.
//
// On success *statevector is a handle to free with alq_statevector_free; on failure it is
// null.
//
// label must be text that ends with a zero, and statevector must point to memory a pointer can
// be written to.
AlqStatus alq_statevector_from_label(const char *label, struct AlqStatevector **statevector);

// Gives the state that the gates of a circuit leave of a state, which stays as it is.
//
// On success *evolved is a handle to free with alq_statevector_free; on failure it is null. The
// circuit is on as many qubits as the state, and one that measures or resets a qubit is
// ALQ_INVALID_INPUT.
//
// statevector must be a handle of a state, circuit a handle of a circuit, and evolved must
// point to memory a pointer can be written to.
AlqStatus alq_statevector_evolve(const struct AlqStatevector *statevector,
                                 const struct AlqQuantumCircuit *circuit,
                                 struct AlqStatevector **evolved);

// Measures every qubit of shots copies of a state, and counts what they were.
//
// seed is null, or what the random numbers start from: the same one gives the same counts. On
// success *counts is a handle to free with alq_counts_free; on failure it is null.
//
// statevector must be a handle of a state, seed null or point to a uint64_t, and counts must
// point to memory a pointer can be written to.
AlqStatus alq_statevector_sample_counts(const struct AlqStatevector *statevector,
                                        uint64_t shots,
                                        const uint64_t *seed,
                                        struct AlqCounts **counts);

// Measures some qubits of a state, which stays as it is, or every one if qubit_count is 0.
//
// seed is null, or what the random numbers start from. On success *measured is a handle to free
// with alq_measured_state_free, which says what the qubits were and gives the state after that; on
// failure it is null.
//
// statevector must be a handle of a state, qubits must point to qubit_count numbers, seed
// must be null or point to a uint64_t, and measured must point to memory a pointer can be
// written to.
AlqStatus alq_statevector_measure(const struct AlqStatevector *statevector,
                                  const size_t *qubits,
                                  size_t qubit_count,
                                  const uint64_t *seed,
                                  struct AlqMeasuredState **measured);

// Gives what the qubits were, as text to free with alq_free_string: the first that was measured is
// the last character. On failure *value is null.
//
// measured must be a handle of a measured state, and value must point to memory a pointer can
// be written to.
AlqStatus alq_measured_state_get_value(const struct AlqMeasuredState *measured,
                                       char **value);

// Gives the state after the measurement, as one of its own.
//
// On success *statevector is a handle to free with alq_statevector_free, which may outlive the
// measured state; on failure it is null.
//
// measured must be a handle of a measured state, and statevector must point to memory a pointer
// can be written to.
AlqStatus alq_measured_state_get_statevector(const struct AlqMeasuredState *measured,
                                             struct AlqStatevector **statevector);

// Writes to *num_qubits how many qubits the state is of.
//
// statevector must be a handle of a state, and num_qubits must point to memory a size_t
// can be written to.
AlqStatus alq_statevector_num_qubits(const struct AlqStatevector *statevector, size_t *num_qubits);

// Gives how many bytes the amplitudes of the state take, or 0 if it is null.
//
// It is for a language whose garbage collector has to be told what a handle holds.
//
// statevector must be null or a handle of a state.
size_t alq_statevector_get_memory_size(const struct AlqStatevector *statevector);

// Writes to *amplitudes the amplitudes of the state, and to *amplitude_count how many
// there are: 2 to the power of the qubits.
//
// The amplitude at an index is that of the value of the qubits whose number the index is,
// where bit q of the number is qubit q. The array is the state's, and valid until the
// state is freed. On a failure neither is written.
//
// statevector must be a handle of a state, and amplitudes and amplitude_count must point
// to memory a pointer and a size_t can be written to.
AlqStatus alq_statevector_get_amplitudes(const struct AlqStatevector *statevector,
                                         const struct AlqComplex **amplitudes,
                                         size_t *amplitude_count);

// Writes to *amplitude one amplitude of the state: the one at index of the array
// alq_statevector_get_amplitudes gives.
//
// An index past the last amplitude is ALQ_INVALID_INPUT.
//
// statevector must be a handle of a state, and amplitude must point to memory an
// AlqComplex can be written to.
AlqStatus alq_statevector_get_amplitude(const struct AlqStatevector *statevector,
                                        size_t index,
                                        struct AlqComplex *amplitude);

// Writes to *probabilities how likely each value of the qubits is to be measured, and to
// *probabilities_count how many there are: 2 to the power of the qubits.
//
// The probability at an index is that of the value whose number the index is, as with
// alq_statevector_get_amplitudes. The array is the state's, and valid until the state is
// freed. The first call works it out, and takes half as much memory again as the state does.
// On a failure neither is written.
//
// statevector must be a handle of a state, and probabilities and probabilities_count must
// point to memory a pointer and a size_t can be written to.
AlqStatus alq_statevector_get_probabilities(const struct AlqStatevector *statevector,
                                            const double **probabilities,
                                            size_t *probabilities_count);

// Frees a state. Passing null does nothing.
//
// statevector must be null or a handle of a state that was not freed before.
void alq_statevector_free(struct AlqStatevector *statevector);

// Frees a measured state. Passing null does nothing.
//
// measured must be null or a handle of a measured state that was not freed before.
void alq_measured_state_free(struct AlqMeasuredState *measured);

// Makes the options an SVG drawing has unless told otherwise: rows of at most 25 columns, in
// its own size, for a light page.
//
// On success *options is a handle to free with alq_svg_options_free; on failure it is
// null.
//
// options must point to memory a pointer can be written to.
AlqStatus alq_svg_options_new(struct AlqSvgOptions **options);

// Sets the most columns of the circuit a row has: a longer drawing goes on in a row below,
// marked with » and «. A fold of -1 is for one row as long as the circuit.
//
// options must be a handle of SVG options that nothing else is using.
AlqStatus alq_svg_options_set_fold(struct AlqSvgOptions *options, int32_t fold);

// Sets how many times its own size the drawing is shown at: 2 for twice as large. A scale
// that is not above 0, or is above 1000, is refused.
//
// options must be a handle of SVG options that nothing else is using.
AlqStatus alq_svg_options_set_scale(struct AlqSvgOptions *options, double scale);

// Sets whether the drawing is for a light page or a dark one.
//
// options must be a handle of SVG options that nothing else is using, and theme one of
// AlqTheme.
AlqStatus alq_svg_options_set_theme(struct AlqSvgOptions *options, enum AlqTheme theme);

// Draws a circuit as the text of an SVG file, for a page: one <svg> element that needs no
// other file, with in each column what alq_draw has in it.
//
// options is null, or how to draw it. On success *svg is text to free with
// alq_free_string; on failure it is null. An if on what is measured is drawn
// with both its sides.
//
// circuit must be a handle of a circuit, options null or a handle of SVG options, and
// svg must point to memory a pointer can be written to.
AlqStatus alq_draw_svg(const struct AlqQuantumCircuit *circuit,
                       const struct AlqSvgOptions *options,
                       char **svg);

// Frees SVG options. Passing null does nothing.
//
// options must be null or a handle of SVG options that was not freed before.
void alq_svg_options_free(struct AlqSvgOptions *options);

// Makes the options a histogram has unless told otherwise: its own size, for a light page.
//
// On success *options is a handle to free with alq_histogram_options_free; on failure it
// is null.
//
// options must point to memory a pointer can be written to.
AlqStatus alq_histogram_options_new(struct AlqHistogramOptions **options);

// Sets how many times its own size the chart is shown at: 2 for twice as large. A scale that
// is not above 0, or is above 1000, is refused.
//
// options must be a handle of histogram options that nothing else is using.
AlqStatus alq_histogram_options_set_scale(struct AlqHistogramOptions *options, double scale);

// Sets whether the chart is for a light page or a dark one.
//
// options must be a handle of histogram options that nothing else is using, and theme one
// of AlqTheme.
AlqStatus alq_histogram_options_set_theme(struct AlqHistogramOptions *options, enum AlqTheme theme);

// Draws counts as the text of an SVG file: a bar for each key in the order of the keys, as
// high as its count. It is one <svg> element that needs no other file.
//
// options is null, or how to draw it. On success *svg is text to free with
// alq_free_string; on failure it is null.
//
// counts must be a handle of counts, options null or a handle of histogram options, and
// svg must point to memory a pointer can be written to.
AlqStatus alq_draw_histogram_svg(const struct AlqCounts *counts,
                                 const struct AlqHistogramOptions *options,
                                 char **svg);

// Frees histogram options. Passing null does nothing.
//
// options must be null or a handle of histogram options that was not freed before.
void alq_histogram_options_free(struct AlqHistogramOptions *options);

// Makes a device of num_qubits qubits, counted from 0, with these couplings and gates. A gate
// has its name in stdgates.inc, or is U. More than 2048 qubits are ALQ_UNSUPPORTED.
//
// On success *target is a handle to free with alq_target_free; on failure it is null.
//
// couplings must point to coupling_count couplings, basis_gates to basis_gate_count
// pointers to zero-terminated text, and target to memory a pointer can be written to.
AlqStatus alq_target_new(size_t num_qubits,
                         const struct AlqCoupling *couplings,
                         size_t coupling_count,
                         const char *const *basis_gates,
                         size_t basis_gate_count,
                         struct AlqTarget **target);

// Makes the device a device configuration of rfqontrol describes, from the text of its JSON or
// YAML file. Qubits and couplings that are not calibrated are left out.
//
// On success *target is a handle to free with alq_target_free; on failure it
// is null.
//
// text must be zero-terminated text, and target must point to memory a pointer can be written
// to.
AlqStatus alq_target_from_device_config(const char *text, struct AlqTarget **target);

// Makes a device that is the same as another, and apart from it: a circuit may be fitted to one
// on a thread while the other is used, or freed.
//
// On success *copy is a handle to free with alq_target_free; on failure it is null.
//
// target must be a handle of a target, and copy must point to memory a pointer can be written
// to.
AlqStatus alq_target_copy(const struct AlqTarget *target, struct AlqTarget **copy);

// Writes to *qubits the numbers of the device's qubits, and to *qubit_count how many there
// are. The array is the target's, and valid until the target is freed. On a failure neither is
// written.
//
// target must be a handle of a target, and qubits and qubit_count must point to memory a
// pointer and a size_t can be written to.
AlqStatus alq_target_get_qubits(const struct AlqTarget *target,
                                const size_t **qubits,
                                size_t *qubit_count);

// Writes to *count how many couplings the device has.
//
// target must be a handle of a target, and count must point to memory a size_t can be
// written to.
AlqStatus alq_target_get_coupling_count(const struct AlqTarget *target, size_t *count);

// Writes to *coupling the coupling at an index.
//
// target must be a handle of a target, and coupling must point to memory an AlqCoupling can
// be written to.
AlqStatus alq_target_get_coupling(const struct AlqTarget *target,
                                  size_t index,
                                  struct AlqCoupling *coupling);

// Frees a target. Passing null does nothing.
//
// target must be null or a handle of a target that was not freed before.
void alq_target_free(struct AlqTarget *target);

// Frees text this library gave through a char ** argument. Passing null does nothing. A
// name given through a const char ** is not freed: it belongs to the handle it is of.
//
// text must be null or text this library gave through a char ** argument, and not freed
// before.
void alq_free_string(char *text);

// Makes the options a circuit is fitted with unless told otherwise: optimization level 2, a
// layout that is chosen, and a reset of the qubits it uses at its start.
//
// On success *options is a handle to free with alq_transpile_options_free; on failure it
// is null.
//
// options must point to memory a pointer can be written to.
AlqStatus alq_transpile_options_new(struct AlqTranspileOptions **options);

// Sets how much is done to make the circuit short, from 0 to 3. alq_transpile refuses another
// level.
//
// options must be a handle of transpile options that nothing else is using.
AlqStatus alq_transpile_options_set_optimization_level(struct AlqTranspileOptions *options,
                                                       uint8_t level);

// Sets the qubit of the device that each qubit of the circuit starts on. The options take a copy.
//
// options must be a handle of transpile options that nothing else is using, and
// qubits must point to qubit_count numbers.
AlqStatus alq_transpile_options_set_initial_layout(struct AlqTranspileOptions *options,
                                                   const size_t *qubits,
                                                   size_t qubit_count);

// Sets whether the circuit starts by resetting the qubits it uses. A device starts a shot with
// them as its last one left them.
//
// options must be a handle of transpile options that nothing else is using.
AlqStatus alq_transpile_options_set_should_reset_qubits(struct AlqTranspileOptions *options,
                                                        bool should_reset_qubits);

// Frees transpile options. Passing null does nothing.
//
// options must be null or a handle of transpile options that was not freed before.
void alq_transpile_options_free(struct AlqTranspileOptions *options);

// Fits a circuit to a device: gives one that does the same, but for a phase of the whole state,
// with the gates of the device only, on qubits it couples.
//
// options is null, or how it is fitted. On success *fitted is a handle to free with
// alq_fitted_circuit_free; on failure it is null. A circuit the device has no room for is
// ALQ_INVALID_INPUT.
//
// circuit must be a handle of a circuit, target one of a target, options null or a handle
// of transpile options, and fitted must point to memory a pointer can be written to.
AlqStatus alq_transpile(const struct AlqQuantumCircuit *circuit,
                        const struct AlqTarget *target,
                        const struct AlqTranspileOptions *options,
                        struct AlqFittedCircuit **fitted);

// Gives the circuit on the qubits of the device, which it names as hardware qubits: $3.
//
// On success *circuit is a handle to free with alq_quantum_circuit_free; on failure it
// is null. It may outlive the fitted circuit.
//
// fitted must be a handle of a fitted circuit, and circuit must point to memory a pointer can
// be written to.
AlqStatus alq_fitted_circuit_get_circuit(const struct AlqFittedCircuit *fitted,
                                         struct AlqQuantumCircuit **circuit);

// Writes to *qubits the qubit of the device that each qubit of the circuit starts on, and to
// *qubit_count how many there are. The array is the fitted circuit's, and valid until it is
// freed. On a failure neither is written.
//
// fitted must be a handle of a fitted circuit, and qubits and qubit_count must point to
// memory a pointer and a size_t can be written to.
AlqStatus alq_fitted_circuit_get_initial_layout(const struct AlqFittedCircuit *fitted,
                                                const size_t **qubits,
                                                size_t *qubit_count);

// Writes to *qubits the qubit of the device that each qubit of the circuit is on at the end,
// and to *qubit_count how many there are. The array is the fitted circuit's, and valid until it
// is freed. On a failure neither is written.
//
// fitted must be a handle of a fitted circuit, and qubits and qubit_count must point to
// memory a pointer and a size_t can be written to.
AlqStatus alq_fitted_circuit_get_final_layout(const struct AlqFittedCircuit *fitted,
                                              const size_t **qubits,
                                              size_t *qubit_count);

// Frees a fitted circuit. Passing null does nothing.
//
// fitted must be null or a handle of a fitted circuit that was not freed before.
void alq_fitted_circuit_free(struct AlqFittedCircuit *fitted);

// The version of the library that is loaded, as 2026.12.0. It may be another than the one a
// program was compiled with.
//
// On success *version is text to free with alq_free_string; on failure it is null.
//
// version must point to memory a pointer can be written to.
AlqStatus alq_get_version(char **version);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* ALQONTROL_H */
