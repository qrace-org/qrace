/*
 * This code is part of qrace.
 *
 * (C) Copyright Chalmers Next Labs AB 2026
 *
 * This code is licensed under the Apache License, Version 2.0. You may
 * obtain a copy of this license in the LICENSE file in the root directory
 * of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
 *
 * Any modifications or derivative works of this code must retain this
 * copyright notice, and modified files need to carry a notice indicating
 * that they have been altered from the originals.
 */

/* A circuit says what each of its instructions is, and what an `if` does. */

#include <string.h>

#include "check.h"

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

static QraceInstructions *get_instructions(const char *qasm) {
    QraceQuantumCircuit *circuit = read_circuit(qasm);
    QraceInstructions *instructions = NULL;
    CHECK(qrace_quantum_circuit_get_instructions(circuit, &instructions) == QRACE_OK);
    /* They are not the circuit's: they stay when it is freed. */
    qrace_quantum_circuit_free(circuit);
    return instructions;
}

static size_t get_count(const QraceInstructions *instructions) {
    size_t count = 0;
    CHECK(qrace_instructions_get_count(instructions, &count) == QRACE_OK);
    return count;
}

static bool is_named(const QraceInstructions *instructions, size_t index, const char *expected) {
    const char *name = NULL;
    CHECK(qrace_instructions_get_name(instructions, index, &name) == QRACE_OK);
    return strcmp(name, expected) == 0;
}

/* Whether some numbers are those expected. */
static bool are(const size_t *numbers, size_t count, const size_t *expected, size_t expected_count) {
    return count == expected_count && memcmp(numbers, expected, count * sizeof *numbers) == 0;
}

static void a_gate_with_an_open_control_has_a_name_that_says_so(void) {
    QraceInstructions *instructions = get_instructions(
        "include \"stdgates.inc\"; qubit[2] q; ctrl @ x q[0], q[1]; negctrl @ x q[0], q[1];");

    CHECK(is_named(instructions, 0, "cx"));
    CHECK(is_named(instructions, 1, "cx_o0"));
    qrace_instructions_free(instructions);
}

static void each_instruction_has_a_name_numbers_qubits_and_bits(void) {
    QraceInstructions *instructions =
        get_instructions("include \"stdgates.inc\"; qubit[2] q; bit[2] c;"
                         "for int i in [0:1] { rx(i / 2.0) q[i]; } cx q[1], q[0];"
                         "delay[2s] q[0]; c[1] = measure q[0];");
    const double *params = NULL;
    const size_t *qubits = NULL;
    const size_t *clbits = NULL;
    size_t count = 0;

    CHECK(get_count(instructions) == 5);
    CHECK(is_named(instructions, 1, "rx"));
    CHECK(qrace_instructions_get_params(instructions, 1, &params, &count) == QRACE_OK);
    CHECK(count == 1 && params[0] == 0.5);
    CHECK(is_named(instructions, 2, "cx"));
    CHECK(qrace_instructions_get_qubits(instructions, 2, &qubits, &count) == QRACE_OK);
    CHECK(are(qubits, count, (size_t[]){1, 0}, 2));
    CHECK(qrace_instructions_get_clbits(instructions, 2, &clbits, &count) == QRACE_OK);
    CHECK(count == 0);
    CHECK(is_named(instructions, 3, "delay"));
    CHECK(qrace_instructions_get_params(instructions, 3, &params, &count) == QRACE_OK);
    CHECK(count == 1 && params[0] == 2.0);
    CHECK(is_named(instructions, 4, "measure"));
    CHECK(qrace_instructions_get_clbits(instructions, 4, &clbits, &count) == QRACE_OK);
    CHECK(are(clbits, count, (size_t[]){1}, 1));
    qrace_instructions_free(instructions);
}

static void an_if_has_a_condition_and_two_blocks(void) {
    QraceInstructions *instructions =
        get_instructions("include \"stdgates.inc\"; qubit q; bit[2] c; c[0] = measure q;"
                         "c[1] = measure q; if (c == 2) { x q; z q; } else { h q; }");
    QraceInstructions *if_block = NULL;
    QraceInstructions *else_block = NULL;
    const size_t *clbits = NULL;
    const uint64_t *values = NULL;
    size_t clbit_count = 0;
    size_t value_count = 0;

    CHECK(is_named(instructions, 2, "if_else"));
    CHECK(qrace_instructions_get_condition_clbits(instructions, 2, &clbits, &clbit_count) == QRACE_OK);
    CHECK(are(clbits, clbit_count, (size_t[]){0, 1}, 2));
    CHECK(qrace_instructions_get_condition_values(instructions, 2, &values, &value_count) == QRACE_OK);
    CHECK(value_count == 1 && values[0] == 2);
    CHECK(qrace_instructions_get_if_block(instructions, 2, &if_block) == QRACE_OK);
    CHECK(qrace_instructions_get_else_block(instructions, 2, &else_block) == QRACE_OK);
    qrace_instructions_free(instructions);

    CHECK(get_count(if_block) == 2 && is_named(if_block, 1, "z"));
    CHECK(get_count(else_block) == 1 && is_named(else_block, 0, "h"));
    qrace_instructions_free(if_block);
    qrace_instructions_free(else_block);
}

static void a_gate_has_no_condition_and_no_blocks(void) {
    QraceInstructions *instructions = get_instructions("qubit q; U(0, 0, 0) q;");
    QraceInstructions *block = NULL;
    const size_t *clbits = NULL;
    size_t count = 1;

    CHECK(qrace_instructions_get_condition_clbits(instructions, 0, &clbits, &count) == QRACE_OK);
    CHECK(count == 0);
    CHECK(qrace_instructions_get_if_block(instructions, 0, &block) == QRACE_OK);
    CHECK(get_count(block) == 0);
    qrace_instructions_free(block);
    qrace_instructions_free(instructions);
}

static void a_circuit_that_is_not_worked_out_has_no_instructions(void) {
    QraceQuantumCircuit *circuit = read_circuit("input float theta; qubit q; U(theta, 0, 0) q;");
    QraceInstructions *instructions = NULL;

    CHECK(qrace_quantum_circuit_get_instructions(circuit, &instructions) == QRACE_INVALID_INPUT);
    CHECK(instructions == NULL);
    CHECK(strstr(qrace_last_error_message(), "theta") != NULL);
    qrace_quantum_circuit_free(circuit);
}

static void there_is_no_instruction_past_the_last(void) {
    QraceInstructions *instructions = get_instructions("qubit q; U(0, 0, 0) q;");
    const char *name = NULL;

    CHECK(qrace_instructions_get_name(instructions, 1, &name) == QRACE_INVALID_INPUT);
    const char *expected = "invalid input: there is no instruction 1: there are 1";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    qrace_instructions_free(instructions);
}

int main(void) {
    a_gate_with_an_open_control_has_a_name_that_says_so();
    each_instruction_has_a_name_numbers_qubits_and_bits();
    an_if_has_a_condition_and_two_blocks();
    a_gate_has_no_condition_and_no_blocks();
    a_circuit_that_is_not_worked_out_has_no_instructions();
    there_is_no_instruction_past_the_last();
    return 0;
}
