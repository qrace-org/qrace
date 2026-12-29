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

/* The parameters of a circuit are read, and given values. */

#include <string.h>

#include "check.h"

static const char *TURNS = "input float theta;\n"
                           "input float phi;\n"
                           "qubit q;\n"
                           "rx(theta) q;\n"
                           "rz(phi) q;\n";

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    CHECK(circuit != NULL);
    return circuit;
}

static size_t count_parameters(const QraceQuantumCircuit *circuit) {
    size_t count = 99;
    CHECK(qrace_quantum_circuit_get_parameter_count(circuit, &count) == QRACE_OK);
    return count;
}

/* Whether the parameter at an index of a circuit has some name. */
static bool is_parameter(const QraceQuantumCircuit *circuit, size_t index, const char *expected) {
    const char *name = NULL;
    CHECK(qrace_quantum_circuit_get_parameter(circuit, index, &name) == QRACE_OK);
    return strcmp(name, expected) == 0;
}

/* Whether a circuit is written as some text. */
static bool is_written_as(const QraceQuantumCircuit *circuit, const char *expected) {
    char *qasm = NULL;
    CHECK(qrace_quantum_circuit_to_qasm(circuit, &qasm) == QRACE_OK);
    bool is_as_expected = strcmp(qasm, expected) == 0;
    if (!is_as_expected) {
        fprintf(stderr, "the circuit is written as:\n%s", qasm);
    }
    qrace_free_string(qasm);
    return is_as_expected;
}

static void the_inputs_of_a_program_are_its_parameters(void) {
    QraceQuantumCircuit *circuit = read_circuit(TURNS);

    CHECK(count_parameters(circuit) == 2);
    CHECK(is_parameter(circuit, 0, "theta"));
    CHECK(is_parameter(circuit, 1, "phi"));
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_that_is_built_has_no_parameter(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);

    CHECK(count_parameters(circuit) == 0);
    qrace_quantum_circuit_free(circuit);
}

static void a_parameter_the_circuit_lacks_is_refused(void) {
    QraceQuantumCircuit *circuit = read_circuit(TURNS);
    const char *name = "not written to";

    CHECK(qrace_quantum_circuit_get_parameter(circuit, 2, &name) == QRACE_INVALID_INPUT);

    const char *expected = "invalid input: there is no parameter 2: the circuit has 2";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    CHECK(strcmp(name, "not written to") == 0);
    qrace_quantum_circuit_free(circuit);
}

static void a_parameter_given_a_value_is_one_no_more(void) {
    QraceQuantumCircuit *circuit = read_circuit(TURNS);
    QraceQuantumCircuit *assigned = NULL;
    const char *names[] = {"phi"};
    double values[] = {0.5};

    CHECK(qrace_quantum_circuit_assign_parameters(circuit, names, 1, values, 1, &assigned) ==
          QRACE_OK);

    CHECK(count_parameters(assigned) == 1);
    CHECK(is_parameter(assigned, 0, "theta"));
    CHECK(is_written_as(assigned, "input float theta;\n"
                                  "const float phi = 0.5;\n"
                                  "qubit q;\n"
                                  "rx(theta) q;\n"
                                  "rz(phi) q;\n"));
    CHECK(count_parameters(circuit) == 2);
    qrace_quantum_circuit_free(assigned);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_is_drawn_once_every_parameter_has_a_value(void) {
    QraceQuantumCircuit *circuit = read_circuit(TURNS);
    QraceQuantumCircuit *assigned = NULL;
    const char *names[] = {"theta", "phi"};
    double values[] = {0.25, 0.5};
    char *drawing = NULL;

    CHECK(qrace_draw(circuit, NULL, &drawing) == QRACE_INVALID_INPUT);
    CHECK(qrace_quantum_circuit_assign_parameters(circuit, names, 2, values, 2, &assigned) ==
          QRACE_OK);

    CHECK(count_parameters(assigned) == 0);
    CHECK(qrace_draw(assigned, NULL, &drawing) == QRACE_OK);
    qrace_free_string(drawing);
    qrace_quantum_circuit_free(assigned);
    qrace_quantum_circuit_free(circuit);
}

static void a_name_that_is_no_parameter_is_refused(void) {
    QraceQuantumCircuit *circuit = read_circuit(TURNS);
    QraceQuantumCircuit *assigned = circuit;
    const char *names[] = {"gamma"};
    double values[] = {0.5};

    QraceStatus status =
        qrace_quantum_circuit_assign_parameters(circuit, names, 1, values, 1, &assigned);

    CHECK(status == QRACE_INVALID_INPUT);
    CHECK(assigned == NULL);
    CHECK(strstr(qrace_last_error_message(), "gamma") != NULL);
    qrace_quantum_circuit_free(circuit);
}

static void names_and_values_that_are_not_as_many_are_refused(void) {
    QraceQuantumCircuit *circuit = read_circuit(TURNS);
    QraceQuantumCircuit *assigned = NULL;
    const char *names[] = {"theta", "phi"};
    double values[] = {0.25};

    QraceStatus status =
        qrace_quantum_circuit_assign_parameters(circuit, names, 2, values, 1, &assigned);

    CHECK(status == QRACE_INVALID_INPUT);
    const char *expected =
        "invalid input: 'names' and 'values' go together, and have 2 and 1 values";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    qrace_quantum_circuit_free(circuit);
}

static void a_name_in_an_angle_is_a_new_parameter(void) {
    QraceQuantumCircuit *circuit = NULL;
    const char *angle = "2 * theta";
    const char *no_angle = "2 *";
    const size_t qubit = 0;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);

    CHECK(qrace_quantum_circuit_append_expressions(circuit, "rx", &angle, 1, &qubit, 1) == QRACE_OK);
    CHECK(qrace_quantum_circuit_append_expressions(circuit, "rx", &no_angle, 1, &qubit, 1) ==
          QRACE_INVALID_INPUT);

    CHECK(count_parameters(circuit) == 1);
    CHECK(is_parameter(circuit, 0, "theta"));
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    a_name_in_an_angle_is_a_new_parameter();
    the_inputs_of_a_program_are_its_parameters();
    a_circuit_that_is_built_has_no_parameter();
    a_parameter_the_circuit_lacks_is_refused();
    a_parameter_given_a_value_is_one_no_more();
    a_circuit_is_drawn_once_every_parameter_has_a_value();
    a_name_that_is_no_parameter_is_refused();
    names_and_values_that_are_not_as_many_are_refused();
    return 0;
}
