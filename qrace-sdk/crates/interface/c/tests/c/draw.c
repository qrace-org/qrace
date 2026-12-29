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

/* A circuit is drawn as text, folded or not. */

#include <string.h>

#include "check.h"

static const char *BELL = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";
/* Twelve gates in a row: wider than 40 characters, and narrower than 80. */
static const char *WIDE = "qubit q; for int i in [0:11] { h q; }";
/* What ends each line of a drawing that goes on below. */
static const char *CONTINUES_MARK = "»";

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

static QraceDrawOptions *new_options(int32_t fold) {
    QraceDrawOptions *options = NULL;
    CHECK(qrace_draw_options_new(&options) == QRACE_OK);
    CHECK(options != NULL);
    CHECK(qrace_draw_options_set_fold(options, fold) == QRACE_OK);
    return options;
}

static void a_bell_pair_is_drawn_as_qiskit_draws_it(void) {
    QraceQuantumCircuit *circuit = read_circuit(BELL);
    char *drawing = NULL;

    CHECK(qrace_draw(circuit, NULL, &drawing) == QRACE_OK);

    const char *expected = "     ┌───┐     ┌─┐\n"
                           "q_0: ┤ H ├──■──┤M├───\n"
                           "     └───┘┌─┴─┐└╥┘┌─┐\n"
                           "q_1: ─────┤ X ├─╫─┤M├\n"
                           "          └───┘ ║ └╥┘\n"
                           "c: 2/═══════════╩══╩═\n"
                           "                0  1\n";
    CHECK(strcmp(drawing, expected) == 0);
    qrace_free_string(drawing);
    qrace_quantum_circuit_free(circuit);
}

static void an_if_on_what_is_measured_is_drawn_with_its_condition(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; bit c; c = measure q; if (c) { x q; }");
    char *drawing = NULL;
    char *svg = NULL;

    CHECK(qrace_draw(circuit, NULL, &drawing) == QRACE_OK);
    CHECK(qrace_draw_svg(circuit, NULL, &svg) == QRACE_OK);

    CHECK(strstr(drawing, "┤ If c ├") != NULL);
    CHECK(strstr(svg, ">If c<") != NULL);
    qrace_free_string(drawing);
    qrace_free_string(svg);
    qrace_quantum_circuit_free(circuit);
}

static void a_wide_circuit_is_folded_at_the_width_it_is_given(void) {
    QraceQuantumCircuit *circuit = read_circuit(WIDE);
    QraceDrawOptions *options = new_options(40);
    char *unfolded = NULL;
    char *folded = NULL;

    CHECK(qrace_draw(circuit, NULL, &unfolded) == QRACE_OK);
    CHECK(qrace_draw(circuit, options, &folded) == QRACE_OK);

    CHECK(strstr(unfolded, CONTINUES_MARK) == NULL);
    CHECK(strstr(folded, CONTINUES_MARK) != NULL);
    qrace_free_string(unfolded);
    qrace_free_string(folded);
    qrace_draw_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_fold_of_minus_one_is_for_lines_as_long_as_the_circuit(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; for int i in [0:39] { h q; }");
    QraceDrawOptions *options = new_options(-1);
    char *drawing = NULL;

    CHECK(qrace_draw(circuit, options, &drawing) == QRACE_OK);

    CHECK(strstr(drawing, CONTINUES_MARK) == NULL);
    qrace_free_string(drawing);
    qrace_draw_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_fold_of_zero_draws_a_column_a_page(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; h q; x q;");
    QraceDrawOptions *options = new_options(0);
    char *drawing = NULL;

    CHECK(qrace_draw(circuit, options, &drawing) == QRACE_OK);

    const char *expected = "   ┌───┐»\n"
                           "q: ┤ H ├»\n"
                           "   └───┘»\n"
                           "«   ┌───┐\n"
                           "«q: ┤ X ├\n"
                           "«   └───┘\n";
    CHECK(strcmp(drawing, expected) == 0);
    qrace_free_string(drawing);
    qrace_draw_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_fold_below_minus_one_is_refused(void) {
    QraceDrawOptions *options = new_options(80);

    CHECK(qrace_draw_options_set_fold(options, -2) == QRACE_INVALID_INPUT);

    const char *expected = "invalid input: a fold is 0 or more, or -1 for none, and is given as -2";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    qrace_draw_options_free(options);
}

int main(void) {
    a_bell_pair_is_drawn_as_qiskit_draws_it();
    an_if_on_what_is_measured_is_drawn_with_its_condition();
    a_wide_circuit_is_folded_at_the_width_it_is_given();
    a_fold_of_minus_one_is_for_lines_as_long_as_the_circuit();
    a_fold_of_zero_draws_a_column_a_page();
    a_fold_below_minus_one_is_refused();
    return 0;
}
