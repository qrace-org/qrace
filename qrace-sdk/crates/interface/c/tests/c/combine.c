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

/* Circuits are made of others: one after another, undone, controlled and repeated. */

#include <stdlib.h>
#include <string.h>

#include "check.h"

static AlqQuantumCircuit *read_circuit(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    return circuit;
}

/* Whether the program of a circuit ends with some statements. Frees the circuit. */
static bool ends_with(AlqQuantumCircuit *circuit, const char *statements) {
    char *qasm = NULL;
    CHECK(alq_quantum_circuit_to_qasm(circuit, &qasm) == ALQ_OK);
    size_t length = strlen(qasm);
    size_t end_length = strlen(statements);
    bool does_end = length >= end_length && strcmp(qasm + length - end_length, statements) == 0;
    alq_free_string(qasm);
    alq_quantum_circuit_free(circuit);
    return does_end;
}

static void a_circuit_is_put_after_another(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit[3] q; bit[2] c;");
    AlqQuantumCircuit *pair = read_circuit("qubit[2] q; bit c; cx q[0], q[1]; c = measure q[1];");
    AlqQuantumCircuit *composed = NULL;
    size_t qubits[] = {2, 0};
    size_t clbits[] = {1};

    CHECK(alq_quantum_circuit_compose(circuit, pair, qubits, 2, clbits, 1, &composed) == ALQ_OK);
    CHECK(ends_with(composed, "cx q[2], q[0];\nc[1] = measure q[0];\n"));
    CHECK(alq_quantum_circuit_compose(circuit, pair, NULL, 0, NULL, 0, &composed) == ALQ_OK);
    CHECK(ends_with(composed, "cx q[0], q[1];\nc[0] = measure q[1];\n"));

    CHECK(alq_quantum_circuit_compose(circuit, pair, qubits, 1, NULL, 0, &composed) ==
          ALQ_INVALID_INPUT);
    CHECK(composed == NULL);
    alq_quantum_circuit_free(pair);
    alq_quantum_circuit_free(circuit);
}

static void a_circuit_is_undone_controlled_and_repeated(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; s q; x q;");
    AlqQuantumCircuit *made = NULL;

    CHECK(alq_quantum_circuit_inverse(circuit, &made) == ALQ_OK);
    CHECK(ends_with(made, "x q;\nsdg q;\n"));
    CHECK(alq_quantum_circuit_control(circuit, 1, &made) == ALQ_OK);
    CHECK(ends_with(made, "cx control[0], q;\n"));
    CHECK(alq_quantum_circuit_power(circuit, -2, &made) == ALQ_OK);
    CHECK(ends_with(made, "x q;\nsdg q;\nx q;\nsdg q;\n"));
    alq_quantum_circuit_free(circuit);
}

static void what_is_not_undone_or_controlled_is_refused(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; bit c; c = measure q;");
    AlqQuantumCircuit *made = NULL;

    CHECK(alq_quantum_circuit_inverse(circuit, &made) == ALQ_INVALID_INPUT);
    CHECK(alq_quantum_circuit_control(circuit, 1, &made) == ALQ_INVALID_INPUT);
    CHECK(alq_quantum_circuit_power(circuit, 2000000, &made) == ALQ_UNSUPPORTED);
    CHECK(made == NULL);
    alq_quantum_circuit_free(circuit);
}

int main(void) {
    a_circuit_is_put_after_another();
    a_circuit_is_undone_controlled_and_repeated();
    what_is_not_undone_or_controlled_is_refused();
    return EXIT_SUCCESS;
}
