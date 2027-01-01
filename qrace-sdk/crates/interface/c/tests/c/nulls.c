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

/* A null pointer, or text that is not UTF-8, is refused with a status and never a crash. */

#include <string.h>

#include "check.h"

/* Text no program can be: 0xff is in no UTF-8 text. */
static const char *NOT_UTF8 = "q\xff";

/* Whether the last call was refused for a null argument of some name. */
static bool is_refused_as_null(QraceStatus status, const char *name) {
    char expected[64];
    snprintf(expected, sizeof expected, "invalid input: '%s' is null", name);
    return status == QRACE_INVALID_INPUT && strcmp(qrace_last_error_message(), expected) == 0;
}

static bool is_refused_as_not_utf8(QraceStatus status, const char *name) {
    char expected[64];
    snprintf(expected, sizeof expected, "invalid input: '%s' is not UTF-8 text", name);
    return status == QRACE_INVALID_INPUT && strcmp(qrace_last_error_message(), expected) == 0;
}

static void a_program_is_not_converted_from_null_or_into_null(void) {
    char *converted = NULL;

    CHECK(is_refused_as_null(qrace_convert_qasm2(NULL, &converted), "qasm"));
    CHECK(is_refused_as_not_utf8(qrace_convert_qasm2(NOT_UTF8, &converted), "qasm"));
    CHECK(is_refused_as_null(qrace_convert_qasm2("OPENQASM 2.0;", NULL), "converted"));
    CHECK(converted == NULL);
}

static void a_circuit_is_not_made_into_null(void) {
    CHECK(is_refused_as_null(qrace_quantum_circuit_new(1, 1, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_from_qasm("qubit q;", NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_from_qasm_file("bell.qasm", NULL), "circuit"));
}

static void a_circuit_is_not_read_from_null_or_from_what_is_not_utf8(void) {
    QraceQuantumCircuit *circuit = NULL;

    CHECK(is_refused_as_null(qrace_quantum_circuit_from_qasm(NULL, &circuit), "qasm"));
    CHECK(is_refused_as_not_utf8(qrace_quantum_circuit_from_qasm(NOT_UTF8, &circuit), "qasm"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_from_qasm_file(NULL, &circuit), "path"));
    CHECK(is_refused_as_not_utf8(qrace_quantum_circuit_from_qasm_file(NOT_UTF8, &circuit), "path"));
    CHECK(circuit == NULL);
}

static void a_null_circuit_is_refused_by_every_function(void) {
    size_t number = 0;
    QraceRegister reg;
    char *qasm = NULL;
    const char *name = NULL;
    QraceQuantumCircuit *made = NULL;
    QraceCounts *ops = NULL;
    QraceInstructions *instructions = NULL;

    CHECK(is_refused_as_null(qrace_quantum_circuit_add_quantum_register(NULL, 1, "a"), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_add_classical_register(NULL, 1, "a"), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_append(NULL, "h", NULL, 0, &number, 1), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_measure(NULL, 0, 0), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_measure_all(NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_reset(NULL, 0), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_barrier(NULL, NULL, 0), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_delay(NULL, 1.0, NULL, 0, "ns"), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_depth(NULL, &number), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_size(NULL, &number), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_count_ops(NULL, &ops), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_instructions(NULL, &instructions), "circuit"));
    CHECK(is_refused_as_null(qrace_instructions_get_count(NULL, &number), "instructions"));
    CHECK(is_refused_as_null(qrace_instructions_get_name(NULL, 0, &name), "instructions"));
    qrace_instructions_free(NULL);
    CHECK(is_refused_as_null(qrace_quantum_circuit_num_qubits(NULL, &number), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_num_clbits(NULL, &number), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_qreg_count(NULL, &number), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_qreg(NULL, 0, &reg), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_creg_count(NULL, &number), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_creg(NULL, 0, &reg), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_to_qasm(NULL, &qasm), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_parameter_count(NULL, &number), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_parameter(NULL, 0, &name), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_assign_parameters(NULL, NULL, 0, NULL, 0, &made),
                             "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_copy(NULL, &made), "circuit"));
    qrace_quantum_circuit_free(NULL);
}

static void what_is_added_to_a_circuit_is_not_null_or_what_is_not_utf8(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(2, 2, &circuit) == QRACE_OK);
    size_t qubit = 0;

    CHECK(is_refused_as_null(qrace_quantum_circuit_add_quantum_register(circuit, 1, NULL), "name"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_add_classical_register(circuit, 1, NULL), "name"));
    CHECK(is_refused_as_not_utf8(qrace_quantum_circuit_add_quantum_register(circuit, 1, NOT_UTF8),
                                 "name"));
    CHECK(is_refused_as_not_utf8(qrace_quantum_circuit_add_classical_register(circuit, 1, NOT_UTF8),
                                 "name"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_append(circuit, NULL, NULL, 0, &qubit, 1), "name"));
    CHECK(is_refused_as_not_utf8(qrace_quantum_circuit_append(circuit, NOT_UTF8, NULL, 0, &qubit, 1),
                                 "name"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_append(circuit, "rz", NULL, 1, &qubit, 1),
                             "params"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_append(circuit, "h", NULL, 0, NULL, 1), "qubits"));
    const char *const angles[] = {NULL};
    const char *const bytes[] = {NOT_UTF8};
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_append_expressions(circuit, "rz", NULL, 1, &qubit, 1), "params"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_append_expressions(circuit, "rz", angles, 1, &qubit, 1), "params[0]"));
    CHECK(is_refused_as_not_utf8(
        qrace_quantum_circuit_append_expressions(circuit, "rz", bytes, 1, &qubit, 1), "params[0]"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_barrier(circuit, NULL, 2), "qubits"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_delay(circuit, 1.0, NULL, 2, "ns"), "qubits"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_delay(circuit, 1.0, NULL, 0, NULL), "unit"));
    CHECK(is_refused_as_not_utf8(qrace_quantum_circuit_delay(circuit, 1.0, NULL, 0, NOT_UTF8),
                                 "unit"));
    qrace_quantum_circuit_free(circuit);
}

static void what_is_read_of_a_circuit_is_not_written_to_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(2, 2, &circuit) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_quantum_circuit_num_qubits(circuit, NULL), "num_qubits"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_num_clbits(circuit, NULL), "num_clbits"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_qreg_count(circuit, NULL), "count"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_qreg(circuit, 0, NULL), "qreg"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_creg_count(circuit, NULL), "count"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_creg(circuit, 0, NULL), "creg"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_to_qasm(circuit, NULL), "qasm"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_parameter_count(circuit, NULL), "count"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_depth(circuit, NULL), "depth"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_size(circuit, NULL), "size"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_count_ops(circuit, NULL), "counts"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_get_instructions(circuit, NULL), "instructions"));
    qrace_quantum_circuit_free(circuit);
}

static void parameters_are_not_read_into_null_or_named_by_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceQuantumCircuit *assigned = NULL;
    CHECK(qrace_quantum_circuit_from_qasm("input float theta; qubit q;", &circuit) == QRACE_OK);
    const char *no_name[] = {NULL};
    const char *not_utf8[] = {"theta", NOT_UTF8};
    const char *names[] = {"theta"};
    double values[] = {0.5, 0.5};

    CHECK(is_refused_as_null(qrace_quantum_circuit_get_parameter(circuit, 0, NULL), "name"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_copy(circuit, NULL), "copy"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_assign_parameters(circuit, NULL, 1, values, 1, &assigned), "names"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_assign_parameters(circuit, no_name, 1, values, 1, &assigned),
        "names[0]"));
    CHECK(is_refused_as_not_utf8(
        qrace_quantum_circuit_assign_parameters(circuit, not_utf8, 2, values, 2, &assigned),
        "names[1]"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_assign_parameters(circuit, names, 1, NULL, 1, &assigned), "values"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_assign_parameters(circuit, names, 1, values, 1, NULL), "assigned"));
    CHECK(assigned == NULL);
    qrace_quantum_circuit_free(circuit);
}

static void a_drawing_is_not_made_of_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);
    char *drawing = NULL;

    CHECK(is_refused_as_null(qrace_draw(NULL, NULL, &drawing), "circuit"));
    CHECK(is_refused_as_null(qrace_draw(circuit, NULL, NULL), "drawing"));
    CHECK(is_refused_as_null(qrace_draw_options_new(NULL), "options"));
    CHECK(is_refused_as_null(qrace_draw_options_set_fold(NULL, 80), "options"));
    qrace_draw_options_free(NULL);
    qrace_quantum_circuit_free(circuit);
}

static void an_svg_is_not_made_of_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceCounts *counts = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);
    CHECK(qrace_quantum_circuit_count_ops(circuit, &counts) == QRACE_OK);
    char *svg = NULL;

    CHECK(is_refused_as_null(qrace_draw_svg(NULL, NULL, &svg), "circuit"));
    CHECK(is_refused_as_null(qrace_draw_svg(circuit, NULL, NULL), "svg"));
    CHECK(is_refused_as_null(qrace_svg_options_new(NULL), "options"));
    CHECK(is_refused_as_null(qrace_svg_options_set_fold(NULL, 1), "options"));
    CHECK(is_refused_as_null(qrace_svg_options_set_width(NULL, 100.0), "options"));
    CHECK(is_refused_as_null(qrace_svg_options_set_scale(NULL, 1.0), "options"));
    CHECK(is_refused_as_null(qrace_svg_options_set_theme(NULL, QRACE_THEME_DARK), "options"));
    CHECK(is_refused_as_null(qrace_draw_histogram_svg(NULL, NULL, &svg), "counts"));
    CHECK(is_refused_as_null(qrace_draw_histogram_svg(counts, NULL, NULL), "svg"));
    CHECK(is_refused_as_null(qrace_histogram_options_new(NULL), "options"));
    CHECK(is_refused_as_null(qrace_histogram_options_set_scale(NULL, 1.0), "options"));
    CHECK(is_refused_as_null(qrace_histogram_options_set_theme(NULL, QRACE_THEME_DARK), "options"));
    CHECK(svg == NULL);
    qrace_svg_options_free(NULL);
    qrace_histogram_options_free(NULL);
    qrace_counts_free(counts);
    qrace_quantum_circuit_free(circuit);
}

static void a_histogram_of_runs_is_not_made_of_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceCounts *counts = NULL;
    QraceHistogramRuns *runs = NULL;
    char *svg = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);
    CHECK(qrace_quantum_circuit_count_ops(circuit, &counts) == QRACE_OK);
    CHECK(qrace_histogram_runs_new(&runs) == QRACE_OK);

    CHECK(is_refused_as_null(
        qrace_histogram_options_set_should_show_probabilities(NULL, true), "options"));
    CHECK(is_refused_as_null(qrace_histogram_runs_new(NULL), "runs"));
    CHECK(is_refused_as_null(qrace_histogram_runs_add(NULL, "a", counts), "runs"));
    CHECK(is_refused_as_null(qrace_histogram_runs_add(runs, NULL, counts), "name"));
    CHECK(is_refused_as_null(qrace_histogram_runs_add(runs, "a", NULL), "counts"));
    CHECK(is_refused_as_null(qrace_draw_histogram_of_runs_svg(NULL, NULL, &svg), "runs"));
    CHECK(is_refused_as_null(qrace_draw_histogram_of_runs_svg(runs, NULL, NULL), "svg"));
    CHECK(svg == NULL);
    qrace_histogram_runs_free(NULL);
    qrace_histogram_runs_free(runs);
    qrace_counts_free(counts);
    qrace_quantum_circuit_free(circuit);
}

static void latex_is_not_made_of_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    char *latex = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_draw_latex(NULL, NULL, &latex), "circuit"));
    CHECK(is_refused_as_null(qrace_draw_latex(circuit, NULL, NULL), "latex"));
    CHECK(is_refused_as_null(qrace_latex_options_new(NULL), "options"));
    CHECK(is_refused_as_null(qrace_latex_options_set_fold(NULL, 1), "options"));
    CHECK(latex == NULL);
    qrace_latex_options_free(NULL);
    qrace_quantum_circuit_free(circuit);
}

static void a_simulation_is_not_run_on_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(1, 1, &circuit) == QRACE_OK);
    QraceSimulationResult *result = NULL;

    CHECK(is_refused_as_null(qrace_simulate(NULL, NULL, &result), "circuit"));
    CHECK(is_refused_as_null(qrace_simulate(circuit, NULL, NULL), "result"));
    CHECK(is_refused_as_null(qrace_simulation_options_new(NULL), "options"));
    CHECK(is_refused_as_null(qrace_simulation_options_set_shots(NULL, 1), "options"));
    CHECK(is_refused_as_null(qrace_simulation_options_set_seed(NULL, 1), "options"));
    CHECK(is_refused_as_null(qrace_simulation_options_set_max_qubits(NULL, 1), "options"));
    qrace_simulation_options_free(NULL);
    qrace_quantum_circuit_free(circuit);
}

static void noise_is_not_set_on_null_or_to_null(void) {
    QraceSimulationOptions *options = NULL;
    QraceNoiseModel *noise = NULL;
    CHECK(qrace_simulation_options_new(&options) == QRACE_OK);
    CHECK(qrace_noise_model_new(&noise) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_noise_model_new(NULL), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_bit_flip(NULL, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_phase_flip(NULL, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_depolarizing(NULL, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_depolarizing_two_qubit(NULL, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_readout_0_as_1(NULL, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_readout_1_as_0(NULL, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_relaxation(NULL, 1.0, 1.0, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_set_depolarizing_pair(NULL, 0.0), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_add_local(NULL, NULL, NULL, 0, noise), "noise"));
    CHECK(is_refused_as_null(qrace_noise_model_add_local(noise, NULL, NULL, 1, noise), "qubits"));
    CHECK(is_refused_as_null(qrace_noise_model_add_local(noise, NULL, NULL, 0, NULL), "local"));
    CHECK(is_refused_as_null(qrace_simulation_options_set_noise(NULL, noise), "options"));
    CHECK(is_refused_as_null(qrace_simulation_options_set_noise(options, NULL), "noise"));
    qrace_noise_model_free(NULL);
    qrace_noise_model_free(noise);
    qrace_simulation_options_free(options);
}

static void a_result_is_not_read_from_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(1, 1, &circuit) == QRACE_OK);
    QraceSimulationResult *result = NULL;
    CHECK(qrace_simulate(circuit, NULL, &result) == QRACE_OK);
    QraceCounts *counts = NULL;
    uint64_t number = 0;

    CHECK(is_refused_as_null(qrace_simulation_result_get_counts(NULL, &counts), "result"));
    CHECK(is_refused_as_null(qrace_simulation_result_get_counts(result, NULL), "counts"));
    CHECK(is_refused_as_null(qrace_simulation_result_get_shots(NULL, &number), "result"));
    CHECK(is_refused_as_null(qrace_simulation_result_get_shots(result, NULL), "shots"));
    CHECK(is_refused_as_null(qrace_simulation_result_get_seed(NULL, &number), "result"));
    CHECK(is_refused_as_null(qrace_simulation_result_get_seed(result, NULL), "seed"));
    qrace_simulation_result_free(NULL);
    qrace_simulation_result_free(result);
    qrace_quantum_circuit_free(circuit);
}

static void counts_are_not_read_from_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(1, 1, &circuit) == QRACE_OK);
    QraceSimulationResult *result = NULL;
    CHECK(qrace_simulate(circuit, NULL, &result) == QRACE_OK);
    QraceCounts *counts = NULL;
    CHECK(qrace_simulation_result_get_counts(result, &counts) == QRACE_OK);
    size_t count = 0;
    QraceCount entry;

    CHECK(is_refused_as_null(qrace_counts_from_list(NULL, 0, NULL, 0, NULL), "counts"));
    CHECK(is_refused_as_null(qrace_counts_get_count(NULL, &count), "counts"));
    CHECK(is_refused_as_null(qrace_counts_get_count(counts, NULL), "count"));
    CHECK(is_refused_as_null(qrace_counts_get(NULL, 0, &entry), "counts"));
    CHECK(is_refused_as_null(qrace_counts_get(counts, 0, NULL), "entry"));
    qrace_counts_free(NULL);
    qrace_counts_free(counts);
    qrace_simulation_result_free(result);
    qrace_quantum_circuit_free(circuit);
}

static void a_state_is_not_read_from_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);
    QraceStatevector *statevector = NULL;
    const QraceComplex *amplitudes = NULL;
    QraceComplex amplitude = {0, 0};
    const double *probabilities = NULL;
    size_t amplitude_count = 0;
    size_t probabilities_count = 0;
    size_t num_qubits = 0;

    CHECK(is_refused_as_null(qrace_get_statevector(NULL, &statevector), "circuit"));
    CHECK(is_refused_as_null(qrace_get_statevector(circuit, NULL), "statevector"));
    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    CHECK(is_refused_as_null(qrace_statevector_get_amplitudes(NULL, &amplitudes, &amplitude_count),
                             "statevector"));
    CHECK(is_refused_as_null(qrace_statevector_get_amplitudes(statevector, NULL, &amplitude_count),
                             "amplitudes"));
    CHECK(is_refused_as_null(qrace_statevector_get_amplitudes(statevector, &amplitudes, NULL),
                             "amplitude_count"));
    CHECK(amplitudes == NULL);
    CHECK(is_refused_as_null(
        qrace_statevector_get_probabilities(NULL, &probabilities, &probabilities_count),
        "statevector"));
    CHECK(is_refused_as_null(
        qrace_statevector_get_probabilities(statevector, NULL, &probabilities_count),
        "probabilities"));
    CHECK(is_refused_as_null(qrace_statevector_get_probabilities(statevector, &probabilities, NULL),
                             "probabilities_count"));
    CHECK(probabilities == NULL);
    CHECK(is_refused_as_null(qrace_statevector_get_amplitude(NULL, 0, &amplitude), "statevector"));
    CHECK(is_refused_as_null(qrace_statevector_get_amplitude(statevector, 0, NULL), "amplitude"));
    CHECK(is_refused_as_null(qrace_statevector_num_qubits(NULL, &num_qubits), "statevector"));
    CHECK(is_refused_as_null(qrace_statevector_num_qubits(statevector, NULL), "num_qubits"));
    CHECK(qrace_statevector_get_memory_size(NULL) == 0);
    qrace_statevector_free(NULL);
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
}

static void an_observable_is_not_made_of_null_or_read_into_null(void) {
    QraceSparsePauliOp *observable = NULL;
    QraceSparsePauliOp *copy = NULL;
    QracePauliTerm term;
    const char *labels[] = {"Z"};
    const char *no_label[] = {NULL};
    const char *not_utf8[] = {NOT_UTF8};
    double coefficients[] = {1.0};
    size_t number = 0;

    CHECK(is_refused_as_null(qrace_sparse_pauli_op_from_list(NULL, 1, coefficients, 1, &observable),
                             "labels"));
    CHECK(is_refused_as_null(
        qrace_sparse_pauli_op_from_list(no_label, 1, coefficients, 1, &observable), "labels[0]"));
    CHECK(is_refused_as_not_utf8(
        qrace_sparse_pauli_op_from_list(not_utf8, 1, coefficients, 1, &observable), "labels[0]"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_from_list(labels, 1, NULL, 1, &observable),
                             "coefficients"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_from_list(labels, 1, coefficients, 1, NULL),
                             "observable"));
    CHECK(observable == NULL);
    CHECK(qrace_sparse_pauli_op_from_list(labels, 1, coefficients, 1, &observable) == QRACE_OK);
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_num_qubits(NULL, &number), "observable"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_num_qubits(observable, NULL), "num_qubits"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_get_term_count(NULL, &number), "observable"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_get_term_count(observable, NULL), "count"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_get_term(NULL, 0, &term), "observable"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_get_term(observable, 0, NULL), "term"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_copy(NULL, &copy), "observable"));
    CHECK(is_refused_as_null(qrace_sparse_pauli_op_copy(observable, NULL), "copy"));
    qrace_sparse_pauli_op_free(NULL);
    qrace_sparse_pauli_op_free(observable);
}

static void a_gradient_is_not_of_null_or_read_into_null(void) {
    const char *names[] = {"a"};
    const char *no_name[] = {NULL};
    const double angles[] = {0.5};
    const char *label = "Z";
    const double coefficient = 1.0;
    const double *values = NULL;
    size_t count = 0;
    QraceQuantumCircuit *circuit = NULL;
    QraceSparsePauliOp *observable = NULL;
    QraceGradient *gradient = NULL;
    CHECK(qrace_quantum_circuit_from_qasm("input float a; qubit q; rx(a) q;", &circuit) == QRACE_OK);
    CHECK(qrace_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &observable) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_get_gradient(NULL, names, 1, angles, 1, observable, &gradient),
                             "circuit"));
    CHECK(is_refused_as_null(qrace_get_gradient(circuit, NULL, 1, angles, 1, observable, &gradient),
                             "names"));
    CHECK(is_refused_as_null(
        qrace_get_gradient(circuit, no_name, 1, angles, 1, observable, &gradient), "names[0]"));
    CHECK(is_refused_as_null(qrace_get_gradient(circuit, names, 1, NULL, 1, observable, &gradient),
                             "values"));
    CHECK(is_refused_as_null(qrace_get_gradient(circuit, names, 1, angles, 1, NULL, &gradient),
                             "observable"));
    CHECK(is_refused_as_null(qrace_get_gradient(circuit, names, 1, angles, 1, observable, NULL),
                             "gradient"));
    CHECK(gradient == NULL);
    CHECK(qrace_get_gradient(circuit, names, 1, angles, 1, observable, &gradient) == QRACE_OK);
    CHECK(is_refused_as_null(qrace_gradient_get_values(NULL, &values, &count), "gradient"));
    CHECK(is_refused_as_null(qrace_gradient_get_values(gradient, NULL, &count), "values"));
    CHECK(is_refused_as_null(qrace_gradient_get_values(gradient, &values, NULL), "value_count"));
    qrace_gradient_free(NULL);
    qrace_gradient_free(gradient);
    qrace_sparse_pauli_op_free(observable);
    qrace_quantum_circuit_free(circuit);
}

static void what_a_state_does_is_not_with_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceStatevector *state = NULL;
    QraceStatevector *other = NULL;
    QraceMeasuredState *measured = NULL;
    QraceCounts *counts = NULL;
    char *value = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);
    CHECK(qrace_statevector_from_label("0", &state) == QRACE_OK);
    CHECK(qrace_statevector_measure(state, NULL, 0, NULL, &measured) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_statevector_from_label(NULL, &other), "label"));
    CHECK(is_refused_as_null(qrace_statevector_from_label("0", NULL), "statevector"));
    CHECK(is_refused_as_null(qrace_statevector_evolve(NULL, circuit, &other), "statevector"));
    CHECK(is_refused_as_null(qrace_statevector_evolve(state, NULL, &other), "circuit"));
    CHECK(is_refused_as_null(qrace_statevector_evolve(state, circuit, NULL), "evolved"));
    CHECK(is_refused_as_null(qrace_statevector_sample_counts(NULL, 1, NULL, &counts),
                             "statevector"));
    CHECK(is_refused_as_null(qrace_statevector_sample_counts(state, 1, NULL, NULL), "counts"));
    CHECK(is_refused_as_null(qrace_statevector_measure(state, NULL, 1, NULL, &measured), "qubits"));
    CHECK(is_refused_as_null(qrace_statevector_measure(state, NULL, 0, NULL, NULL), "measured"));
    CHECK(is_refused_as_null(qrace_measured_state_get_value(NULL, &value), "measured"));
    CHECK(is_refused_as_null(qrace_measured_state_get_statevector(NULL, &other), "measured"));
    qrace_measured_state_free(NULL);
    qrace_statevector_free(state);
    qrace_quantum_circuit_free(circuit);
}

static void an_expectation_value_is_not_of_null_or_written_to_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceStatevector *statevector = NULL;
    QraceCounts *counts = NULL;
    QraceSparsePauliOp *observable = NULL;
    const char *labels[] = {"Z"};
    double coefficients[] = {1.0};
    double value = 0;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);
    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    CHECK(qrace_quantum_circuit_count_ops(circuit, &counts) == QRACE_OK);
    CHECK(qrace_sparse_pauli_op_from_list(labels, 1, coefficients, 1, &observable) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_statevector_expectation_value(NULL, observable, &value),
                             "statevector"));
    CHECK(is_refused_as_null(qrace_statevector_expectation_value(statevector, NULL, &value),
                             "observable"));
    CHECK(is_refused_as_null(qrace_statevector_expectation_value(statevector, observable, NULL),
                             "value"));
    CHECK(is_refused_as_null(qrace_get_expectation_value(NULL, observable, &value), "circuit"));
    CHECK(is_refused_as_null(qrace_get_expectation_value(circuit, NULL, &value), "observable"));
    CHECK(is_refused_as_null(qrace_get_expectation_value(circuit, observable, NULL), "value"));
    CHECK(is_refused_as_null(qrace_estimate_expectation_value(NULL, observable, NULL, &value),
                             "circuit"));
    CHECK(is_refused_as_null(qrace_estimate_expectation_value(circuit, NULL, NULL, &value),
                             "observable"));
    CHECK(is_refused_as_null(qrace_estimate_expectation_value(circuit, observable, NULL, NULL),
                             "value"));
    CHECK(is_refused_as_null(qrace_get_expectation_value_of_counts(NULL, observable, &value),
                             "counts"));
    CHECK(is_refused_as_null(qrace_get_expectation_value_of_counts(counts, NULL, &value),
                             "observable"));
    qrace_sparse_pauli_op_free(observable);
    qrace_counts_free(counts);
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
}

static void circuits_are_not_combined_with_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceQuantumCircuit *made = NULL;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);

    CHECK(is_refused_as_null(
        qrace_quantum_circuit_compose(NULL, circuit, NULL, 0, NULL, 0, &made), "circuit"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_compose(circuit, NULL, NULL, 0, NULL, 0, &made), "other"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_compose(circuit, circuit, NULL, 1, NULL, 0, &made), "qubits"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_compose(circuit, circuit, NULL, 0, NULL, 1, &made), "clbits"));
    CHECK(is_refused_as_null(
        qrace_quantum_circuit_compose(circuit, circuit, NULL, 0, NULL, 0, NULL), "composed"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_inverse(NULL, &made), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_inverse(circuit, NULL), "inverse"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_control(NULL, 1, &made), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_control(circuit, 1, NULL), "controlled"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_power(NULL, 1, &made), "circuit"));
    CHECK(is_refused_as_null(qrace_quantum_circuit_power(circuit, 1, NULL), "power"));
    qrace_quantum_circuit_free(circuit);
}

static void a_ready_made_circuit_is_not_made_of_null_or_into_null(void) {
    const QraceEntanglement entanglement = QRACE_ENTANGLEMENT_LINEAR;
    const char *marked_states[] = {"1"};
    const char *no_state[] = {NULL};
    const char *not_utf8[] = {NOT_UTF8};
    const QraceComplex state[] = {{1.0, 0.0}, {0.0, 0.0}};
    QraceQuantumCircuit *gate = NULL;
    QraceQuantumCircuit *made = NULL;
    CHECK(qrace_quantum_circuit_from_qasm("qubit q; z q;", &gate) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_qft(1, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_phase_estimation(1, NULL, &made), "unitary"));
    CHECK(is_refused_as_null(qrace_phase_estimation(1, gate, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_grover_oracle(NULL, 1, &made), "marked_states"));
    CHECK(is_refused_as_null(qrace_grover_oracle(no_state, 1, &made), "marked_states[0]"));
    CHECK(is_refused_as_not_utf8(qrace_grover_oracle(not_utf8, 1, &made), "marked_states[0]"));
    CHECK(is_refused_as_null(qrace_grover_oracle(marked_states, 1, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_grover_operator(NULL, gate, &made), "oracle"));
    CHECK(is_refused_as_null(qrace_grover_operator(gate, NULL, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_optimal_num_iterations(1, 2, NULL), "num_iterations"));
    CHECK(is_refused_as_null(qrace_real_amplitudes(1, entanglement, 1, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_efficient_su2(1, entanglement, 1, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_qaoa_ansatz(NULL, 1, &made), "cost_operator"));
    CHECK(is_refused_as_null(qrace_adder(1, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_multiplier(1, NULL), "circuit"));
    CHECK(is_refused_as_null(qrace_prepare_state(NULL, 2, &made), "amplitudes"));
    CHECK(is_refused_as_null(qrace_prepare_state(state, 2, NULL), "circuit"));
    CHECK(made == NULL);
    qrace_quantum_circuit_free(gate);
}

static void a_target_is_not_made_of_null_or_read_into_null(void) {
    QraceTarget *target = NULL;
    QraceTarget *copy = NULL;
    QraceCoupling coupling;
    const size_t *qubits = NULL;
    size_t count = 0;

    CHECK(is_refused_as_null(qrace_target_new(1, NULL, 1, NULL, 0, &target), "couplings"));
    CHECK(is_refused_as_null(qrace_target_new(1, NULL, 0, NULL, 1, &target), "basis_gates"));
    CHECK(is_refused_as_null(qrace_target_new(1, NULL, 0, NULL, 0, NULL), "target"));
    CHECK(is_refused_as_null(qrace_target_from_device_config(NULL, &target), "text"));
    CHECK(is_refused_as_null(qrace_target_from_device_config("{}", NULL), "target"));
    CHECK(qrace_target_new(1, NULL, 0, NULL, 0, &target) == QRACE_OK);
    CHECK(is_refused_as_null(qrace_target_get_qubits(NULL, &qubits, &count), "target"));
    CHECK(is_refused_as_null(qrace_target_get_qubits(target, NULL, &count), "qubits"));
    CHECK(is_refused_as_null(qrace_target_get_qubits(target, &qubits, NULL), "qubit_count"));
    CHECK(is_refused_as_null(qrace_target_get_coupling_count(NULL, &count), "target"));
    CHECK(is_refused_as_null(qrace_target_get_coupling_count(target, NULL), "count"));
    CHECK(is_refused_as_null(qrace_target_get_coupling(NULL, 0, &coupling), "target"));
    CHECK(is_refused_as_null(qrace_target_copy(NULL, &copy), "target"));
    CHECK(is_refused_as_null(qrace_target_copy(target, NULL), "copy"));
    qrace_target_free(target);
    qrace_target_free(NULL);
}

static void a_circuit_is_not_fitted_to_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceTarget *target = NULL;
    QraceFittedCircuit *fitted = NULL;
    const size_t *qubits = NULL;
    size_t count = 0;
    CHECK(qrace_quantum_circuit_new(1, 0, &circuit) == QRACE_OK);
    CHECK(qrace_target_new(1, NULL, 0, (const char *[]){"U"}, 1, &target) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_transpile_options_new(NULL), "options"));
    CHECK(is_refused_as_null(qrace_transpile_options_set_optimization_level(NULL, 1), "options"));
    CHECK(is_refused_as_null(qrace_transpile_options_set_initial_layout(NULL, NULL, 0), "options"));
    CHECK(is_refused_as_null(qrace_transpile_options_set_should_reset_qubits(NULL, true), "options"));
    CHECK(is_refused_as_null(qrace_transpile(NULL, target, NULL, &fitted), "circuit"));
    CHECK(is_refused_as_null(qrace_transpile(circuit, NULL, NULL, &fitted), "target"));
    CHECK(is_refused_as_null(qrace_transpile(circuit, target, NULL, NULL), "fitted"));
    CHECK(is_refused_as_null(qrace_fitted_circuit_get_circuit(NULL, &circuit), "fitted"));
    CHECK(circuit == NULL);
    CHECK(is_refused_as_null(qrace_fitted_circuit_get_initial_layout(NULL, &qubits, &count),
                             "fitted"));
    CHECK(is_refused_as_null(qrace_fitted_circuit_get_final_layout(NULL, &qubits, &count), "fitted"));
    qrace_transpile_options_free(NULL);
    qrace_fitted_circuit_free(NULL);
    qrace_target_free(target);
}

static void shots_are_not_counted_from_null_or_into_null(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceMeasuredBits *measured = NULL;
    QraceCounts *counts = NULL;
    CHECK(qrace_quantum_circuit_new(1, 1, &circuit) == QRACE_OK);

    CHECK(is_refused_as_null(qrace_measured_bits_new(NULL), "measured"));
    CHECK(qrace_measured_bits_new(&measured) == QRACE_OK);
    CHECK(is_refused_as_null(qrace_measured_bits_set(NULL, "c", NULL, 0), "measured"));
    CHECK(is_refused_as_null(qrace_measured_bits_set(measured, NULL, NULL, 0), "name"));
    CHECK(is_refused_as_not_utf8(qrace_measured_bits_set(measured, NOT_UTF8, NULL, 0), "name"));
    CHECK(is_refused_as_null(qrace_measured_bits_set(measured, "c", NULL, 1), "values"));
    CHECK(is_refused_as_null(qrace_get_counts_of_shots(NULL, measured, &counts), "circuit"));
    CHECK(is_refused_as_null(qrace_get_counts_of_shots(circuit, NULL, &counts), "measured"));
    CHECK(is_refused_as_null(qrace_get_counts_of_shots(circuit, measured, NULL), "counts"));
    qrace_measured_bits_free(measured);
    qrace_measured_bits_free(NULL);
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    a_program_is_not_converted_from_null_or_into_null();
    a_circuit_is_not_made_into_null();
    a_circuit_is_not_read_from_null_or_from_what_is_not_utf8();
    a_null_circuit_is_refused_by_every_function();
    what_is_added_to_a_circuit_is_not_null_or_what_is_not_utf8();
    what_is_read_of_a_circuit_is_not_written_to_null();
    parameters_are_not_read_into_null_or_named_by_null();
    a_drawing_is_not_made_of_null_or_into_null();
    an_svg_is_not_made_of_null_or_into_null();
    a_histogram_of_runs_is_not_made_of_null_or_into_null();
    latex_is_not_made_of_null_or_into_null();
    a_simulation_is_not_run_on_null_or_into_null();
    noise_is_not_set_on_null_or_to_null();
    a_result_is_not_read_from_null_or_into_null();
    counts_are_not_read_from_null_or_into_null();
    a_state_is_not_read_from_null_or_into_null();
    an_observable_is_not_made_of_null_or_read_into_null();
    what_a_state_does_is_not_with_null();
    an_expectation_value_is_not_of_null_or_written_to_null();
    a_gradient_is_not_of_null_or_read_into_null();
    circuits_are_not_combined_with_null_or_into_null();
    a_ready_made_circuit_is_not_made_of_null_or_into_null();
    a_target_is_not_made_of_null_or_read_into_null();
    a_circuit_is_not_fitted_to_null_or_into_null();
    shots_are_not_counted_from_null_or_into_null();
    return 0;
}
