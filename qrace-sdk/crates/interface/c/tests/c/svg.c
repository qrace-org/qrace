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

/* A circuit and counts are drawn as SVG. */

#include <math.h>
#include <string.h>

#include "check.h"

/* What a drawing for a light page is drawn on. */
static const char *WHITE = "#ffffff";
/* What a row of a drawing that goes on below ends with. */
static const char *CONTINUES_MARK = "»";

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

static QraceCounts *count_operations(const char *qasm) {
    QraceQuantumCircuit *circuit = read_circuit(qasm);
    QraceCounts *counts = NULL;
    CHECK(qrace_quantum_circuit_count_ops(circuit, &counts) == QRACE_OK);
    qrace_quantum_circuit_free(circuit);
    return counts;
}

static QraceSvgOptions *new_svg_options(void) {
    QraceSvgOptions *options = NULL;
    CHECK(qrace_svg_options_new(&options) == QRACE_OK);
    CHECK(options != NULL);
    return options;
}

static QraceHistogramOptions *new_histogram_options(void) {
    QraceHistogramOptions *options = NULL;
    CHECK(qrace_histogram_options_new(&options) == QRACE_OK);
    CHECK(options != NULL);
    return options;
}

static char *draw(const QraceQuantumCircuit *circuit, const QraceSvgOptions *options) {
    char *svg = NULL;
    CHECK(qrace_draw_svg(circuit, options, &svg) == QRACE_OK);
    CHECK(strncmp(svg, "<svg ", 5) == 0);
    return svg;
}

static char *draw_histogram(const QraceCounts *counts, const QraceHistogramOptions *options) {
    char *svg = NULL;
    CHECK(qrace_draw_histogram_svg(counts, options, &svg) == QRACE_OK);
    CHECK(strncmp(svg, "<svg ", 5) == 0);
    return svg;
}

/* How wide a drawing is shown. */
static double get_width(const char *svg) {
    const char *width = strstr(svg, " width=\"");
    CHECK(width != NULL);
    return atof(width + strlen(" width=\""));
}

static void no_options_are_the_ones_new_gives(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; h q;");
    QraceCounts *counts = count_operations("qubit q; h q;");
    QraceSvgOptions *svg_options = new_svg_options();
    QraceHistogramOptions *histogram_options = new_histogram_options();

    char *svg = draw(circuit, NULL);
    char *same_svg = draw(circuit, svg_options);
    char *histogram = draw_histogram(counts, NULL);
    char *same_histogram = draw_histogram(counts, histogram_options);

    CHECK(strcmp(svg, same_svg) == 0);
    CHECK(strcmp(histogram, same_histogram) == 0);
    qrace_free_string(same_histogram);
    qrace_free_string(histogram);
    qrace_free_string(same_svg);
    qrace_free_string(svg);
    qrace_histogram_options_free(histogram_options);
    qrace_svg_options_free(svg_options);
    qrace_counts_free(counts);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_is_folded_at_the_columns_it_is_given(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; for int i in [0:29] { h q; }");
    QraceSvgOptions *options = new_svg_options();

    char *folded = draw(circuit, options);
    CHECK(qrace_svg_options_set_fold(options, -1) == QRACE_OK);
    char *unfolded = draw(circuit, options);

    CHECK(strstr(folded, CONTINUES_MARK) != NULL);
    CHECK(strstr(unfolded, CONTINUES_MARK) == NULL);
    CHECK(qrace_svg_options_set_fold(options, -2) == QRACE_INVALID_INPUT);
    qrace_free_string(unfolded);
    qrace_free_string(folded);
    qrace_svg_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_is_folded_to_the_width_it_is_given(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; for int i in [0:9] { h q; }");
    QraceSvgOptions *options = new_svg_options();
    CHECK(qrace_svg_options_set_width(options, 200.0) == QRACE_OK);

    char *folded = draw(circuit, options);

    CHECK(get_width(folded) <= 200.0);
    CHECK(strstr(folded, CONTINUES_MARK) != NULL);
    CHECK(qrace_svg_options_set_width(options, 0.0) == QRACE_INVALID_INPUT);
    CHECK(qrace_svg_options_set_width(options, INFINITY) == QRACE_INVALID_INPUT);
    qrace_free_string(folded);
    qrace_svg_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_is_drawn_larger_and_for_a_dark_page(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; h q;");
    QraceSvgOptions *options = new_svg_options();
    CHECK(qrace_svg_options_set_scale(options, 2.0) == QRACE_OK);
    CHECK(qrace_svg_options_set_theme(options, QRACE_THEME_DARK) == QRACE_OK);

    char *light = draw(circuit, NULL);
    char *dark = draw(circuit, options);

    CHECK(get_width(dark) == 2.0 * get_width(light));
    CHECK(strstr(light, WHITE) != NULL);
    CHECK(strstr(dark, WHITE) == NULL);
    qrace_free_string(dark);
    qrace_free_string(light);
    qrace_svg_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void counts_are_drawn_with_a_bar_a_key(void) {
    QraceCounts *counts = count_operations("qubit q; h q; h q; reset q;");
    QraceHistogramOptions *options = new_histogram_options();
    CHECK(qrace_histogram_options_set_scale(options, 2.0) == QRACE_OK);
    CHECK(qrace_histogram_options_set_theme(options, QRACE_THEME_DARK) == QRACE_OK);

    char *light = draw_histogram(counts, NULL);
    char *dark = draw_histogram(counts, options);

    CHECK(strstr(light, ">h<") != NULL);
    CHECK(strstr(light, ">reset<") != NULL);
    CHECK(get_width(dark) == 2.0 * get_width(light));
    CHECK(strstr(light, WHITE) != NULL);
    CHECK(strstr(dark, WHITE) == NULL);
    qrace_free_string(dark);
    qrace_free_string(light);
    qrace_histogram_options_free(options);
    qrace_counts_free(counts);
}

static void several_runs_are_drawn_in_one_chart_with_their_probabilities(void) {
    QraceCounts *ideal = count_operations("qubit q; h q; h q; reset q; reset q;");
    QraceCounts *noisy = count_operations("qubit q; h q; h q; h q; reset q;");
    QraceHistogramOptions *options = new_histogram_options();
    QraceHistogramRuns *runs = NULL;
    char *svg = NULL;
    CHECK(qrace_histogram_options_set_should_show_probabilities(options, true) == QRACE_OK);
    CHECK(qrace_histogram_runs_new(&runs) == QRACE_OK);
    CHECK(qrace_draw_histogram_of_runs_svg(runs, options, &svg) == QRACE_INVALID_INPUT);
    CHECK(qrace_histogram_runs_add(runs, "ideal", ideal) == QRACE_OK);
    CHECK(qrace_histogram_runs_add(runs, "noisy", noisy) == QRACE_OK);

    CHECK(qrace_draw_histogram_of_runs_svg(runs, options, &svg) == QRACE_OK);

    CHECK(strstr(svg, ">ideal, h: 0.500<") != NULL);
    CHECK(strstr(svg, ">noisy, h: 0.750<") != NULL);
    qrace_free_string(svg);
    qrace_histogram_runs_free(runs);
    qrace_histogram_options_free(options);
    qrace_counts_free(noisy);
    qrace_counts_free(ideal);
}

static void a_scale_nothing_is_shown_at_is_refused(void) {
    QraceSvgOptions *svg_options = new_svg_options();
    QraceHistogramOptions *histogram_options = new_histogram_options();
    const char *expected = "invalid input: a scale is above 0 and at most 1000, and is given as 0";

    CHECK(qrace_svg_options_set_scale(svg_options, 0.0) == QRACE_INVALID_INPUT);
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    CHECK(qrace_svg_options_set_scale(svg_options, -1.0) == QRACE_INVALID_INPUT);
    CHECK(qrace_svg_options_set_scale(svg_options, NAN) == QRACE_INVALID_INPUT);
    CHECK(qrace_svg_options_set_scale(svg_options, 1000.5) == QRACE_INVALID_INPUT);
    CHECK(qrace_histogram_options_set_scale(histogram_options, INFINITY) == QRACE_INVALID_INPUT);

    qrace_histogram_options_free(histogram_options);
    qrace_svg_options_free(svg_options);
}

static void a_circuit_that_cannot_be_evaluated_is_not_drawn(void) {
    QraceQuantumCircuit *circuit = read_circuit("input float theta; qubit q; rx(theta) q;");
    char *svg = "not written to yet";

    CHECK(qrace_draw_svg(circuit, NULL, &svg) == QRACE_INVALID_INPUT);

    CHECK(svg == NULL);
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    no_options_are_the_ones_new_gives();
    a_circuit_is_folded_at_the_columns_it_is_given();
    a_circuit_is_folded_to_the_width_it_is_given();
    a_circuit_is_drawn_larger_and_for_a_dark_page();
    counts_are_drawn_with_a_bar_a_key();
    several_runs_are_drawn_in_one_chart_with_their_probabilities();
    a_scale_nothing_is_shown_at_is_refused();
    a_circuit_that_cannot_be_evaluated_is_not_drawn();
    return 0;
}
