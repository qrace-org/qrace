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

/* A circuit is read from a file, with the files it includes. The one argument is the folder of
 * the programs. */

#include <string.h>

#include "check.h"

static const char *folder = NULL;

/* Reads the circuit of a file of the folder into `*circuit`. */
static QraceStatus read_file(const char *name, QraceQuantumCircuit **circuit) {
    char path[1024];
    int length = snprintf(path, sizeof path, "%s/%s", folder, name);
    CHECK(length > 0 && (size_t)length < sizeof path);
    return qrace_quantum_circuit_from_qasm_file(path, circuit);
}

static void the_gates_of_an_included_file_are_the_circuit_s(void) {
    QraceQuantumCircuit *circuit = NULL;
    char *drawing = NULL;

    CHECK(read_file("pair.qasm", &circuit) == QRACE_OK);

    CHECK(qrace_draw(circuit, NULL, &drawing) == QRACE_OK);
    const char *expected = "     ┌───┐\n"
                           "q_0: ┤ H ├──■──\n"
                           "     └───┘┌─┴─┐\n"
                           "q_1: ─────┤ X ├\n"
                           "          └───┘\n";
    CHECK(strcmp(drawing, expected) == 0);
    qrace_free_string(drawing);
    qrace_quantum_circuit_free(circuit);
}

static void a_mistake_in_an_included_file_names_the_file(void) {
    QraceQuantumCircuit *circuit = NULL;

    CHECK(read_file("broken.qasm", &circuit) == QRACE_INVALID_INPUT);

    CHECK(circuit == NULL);
    const char *expected = "invalid input: line 2, column 1: in \"broken.inc\", line 3, "
                           "column 1: expected ';' after a gate, found '}'";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    CHECK(qrace_last_error_line() == 2);
    CHECK(qrace_last_error_column() == 1);
}

static void a_file_that_is_missing_is_refused(void) {
    QraceQuantumCircuit *circuit = NULL;

    CHECK(read_file("none.qasm", &circuit) == QRACE_INVALID_INPUT);

    CHECK(circuit == NULL);
    CHECK(strstr(qrace_last_error_message(), "none.qasm cannot be read") != NULL);
    CHECK(qrace_last_error_line() == 0);
}

static void a_program_with_a_zero_byte_is_refused(void) {
    QraceQuantumCircuit *circuit = NULL;

    CHECK(read_file("zero_byte.qasm", &circuit) == QRACE_INVALID_INPUT);

    CHECK(circuit == NULL);
    const char *expected = "invalid input: the program holds a zero byte";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
}

int main(int argc, char **argv) {
    CHECK(argc == 2);
    folder = argv[1];
    the_gates_of_an_included_file_are_the_circuit_s();
    a_mistake_in_an_included_file_names_the_file();
    a_file_that_is_missing_is_refused();
    a_program_with_a_zero_byte_is_refused();
    return 0;
}
