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

/* A circuit and counts are drawn as SVG. */

#include <math.h>
#include <string.h>

#include "check.h"

/* What a drawing for a light page is drawn on. */
static const char *WHITE = "#ffffff";
/* What a row of a drawing that goes on below ends with. */
static const char *CONTINUES_MARK = "»";

static AlqQuantumCircuit *read_circuit(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    return circuit;
}

static AlqCounts *count_operations(const char *qasm) {
    AlqQuantumCircuit *circuit = read_circuit(qasm);
    AlqCounts *counts = NULL;
    CHECK(alq_quantum_circuit_count_ops(circuit, &counts) == ALQ_OK);
    alq_quantum_circuit_free(circuit);
    return counts;
}

static AlqSvgOptions *new_svg_options(void) {
    AlqSvgOptions *options = NULL;
    CHECK(alq_svg_options_new(&options) == ALQ_OK);
    CHECK(options != NULL);
    return options;
}

static AlqHistogramOptions *new_histogram_options(void) {
    AlqHistogramOptions *options = NULL;
    CHECK(alq_histogram_options_new(&options) == ALQ_OK);
    CHECK(options != NULL);
    return options;
}

static char *draw(const AlqQuantumCircuit *circuit, const AlqSvgOptions *options) {
    char *svg = NULL;
    CHECK(alq_draw_svg(circuit, options, &svg) == ALQ_OK);
    CHECK(strncmp(svg, "<svg ", 5) == 0);
    return svg;
}

static char *draw_histogram(const AlqCounts *counts, const AlqHistogramOptions *options) {
    char *svg = NULL;
    CHECK(alq_draw_histogram_svg(counts, options, &svg) == ALQ_OK);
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
    AlqQuantumCircuit *circuit = read_circuit("qubit q; h q;");
    AlqCounts *counts = count_operations("qubit q; h q;");
    AlqSvgOptions *svg_options = new_svg_options();
    AlqHistogramOptions *histogram_options = new_histogram_options();

    char *svg = draw(circuit, NULL);
    char *same_svg = draw(circuit, svg_options);
    char *histogram = draw_histogram(counts, NULL);
    char *same_histogram = draw_histogram(counts, histogram_options);

    CHECK(strcmp(svg, same_svg) == 0);
    CHECK(strcmp(histogram, same_histogram) == 0);
    alq_free_string(same_histogram);
    alq_free_string(histogram);
    alq_free_string(same_svg);
    alq_free_string(svg);
    alq_histogram_options_free(histogram_options);
    alq_svg_options_free(svg_options);
    alq_counts_free(counts);
    alq_quantum_circuit_free(circuit);
}

static void a_circuit_is_folded_at_the_columns_it_is_given(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; for int i in [0:29] { h q; }");
    AlqSvgOptions *options = new_svg_options();

    char *folded = draw(circuit, options);
    CHECK(alq_svg_options_set_fold(options, -1) == ALQ_OK);
    char *unfolded = draw(circuit, options);

    CHECK(strstr(folded, CONTINUES_MARK) != NULL);
    CHECK(strstr(unfolded, CONTINUES_MARK) == NULL);
    CHECK(alq_svg_options_set_fold(options, -2) == ALQ_INVALID_INPUT);
    alq_free_string(unfolded);
    alq_free_string(folded);
    alq_svg_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void a_circuit_is_drawn_larger_and_for_a_dark_page(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; h q;");
    AlqSvgOptions *options = new_svg_options();
    CHECK(alq_svg_options_set_scale(options, 2.0) == ALQ_OK);
    CHECK(alq_svg_options_set_theme(options, ALQ_THEME_DARK) == ALQ_OK);

    char *light = draw(circuit, NULL);
    char *dark = draw(circuit, options);

    CHECK(get_width(dark) == 2.0 * get_width(light));
    CHECK(strstr(light, WHITE) != NULL);
    CHECK(strstr(dark, WHITE) == NULL);
    alq_free_string(dark);
    alq_free_string(light);
    alq_svg_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void counts_are_drawn_with_a_bar_a_key(void) {
    AlqCounts *counts = count_operations("qubit q; h q; h q; reset q;");
    AlqHistogramOptions *options = new_histogram_options();
    CHECK(alq_histogram_options_set_scale(options, 2.0) == ALQ_OK);
    CHECK(alq_histogram_options_set_theme(options, ALQ_THEME_DARK) == ALQ_OK);

    char *light = draw_histogram(counts, NULL);
    char *dark = draw_histogram(counts, options);

    CHECK(strstr(light, ">h<") != NULL);
    CHECK(strstr(light, ">reset<") != NULL);
    CHECK(get_width(dark) == 2.0 * get_width(light));
    CHECK(strstr(light, WHITE) != NULL);
    CHECK(strstr(dark, WHITE) == NULL);
    alq_free_string(dark);
    alq_free_string(light);
    alq_histogram_options_free(options);
    alq_counts_free(counts);
}

static void a_scale_nothing_is_shown_at_is_refused(void) {
    AlqSvgOptions *svg_options = new_svg_options();
    AlqHistogramOptions *histogram_options = new_histogram_options();
    const char *expected = "invalid input: a scale is above 0 and at most 1000, and is given as 0";

    CHECK(alq_svg_options_set_scale(svg_options, 0.0) == ALQ_INVALID_INPUT);
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    CHECK(alq_svg_options_set_scale(svg_options, -1.0) == ALQ_INVALID_INPUT);
    CHECK(alq_svg_options_set_scale(svg_options, NAN) == ALQ_INVALID_INPUT);
    CHECK(alq_svg_options_set_scale(svg_options, 1000.5) == ALQ_INVALID_INPUT);
    CHECK(alq_histogram_options_set_scale(histogram_options, INFINITY) == ALQ_INVALID_INPUT);

    alq_histogram_options_free(histogram_options);
    alq_svg_options_free(svg_options);
}

static void a_circuit_that_cannot_be_evaluated_is_not_drawn(void) {
    AlqQuantumCircuit *circuit = read_circuit("input float theta; qubit q; rx(theta) q;");
    char *svg = "not written to yet";

    CHECK(alq_draw_svg(circuit, NULL, &svg) == ALQ_INVALID_INPUT);

    CHECK(svg == NULL);
    alq_quantum_circuit_free(circuit);
}

int main(void) {
    no_options_are_the_ones_new_gives();
    a_circuit_is_folded_at_the_columns_it_is_given();
    a_circuit_is_drawn_larger_and_for_a_dark_page();
    counts_are_drawn_with_a_bar_a_key();
    a_scale_nothing_is_shown_at_is_refused();
    a_circuit_that_cannot_be_evaluated_is_not_drawn();
    return 0;
}
