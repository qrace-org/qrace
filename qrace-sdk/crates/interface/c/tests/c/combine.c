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

/* Circuits are made of others: one after another, undone, controlled and repeated. */

#include <stdlib.h>
#include <string.h>

#include "check.h"

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

/* Whether the program of a circuit ends with some statements. Frees the circuit. */
static bool ends_with(QraceQuantumCircuit *circuit, const char *statements) {
    char *qasm = NULL;
    CHECK(qrace_quantum_circuit_to_qasm(circuit, &qasm) == QRACE_OK);
    size_t length = strlen(qasm);
    size_t end_length = strlen(statements);
    bool does_end = length >= end_length && strcmp(qasm + length - end_length, statements) == 0;
    qrace_free_string(qasm);
    qrace_quantum_circuit_free(circuit);
    return does_end;
}

static void a_circuit_is_put_after_another(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit[3] q; bit[2] c;");
    QraceQuantumCircuit *pair = read_circuit("qubit[2] q; bit c; cx q[0], q[1]; c = measure q[1];");
    QraceQuantumCircuit *composed = NULL;
    size_t qubits[] = {2, 0};
    size_t clbits[] = {1};

    CHECK(qrace_quantum_circuit_compose(circuit, pair, qubits, 2, clbits, 1, &composed) == QRACE_OK);
    CHECK(ends_with(composed, "cx q[2], q[0];\nc[1] = measure q[0];\n"));
    CHECK(qrace_quantum_circuit_compose(circuit, pair, NULL, 0, NULL, 0, &composed) == QRACE_OK);
    CHECK(ends_with(composed, "cx q[0], q[1];\nc[0] = measure q[1];\n"));

    CHECK(qrace_quantum_circuit_compose(circuit, pair, qubits, 1, NULL, 0, &composed) ==
          QRACE_INVALID_INPUT);
    CHECK(composed == NULL);
    qrace_quantum_circuit_free(pair);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_is_undone_controlled_and_repeated(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; s q; x q;");
    QraceQuantumCircuit *made = NULL;

    CHECK(qrace_quantum_circuit_inverse(circuit, &made) == QRACE_OK);
    CHECK(ends_with(made, "x q;\nsdg q;\n"));
    CHECK(qrace_quantum_circuit_control(circuit, 1, &made) == QRACE_OK);
    CHECK(ends_with(made, "cx control[0], q;\n"));
    CHECK(qrace_quantum_circuit_power(circuit, -2, &made) == QRACE_OK);
    CHECK(ends_with(made, "x q;\nsdg q;\nx q;\nsdg q;\n"));
    qrace_quantum_circuit_free(circuit);
}

static void what_is_not_undone_or_controlled_is_refused(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; bit c; c = measure q;");
    QraceQuantumCircuit *made = NULL;

    CHECK(qrace_quantum_circuit_inverse(circuit, &made) == QRACE_INVALID_INPUT);
    CHECK(qrace_quantum_circuit_control(circuit, 1, &made) == QRACE_INVALID_INPUT);
    CHECK(qrace_quantum_circuit_power(circuit, 2000000, &made) == QRACE_UNSUPPORTED);
    CHECK(made == NULL);
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    a_circuit_is_put_after_another();
    a_circuit_is_undone_controlled_and_repeated();
    what_is_not_undone_or_controlled_is_refused();
    return EXIT_SUCCESS;
}
