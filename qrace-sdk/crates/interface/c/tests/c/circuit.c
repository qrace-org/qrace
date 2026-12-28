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

/* A circuit is made, added to, read and written. */

#include <string.h>

#include "check.h"

static AlqQuantumCircuit *new_circuit(size_t num_qubits, size_t num_clbits) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_new(num_qubits, num_clbits, &circuit) == ALQ_OK);
    CHECK(circuit != NULL);
    return circuit;
}

static AlqQuantumCircuit *read_circuit(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    CHECK(circuit != NULL);
    return circuit;
}

/* Whether a circuit is written as some text. */
static bool is_written_as(const AlqQuantumCircuit *circuit, const char *expected) {
    char *qasm = NULL;
    CHECK(alq_quantum_circuit_to_qasm(circuit, &qasm) == ALQ_OK);
    bool is_as_expected = strcmp(qasm, expected) == 0;
    if (!is_as_expected) {
        fprintf(stderr, "the circuit is written as:\n%s", qasm);
    }
    alq_free_string(qasm);
    return is_as_expected;
}

static void a_circuit_is_built_gate_by_gate(void) {
    AlqQuantumCircuit *circuit = new_circuit(2, 2);
    size_t first = 0;
    size_t both[] = {0, 1};
    double angle = 0.5;

    CHECK(alq_quantum_circuit_append(circuit, "h", NULL, 0, &first, 1) == ALQ_OK);
    CHECK(alq_quantum_circuit_append(circuit, "cx", NULL, 0, both, 2) == ALQ_OK);
    CHECK(alq_quantum_circuit_append(circuit, "rz", &angle, 1, &first, 1) == ALQ_OK);
    CHECK(alq_quantum_circuit_barrier(circuit, both, 2) == ALQ_OK);
    CHECK(alq_quantum_circuit_reset(circuit, 1) == ALQ_OK);
    CHECK(alq_quantum_circuit_barrier(circuit, NULL, 0) == ALQ_OK);
    CHECK(alq_quantum_circuit_measure(circuit, 0, 1) == ALQ_OK);

    CHECK(is_written_as(circuit, "OPENQASM 3.0;\n"
                                 "include \"stdgates.inc\";\n"
                                 "qubit[2] q;\n"
                                 "bit[2] c;\n"
                                 "h q[0];\n"
                                 "cx q[0], q[1];\n"
                                 "rz(0.5) q[0];\n"
                                 "barrier q[0], q[1];\n"
                                 "reset q[1];\n"
                                 "barrier;\n"
                                 "c[1] = measure q[0];\n"));
    alq_quantum_circuit_free(circuit);
}

static void a_copy_of_a_circuit_is_apart_from_it(void) {
    const char *program = "input float theta;\nqubit q;\nrx(theta) q;\n";
    AlqQuantumCircuit *circuit = read_circuit(program);
    AlqQuantumCircuit *copy = NULL;
    size_t parameter_count = 0;

    CHECK(alq_quantum_circuit_copy(circuit, &copy) == ALQ_OK);
    CHECK(alq_quantum_circuit_reset(circuit, 0) == ALQ_OK);
    alq_quantum_circuit_free(circuit);

    CHECK(is_written_as(copy, program));
    CHECK(alq_quantum_circuit_get_parameter_count(copy, &parameter_count) == ALQ_OK);
    CHECK(parameter_count == 1);
    alq_quantum_circuit_free(copy);
}

static void a_circuit_read_from_a_program_keeps_all_of_it(void) {
    const char *program = "qubit[2] q;\nfor int i in [0:1] {\n    h q[i];\n}\n";

    AlqQuantumCircuit *circuit = read_circuit(program);

    CHECK(is_written_as(circuit, program));
    alq_quantum_circuit_free(circuit);
}

static void a_circuit_counts_its_qubits_and_bits(void) {
    AlqQuantumCircuit *circuit = new_circuit(3, 2);
    size_t num_qubits = 0;
    size_t num_clbits = 0;

    CHECK(alq_quantum_circuit_num_qubits(circuit, &num_qubits) == ALQ_OK);
    CHECK(alq_quantum_circuit_num_clbits(circuit, &num_clbits) == ALQ_OK);

    CHECK(num_qubits == 3);
    CHECK(num_clbits == 2);
    alq_quantum_circuit_free(circuit);
}

static void registers_are_added_and_read_in_their_order(void) {
    AlqQuantumCircuit *circuit = new_circuit(2, 0);
    size_t count = 0;
    AlqRegister first, second;

    CHECK(alq_quantum_circuit_add_quantum_register(circuit, 3, "ancilla") == ALQ_OK);
    CHECK(alq_quantum_circuit_add_classical_register(circuit, 1, "flag") == ALQ_OK);

    CHECK(alq_quantum_circuit_get_qreg_count(circuit, &count) == ALQ_OK);
    CHECK(count == 2);
    CHECK(alq_quantum_circuit_get_qreg(circuit, 0, &first) == ALQ_OK);
    CHECK(alq_quantum_circuit_get_qreg(circuit, 1, &second) == ALQ_OK);
    CHECK(strcmp(first.name, "q") == 0 && first.size == 2 && first.is_indexed);
    CHECK(strcmp(second.name, "ancilla") == 0 && second.size == 3 && second.is_indexed);
    CHECK(alq_quantum_circuit_get_creg_count(circuit, &count) == ALQ_OK);
    CHECK(count == 1);
    CHECK(alq_quantum_circuit_get_creg(circuit, 0, &first) == ALQ_OK);
    CHECK(strcmp(first.name, "flag") == 0 && first.size == 1 && first.is_indexed);
    alq_quantum_circuit_free(circuit);
}

static void a_register_declared_without_a_size_is_not_indexed(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; bit[2] c;");
    AlqRegister qreg, creg;

    CHECK(alq_quantum_circuit_get_qreg(circuit, 0, &qreg) == ALQ_OK);
    CHECK(alq_quantum_circuit_get_creg(circuit, 0, &creg) == ALQ_OK);

    CHECK(strcmp(qreg.name, "q") == 0 && qreg.size == 1 && !qreg.is_indexed);
    CHECK(strcmp(creg.name, "c") == 0 && creg.size == 2 && creg.is_indexed);
    alq_quantum_circuit_free(circuit);
}

static void the_name_of_a_register_is_valid_while_registers_are_added(void) {
    AlqQuantumCircuit *circuit = new_circuit(1, 0);
    AlqRegister first;
    CHECK(alq_quantum_circuit_get_qreg(circuit, 0, &first) == ALQ_OK);

    for (size_t added = 0; added < 100; added++) {
        char name[16];
        snprintf(name, sizeof name, "r%zu", added);
        CHECK(alq_quantum_circuit_add_quantum_register(circuit, 1, name) == ALQ_OK);
    }

    CHECK(strcmp(first.name, "q") == 0);
    alq_quantum_circuit_free(circuit);
}

static void measure_all_adds_a_register_of_bits(void) {
    AlqQuantumCircuit *circuit = new_circuit(2, 0);
    AlqRegister creg;

    CHECK(alq_quantum_circuit_measure_all(circuit) == ALQ_OK);

    CHECK(alq_quantum_circuit_get_creg(circuit, 0, &creg) == ALQ_OK);
    CHECK(strcmp(creg.name, "meas") == 0 && creg.size == 2);
    CHECK(is_written_as(circuit, "OPENQASM 3.0;\n"
                                 "include \"stdgates.inc\";\n"
                                 "qubit[2] q;\n"
                                 "bit[2] meas;\n"
                                 "barrier;\n"
                                 "meas[0] = measure q[0];\n"
                                 "meas[1] = measure q[1];\n"));
    alq_quantum_circuit_free(circuit);
}

static void a_gate_on_a_qubit_the_circuit_lacks_is_refused(void) {
    AlqQuantumCircuit *circuit = new_circuit(2, 0);
    size_t qubit = 2;

    AlqStatus status = alq_quantum_circuit_append(circuit, "h", NULL, 0, &qubit, 1);

    CHECK(status == ALQ_INVALID_INPUT);
    const char *expected = "invalid input: there is no qubit 2: the circuit has 2";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    alq_quantum_circuit_free(circuit);
}

static void a_gate_given_too_few_angles_is_refused(void) {
    AlqQuantumCircuit *circuit = new_circuit(1, 0);
    size_t qubit = 0;

    CHECK(alq_quantum_circuit_append(circuit, "rz", NULL, 0, &qubit, 1) == ALQ_INVALID_INPUT);

    alq_quantum_circuit_free(circuit);
}

static void an_array_of_no_values_is_not_read(void) {
    AlqQuantumCircuit *circuit = new_circuit(2, 0);
    size_t no_such_qubit = 9;

    CHECK(alq_quantum_circuit_barrier(circuit, &no_such_qubit, 0) == ALQ_OK);

    CHECK(is_written_as(circuit, "OPENQASM 3.0;\n"
                                 "include \"stdgates.inc\";\n"
                                 "qubit[2] q;\n"
                                 "barrier;\n"));
    alq_quantum_circuit_free(circuit);
}

static void an_array_said_to_be_longer_than_memory_is_refused(void) {
    AlqQuantumCircuit *circuit = new_circuit(2, 0);
    size_t both[] = {0, 1};

    CHECK(alq_quantum_circuit_barrier(circuit, both, SIZE_MAX) == ALQ_INVALID_INPUT);

    CHECK(strstr(alq_last_error_message(), "no array is that long") != NULL);
    alq_quantum_circuit_free(circuit);
}

static void a_register_at_an_index_the_circuit_lacks_is_refused(void) {
    AlqQuantumCircuit *circuit = new_circuit(2, 0);
    AlqRegister creg;

    CHECK(alq_quantum_circuit_get_creg(circuit, 0, &creg) == ALQ_INVALID_INPUT);

    const char *expected = "invalid input: there is no register 0: the circuit has 0";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    alq_quantum_circuit_free(circuit);
}

static void a_program_that_is_no_openqasm_gives_no_circuit_and_its_place(void) {
    AlqQuantumCircuit *circuit = new_circuit(1, 0);
    AlqQuantumCircuit *unread = circuit;

    AlqStatus status = alq_quantum_circuit_from_qasm("qubit q;\n  h q q;", &unread);

    CHECK(status == ALQ_INVALID_INPUT);
    CHECK(unread == NULL);
    CHECK(alq_last_error_line() == 2);
    CHECK(alq_last_error_column() == 7);
    alq_quantum_circuit_free(circuit);
}

int main(void) {
    a_circuit_is_built_gate_by_gate();
    a_copy_of_a_circuit_is_apart_from_it();
    a_circuit_read_from_a_program_keeps_all_of_it();
    a_circuit_counts_its_qubits_and_bits();
    registers_are_added_and_read_in_their_order();
    a_register_declared_without_a_size_is_not_indexed();
    the_name_of_a_register_is_valid_while_registers_are_added();
    measure_all_adds_a_register_of_bits();
    a_gate_on_a_qubit_the_circuit_lacks_is_refused();
    a_gate_given_too_few_angles_is_refused();
    an_array_of_no_values_is_not_read();
    an_array_said_to_be_longer_than_memory_is_refused();
    a_register_at_an_index_the_circuit_lacks_is_refused();
    a_program_that_is_no_openqasm_gives_no_circuit_and_its_place();
    return 0;
}
