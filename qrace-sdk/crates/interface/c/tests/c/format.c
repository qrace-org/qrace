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

/* A program is formatted. */

#include <string.h>

#include "check.h"

static void a_program_is_written_a_statement_a_line(void) {
    char *formatted = NULL;

    QraceStatus status = qrace_format_qasm("qubit[2] q;h q[0];   cx q[0], q[1];", &formatted);

    CHECK(status == QRACE_OK);
    CHECK(strcmp(formatted, "qubit[2] q;\nh q[0];\ncx q[0], q[1];\n") == 0);
    qrace_free_string(formatted);
}

static void a_program_that_is_no_openqasm_is_not_formatted(void) {
    char *formatted = "not written to yet";

    QraceStatus status = qrace_format_qasm("qubit[2] q; h q[0]", &formatted);

    CHECK(status == QRACE_INVALID_INPUT);
    CHECK(formatted == NULL);
}

int main(void) {
    a_program_is_written_a_statement_a_line();
    a_program_that_is_no_openqasm_is_not_formatted();
    return 0;
}
