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

/* A circuit is drawn as text, folded or not. */

#include <string.h>

#include "check.h"

static const char *BELL = "qubit[2] q; bit[2] c; h q[0]; cx q[0], q[1]; c = measure q;";
/* Twelve gates in a row: wider than 40 characters, and narrower than 80. */
static const char *WIDE = "qubit q; for int i in [0:11] { h q; }";
/* What ends each line of a drawing that goes on below. */
static const char *CONTINUES_MARK = "»";

static AlqQuantumCircuit *read_circuit(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    return circuit;
}

static AlqDrawOptions *new_options(int32_t fold) {
    AlqDrawOptions *options = NULL;
    CHECK(alq_draw_options_new(&options) == ALQ_OK);
    CHECK(options != NULL);
    CHECK(alq_draw_options_set_fold(options, fold) == ALQ_OK);
    return options;
}

static void a_bell_pair_is_drawn_as_qiskit_draws_it(void) {
    AlqQuantumCircuit *circuit = read_circuit(BELL);
    char *drawing = NULL;

    CHECK(alq_draw(circuit, NULL, &drawing) == ALQ_OK);

    const char *expected = "     ┌───┐     ┌─┐\n"
                           "q_0: ┤ H ├──■──┤M├───\n"
                           "     └───┘┌─┴─┐└╥┘┌─┐\n"
                           "q_1: ─────┤ X ├─╫─┤M├\n"
                           "          └───┘ ║ └╥┘\n"
                           "c: 2/═══════════╩══╩═\n"
                           "                0  1\n";
    CHECK(strcmp(drawing, expected) == 0);
    alq_free_string(drawing);
    alq_quantum_circuit_free(circuit);
}

static void an_if_on_what_is_measured_is_drawn_with_its_condition(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; bit c; c = measure q; if (c) { x q; }");
    char *drawing = NULL;
    char *svg = NULL;

    CHECK(alq_draw(circuit, NULL, &drawing) == ALQ_OK);
    CHECK(alq_draw_svg(circuit, NULL, &svg) == ALQ_OK);

    CHECK(strstr(drawing, "┤ If c ├") != NULL);
    CHECK(strstr(svg, ">If c<") != NULL);
    alq_free_string(drawing);
    alq_free_string(svg);
    alq_quantum_circuit_free(circuit);
}

static void a_wide_circuit_is_folded_at_the_width_it_is_given(void) {
    AlqQuantumCircuit *circuit = read_circuit(WIDE);
    AlqDrawOptions *options = new_options(40);
    char *unfolded = NULL;
    char *folded = NULL;

    CHECK(alq_draw(circuit, NULL, &unfolded) == ALQ_OK);
    CHECK(alq_draw(circuit, options, &folded) == ALQ_OK);

    CHECK(strstr(unfolded, CONTINUES_MARK) == NULL);
    CHECK(strstr(folded, CONTINUES_MARK) != NULL);
    alq_free_string(unfolded);
    alq_free_string(folded);
    alq_draw_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void a_fold_of_minus_one_is_for_lines_as_long_as_the_circuit(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; for int i in [0:39] { h q; }");
    AlqDrawOptions *options = new_options(-1);
    char *drawing = NULL;

    CHECK(alq_draw(circuit, options, &drawing) == ALQ_OK);

    CHECK(strstr(drawing, CONTINUES_MARK) == NULL);
    alq_free_string(drawing);
    alq_draw_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void a_fold_of_zero_draws_a_column_a_page(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; h q; x q;");
    AlqDrawOptions *options = new_options(0);
    char *drawing = NULL;

    CHECK(alq_draw(circuit, options, &drawing) == ALQ_OK);

    const char *expected = "   ┌───┐»\n"
                           "q: ┤ H ├»\n"
                           "   └───┘»\n"
                           "«   ┌───┐\n"
                           "«q: ┤ X ├\n"
                           "«   └───┘\n";
    CHECK(strcmp(drawing, expected) == 0);
    alq_free_string(drawing);
    alq_draw_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void a_fold_below_minus_one_is_refused(void) {
    AlqDrawOptions *options = new_options(80);

    CHECK(alq_draw_options_set_fold(options, -2) == ALQ_INVALID_INPUT);

    const char *expected = "invalid input: a fold is 0 or more, or -1 for none, and is given as -2";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    alq_draw_options_free(options);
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
