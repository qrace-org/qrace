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

/* A circuit is drawn as LaTeX. */

#include <string.h>

#include "check.h"

/* What each row of a drawing starts with. */
static const char *ROW_START = "\\begin{quantikz}";

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

static QraceLatexOptions *new_options(void) {
    QraceLatexOptions *options = NULL;
    CHECK(qrace_latex_options_new(&options) == QRACE_OK);
    CHECK(options != NULL);
    return options;
}

static char *draw(const QraceQuantumCircuit *circuit, const QraceLatexOptions *options) {
    char *latex = NULL;
    CHECK(qrace_draw_latex(circuit, options, &latex) == QRACE_OK);
    CHECK(strstr(latex, "\\documentclass") != NULL);
    return latex;
}

static size_t count_rows(const char *latex) {
    size_t count = 0;
    for (const char *row = strstr(latex, ROW_START); row != NULL; row = strstr(row + 1, ROW_START)) {
        count++;
    }
    return count;
}

static void no_options_are_the_ones_new_gives(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; h q;");
    QraceLatexOptions *options = new_options();

    char *latex = draw(circuit, NULL);
    char *same_latex = draw(circuit, options);

    CHECK(strcmp(latex, same_latex) == 0);
    qrace_free_string(same_latex);
    qrace_free_string(latex);
    qrace_latex_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_is_folded_at_the_columns_it_is_given(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; for int i in [0:29] { h q; }");
    QraceLatexOptions *options = new_options();

    char *folded = draw(circuit, options);
    CHECK(qrace_latex_options_set_fold(options, -1) == QRACE_OK);
    char *unfolded = draw(circuit, options);

    CHECK(count_rows(folded) == 2);
    CHECK(count_rows(unfolded) == 1);
    CHECK(qrace_latex_options_set_fold(options, -2) == QRACE_INVALID_INPUT);
    qrace_free_string(unfolded);
    qrace_free_string(folded);
    qrace_latex_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_that_cannot_be_evaluated_is_not_drawn(void) {
    QraceQuantumCircuit *circuit = read_circuit("input float theta; qubit q; rx(theta) q;");
    char *latex = "not written to yet";

    CHECK(qrace_draw_latex(circuit, NULL, &latex) == QRACE_INVALID_INPUT);

    CHECK(latex == NULL);
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    no_options_are_the_ones_new_gives();
    a_circuit_is_folded_at_the_columns_it_is_given();
    a_circuit_that_cannot_be_evaluated_is_not_drawn();
    return 0;
}
