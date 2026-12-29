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

/* An OpenQASM 2 program is written as OpenQASM 3. */

#include <string.h>

#include "check.h"

static const char *BELL_OF_VERSION_2 = "OPENQASM 2.0;\n"
                                       "include \"qelib1.inc\";\n"
                                       "qreg q[2];\n"
                                       "creg c[2];\n"
                                       "h q[0];\n"
                                       "cx q[0],q[1];\n"
                                       "measure q -> c;\n";

static void a_program_of_version_2_is_written_as_version_3(void) {
    char *converted = NULL;

    CHECK(qrace_convert_qasm2(BELL_OF_VERSION_2, &converted) == QRACE_OK);

    const char *expected = "OPENQASM 3.0;\n"
                           "include \"stdgates.inc\";\n"
                           "qreg q[2];\n"
                           "creg c[2];\n"
                           "h q[0];\n"
                           "cx q[0],q[1];\n"
                           "measure q -> c;\n";
    CHECK(strcmp(converted, expected) == 0);
    qrace_free_string(converted);
}

static void a_program_of_version_2_is_read_as_a_circuit(void) {
    QraceQuantumCircuit *circuit = NULL;
    size_t num_clbits = 0;

    CHECK(qrace_quantum_circuit_from_qasm(BELL_OF_VERSION_2, &circuit) == QRACE_OK);

    CHECK(qrace_quantum_circuit_num_clbits(circuit, &num_clbits) == QRACE_OK);
    CHECK(num_clbits == 2);
    qrace_quantum_circuit_free(circuit);
}

static void a_program_of_version_3_is_not_converted(void) {
    char *converted = "not written to yet";

    CHECK(qrace_convert_qasm2("OPENQASM 3.0;\nqubit q;\n", &converted) == QRACE_INVALID_INPUT);

    CHECK(converted == NULL);
    const char *expected =
        "invalid input: the program does not say that it is OpenQASM 2: OPENQASM 2.0;";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
}

int main(void) {
    a_program_of_version_2_is_written_as_version_3();
    a_program_of_version_2_is_read_as_a_circuit();
    a_program_of_version_3_is_not_converted();
    return 0;
}
