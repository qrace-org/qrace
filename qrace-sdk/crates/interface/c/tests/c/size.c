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

/* A circuit waits, and says how large it is. */

#include <string.h>

#include "check.h"

static QraceQuantumCircuit *new_circuit(size_t num_qubits, size_t num_clbits) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(num_qubits, num_clbits, &circuit) == QRACE_OK);
    CHECK(circuit != NULL);
    return circuit;
}

/* A Bell pair with both qubits measured: an h, a cx and two measurements. */
static QraceQuantumCircuit *new_measured_bell(void) {
    QraceQuantumCircuit *circuit = new_circuit(2, 2);
    size_t first = 0;
    size_t both[] = {0, 1};
    CHECK(qrace_quantum_circuit_append(circuit, "h", NULL, 0, &first, 1) == QRACE_OK);
    CHECK(qrace_quantum_circuit_append(circuit, "cx", NULL, 0, both, 2) == QRACE_OK);
    CHECK(qrace_quantum_circuit_barrier(circuit, NULL, 0) == QRACE_OK);
    CHECK(qrace_quantum_circuit_measure(circuit, 0, 0) == QRACE_OK);
    CHECK(qrace_quantum_circuit_measure(circuit, 1, 1) == QRACE_OK);
    return circuit;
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

/* Whether the entry at an index of some counts is a key with a count. */
static bool is_entry(const QraceCounts *counts, size_t index, const char *key, uint64_t count) {
    QraceCount entry;
    CHECK(qrace_counts_get(counts, index, &entry) == QRACE_OK);
    return strcmp(entry.key, key) == 0 && entry.count == count;
}

static void qubits_wait_for_a_duration_in_a_unit(void) {
    QraceQuantumCircuit *circuit = new_circuit(2, 0);
    size_t second = 1;

    CHECK(qrace_quantum_circuit_delay(circuit, 100.0, &second, 1, "ns") == QRACE_OK);
    CHECK(qrace_quantum_circuit_delay(circuit, 1.5, NULL, 0, "us") == QRACE_OK);

    CHECK(is_written_as(circuit, "OPENQASM 3.0;\n"
                                 "include \"stdgates.inc\";\n"
                                 "qubit[2] q;\n"
                                 "delay[100ns] q[1];\n"
                                 "delay[1.5us];\n"));
    qrace_quantum_circuit_free(circuit);
}

static void a_wait_of_less_than_nothing_or_in_no_unit_is_refused(void) {
    QraceQuantumCircuit *circuit = new_circuit(1, 0);

    CHECK(qrace_quantum_circuit_delay(circuit, -1.0, NULL, 0, "ns") == QRACE_INVALID_INPUT);
    const char *expected = "invalid input: a delay lasts 0 or more, and not -1";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    CHECK(qrace_quantum_circuit_delay(circuit, 1.0, NULL, 0, "hours") == QRACE_INVALID_INPUT);
    CHECK(strstr(qrace_last_error_message(), "hours") != NULL);

    CHECK(is_written_as(circuit, "OPENQASM 3.0;\n"
                                 "include \"stdgates.inc\";\n"
                                 "qubit[1] q;\n"));
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_says_its_depth_and_its_size(void) {
    QraceQuantumCircuit *circuit = new_measured_bell();
    size_t depth = 0;
    size_t size = 0;

    CHECK(qrace_quantum_circuit_depth(circuit, &depth) == QRACE_OK);
    CHECK(qrace_quantum_circuit_size(circuit, &size) == QRACE_OK);

    CHECK(depth == 3);
    CHECK(size == 4);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_counts_its_operations_by_name(void) {
    QraceQuantumCircuit *circuit = new_measured_bell();
    QraceCounts *counts = NULL;
    size_t count = 0;

    CHECK(qrace_quantum_circuit_count_ops(circuit, &counts) == QRACE_OK);

    CHECK(qrace_counts_get_count(counts, &count) == QRACE_OK);
    CHECK(count == 4);
    CHECK(is_entry(counts, 0, "barrier", 1));
    CHECK(is_entry(counts, 1, "cx", 1));
    CHECK(is_entry(counts, 2, "h", 1));
    CHECK(is_entry(counts, 3, "measure", 2));
    qrace_counts_free(counts);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_with_a_parameter_has_no_size_yet(void) {
    QraceQuantumCircuit *circuit = NULL;
    const char *qasm = "input float theta;\nqubit q;\nrx(theta) q;\n";
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    QraceCounts *counts = NULL;
    size_t depth = 99;
    size_t size = 99;

    CHECK(qrace_quantum_circuit_depth(circuit, &depth) == QRACE_INVALID_INPUT);
    CHECK(qrace_quantum_circuit_size(circuit, &size) == QRACE_INVALID_INPUT);
    CHECK(qrace_quantum_circuit_count_ops(circuit, &counts) == QRACE_INVALID_INPUT);

    CHECK(depth == 99);
    CHECK(size == 99);
    CHECK(counts == NULL);
    CHECK(strstr(qrace_last_error_message(), "theta") != NULL);
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    qubits_wait_for_a_duration_in_a_unit();
    a_wait_of_less_than_nothing_or_in_no_unit_is_refused();
    a_circuit_says_its_depth_and_its_size();
    a_circuit_counts_its_operations_by_name();
    a_circuit_with_a_parameter_has_no_size_yet();
    return 0;
}
