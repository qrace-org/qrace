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

/* A circuit is simulated, and its counts and its state are read. */

#include <math.h>
#include <string.h>

#include "check.h"

/* A Bell pair, built gate by gate as a wrapper builds it. */
static QraceQuantumCircuit *new_bell_pair(void) {
    QraceQuantumCircuit *circuit = NULL;
    size_t first = 0;
    size_t both[] = {0, 1};
    CHECK(qrace_quantum_circuit_new(2, 2, &circuit) == QRACE_OK);
    CHECK(qrace_quantum_circuit_append(circuit, "h", NULL, 0, &first, 1) == QRACE_OK);
    CHECK(qrace_quantum_circuit_append(circuit, "cx", NULL, 0, both, 2) == QRACE_OK);
    CHECK(qrace_quantum_circuit_measure(circuit, 0, 0) == QRACE_OK);
    CHECK(qrace_quantum_circuit_measure(circuit, 1, 1) == QRACE_OK);
    return circuit;
}

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

static QraceSimulationOptions *new_options(uint64_t shots, uint64_t seed) {
    QraceSimulationOptions *options = NULL;
    CHECK(qrace_simulation_options_new(&options) == QRACE_OK);
    CHECK(options != NULL);
    CHECK(qrace_simulation_options_set_shots(options, shots) == QRACE_OK);
    CHECK(qrace_simulation_options_set_seed(options, seed) == QRACE_OK);
    return options;
}

static QraceCounts *simulate(const QraceQuantumCircuit *circuit, const QraceSimulationOptions *options) {
    QraceSimulationResult *result = NULL;
    QraceCounts *counts = NULL;
    CHECK(qrace_simulate(circuit, options, &result) == QRACE_OK);
    CHECK(qrace_simulation_result_get_counts(result, &counts) == QRACE_OK);
    qrace_simulation_result_free(result);
    return counts;
}

static QraceCount get_count(const QraceCounts *counts, size_t index) {
    QraceCount entry;
    CHECK(qrace_counts_get(counts, index, &entry) == QRACE_OK);
    return entry;
}

static bool is_near(double value, double expected) {
    return fabs(value - expected) < 1e-12;
}

static void a_bell_pair_with_a_seed_counts_only_00_and_11(void) {
    QraceQuantumCircuit *circuit = new_bell_pair();
    QraceSimulationOptions *options = new_options(1000, 1);
    size_t count = 0;

    QraceCounts *counts = simulate(circuit, options);

    CHECK(qrace_counts_get_count(counts, &count) == QRACE_OK);
    CHECK(count == 2);
    QraceCount zeros = get_count(counts, 0);
    QraceCount ones = get_count(counts, 1);
    CHECK(strcmp(zeros.key, "00") == 0);
    CHECK(strcmp(ones.key, "11") == 0);
    CHECK(zeros.count + ones.count == 1000);
    CHECK(zeros.count >= 420 && zeros.count <= 580);
    qrace_counts_free(counts);
    qrace_simulation_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_result_names_its_shots_and_its_seed(void) {
    QraceQuantumCircuit *circuit = new_bell_pair();
    QraceSimulationOptions *options = new_options(50, 12345678901234567890u);
    QraceSimulationResult *result = NULL;
    uint64_t shots = 0;
    uint64_t seed = 0;

    CHECK(qrace_simulate(circuit, options, &result) == QRACE_OK);

    CHECK(qrace_simulation_result_get_shots(result, &shots) == QRACE_OK);
    CHECK(qrace_simulation_result_get_seed(result, &seed) == QRACE_OK);
    CHECK(shots == 50);
    CHECK(seed == 12345678901234567890u);
    qrace_simulation_result_free(result);
    qrace_simulation_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_run_without_options_is_repeated_with_the_seed_it_names(void) {
    QraceQuantumCircuit *circuit = new_bell_pair();
    QraceSimulationResult *result = NULL;
    QraceCounts *counts = NULL;
    uint64_t shots = 0;
    uint64_t seed = 0;
    CHECK(qrace_simulate(circuit, NULL, &result) == QRACE_OK);
    CHECK(qrace_simulation_result_get_counts(result, &counts) == QRACE_OK);
    CHECK(qrace_simulation_result_get_shots(result, &shots) == QRACE_OK);
    CHECK(qrace_simulation_result_get_seed(result, &seed) == QRACE_OK);
    QraceSimulationOptions *options = new_options(shots, seed);

    QraceCounts *repeated = simulate(circuit, options);

    CHECK(shots == 1024);
    CHECK(get_count(repeated, 0).count == get_count(counts, 0).count);
    CHECK(get_count(repeated, 1).count == get_count(counts, 1).count);
    qrace_counts_free(repeated);
    qrace_counts_free(counts);
    qrace_simulation_options_free(options);
    qrace_simulation_result_free(result);
    qrace_quantum_circuit_free(circuit);
}

static void counts_outlive_the_result_they_are_of(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit[2] q; bit[2] c; x q[0]; c = measure q;");

    QraceCounts *counts = simulate(circuit, NULL);

    QraceCount only = get_count(counts, 0);
    CHECK(strcmp(only.key, "01") == 0);
    CHECK(only.count == 1024);
    qrace_counts_free(counts);
    qrace_quantum_circuit_free(circuit);
}

static void a_count_at_an_index_the_counts_lack_is_refused(void) {
    QraceQuantumCircuit *circuit = new_bell_pair();
    QraceCounts *counts = simulate(circuit, NULL);
    QraceCount entry;

    CHECK(qrace_counts_get(counts, 2, &entry) == QRACE_INVALID_INPUT);

    const char *expected = "invalid input: there is no key 2: the counts have 2";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    qrace_counts_free(counts);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_of_more_qubits_than_allowed_is_unsupported(void) {
    QraceQuantumCircuit *circuit = new_bell_pair();
    QraceSimulationOptions *options = new_options(10, 1);
    QraceSimulationResult *result = NULL;
    // Clifford gates alone would be simulated on any number of qubits.
    const size_t first = 0;
    CHECK(qrace_quantum_circuit_append(circuit, "t", NULL, 0, &first, 1) == QRACE_OK);
    CHECK(qrace_simulation_options_set_max_qubits(options, 1) == QRACE_OK);

    CHECK(qrace_simulate(circuit, options, &result) == QRACE_UNSUPPORTED);

    CHECK(result == NULL);
    qrace_simulation_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void a_run_of_no_shots_is_refused(void) {
    QraceQuantumCircuit *circuit = new_bell_pair();
    QraceSimulationOptions *options = new_options(0, 1);
    QraceSimulationResult *result = NULL;

    CHECK(qrace_simulate(circuit, options, &result) == QRACE_INVALID_INPUT);

    CHECK(result == NULL);
    qrace_simulation_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void the_state_of_a_bell_pair_is_half_00_and_half_11(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit[2] q; h q[0]; cx q[0], q[1];");
    QraceStatevector *statevector = NULL;
    const QraceComplex *amplitudes = NULL;
    size_t amplitude_count = 0;

    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    CHECK(qrace_statevector_get_amplitudes(statevector, &amplitudes, &amplitude_count) == QRACE_OK);

    CHECK(amplitude_count == 4);
    CHECK(is_near(amplitudes[0].re, sqrt(0.5)) && is_near(amplitudes[0].im, 0));
    CHECK(is_near(amplitudes[1].re, 0) && is_near(amplitudes[1].im, 0));
    CHECK(is_near(amplitudes[2].re, 0) && is_near(amplitudes[2].im, 0));
    CHECK(is_near(amplitudes[3].re, sqrt(0.5)) && is_near(amplitudes[3].im, 0));
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
}

static void an_amplitude_has_an_imaginary_part(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; x q; s q;");
    QraceStatevector *statevector = NULL;
    const QraceComplex *amplitudes = NULL;
    size_t amplitude_count = 0;

    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    CHECK(qrace_statevector_get_amplitudes(statevector, &amplitudes, &amplitude_count) == QRACE_OK);

    CHECK(amplitude_count == 2);
    CHECK(is_near(amplitudes[0].re, 0) && is_near(amplitudes[0].im, 0));
    CHECK(is_near(amplitudes[1].re, 0) && is_near(amplitudes[1].im, 1));
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
}

static void an_amplitude_is_read_by_itself(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit[2] q; x q[1]; ry(pi / 3) q[0]; s q[1];");
    QraceStatevector *statevector = NULL;
    QraceComplex amplitude = {0, 0};
    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);

    CHECK(qrace_statevector_get_amplitude(statevector, 3, &amplitude) == QRACE_OK);
    CHECK(is_near(amplitude.re, 0) && is_near(amplitude.im, 0.5));
    CHECK(qrace_statevector_get_amplitude(statevector, 4, &amplitude) == QRACE_INVALID_INPUT);
    const char *no_amplitude = "invalid input: there is no amplitude 4: the state has 4";
    CHECK(strcmp(qrace_last_error_message(), no_amplitude) == 0);
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
}

static void a_state_says_how_likely_each_value_is(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit[2] q; x q[1]; ry(pi / 3) q[0];");
    QraceStatevector *statevector = NULL;
    const double *probabilities = NULL;
    const double *same_probabilities = NULL;
    size_t probabilities_count = 0;
    size_t num_qubits = 0;

    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    CHECK(qrace_statevector_num_qubits(statevector, &num_qubits) == QRACE_OK);
    CHECK(qrace_statevector_get_probabilities(statevector, &probabilities, &probabilities_count) ==
          QRACE_OK);

    CHECK(num_qubits == 2);
    CHECK(qrace_statevector_get_memory_size(statevector) == 4 * sizeof(QraceComplex));
    CHECK(probabilities_count == 4);
    CHECK(is_near(probabilities[0], 0));
    CHECK(is_near(probabilities[1], 0));
    CHECK(is_near(probabilities[2], 0.75));
    CHECK(is_near(probabilities[3], 0.25));
    CHECK(qrace_statevector_get_probabilities(statevector, &same_probabilities,
                                            &probabilities_count) == QRACE_OK);
    CHECK(same_probabilities == probabilities);
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
}

static void a_state_goes_on_from_a_label_and_is_measured(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit[2] q; cx q[1], q[0];");
    QraceStatevector *label = NULL;
    QraceStatevector *bell = NULL;
    QraceStatevector *after = NULL;
    QraceMeasuredState *measured = NULL;
    QraceCounts *counts = NULL;
    QraceComplex amplitude = {0};
    char *value = NULL;
    const size_t qubit = 0;
    const uint64_t seed = 7;
    size_t count = 0;

    CHECK(qrace_statevector_from_label("+0", &label) == QRACE_OK);
    CHECK(qrace_statevector_evolve(label, circuit, &bell) == QRACE_OK);
    CHECK(qrace_statevector_sample_counts(bell, 1000, &seed, &counts) == QRACE_OK);
    CHECK(qrace_counts_get_count(counts, &count) == QRACE_OK);
    CHECK(count == 2);

    CHECK(qrace_statevector_measure(bell, &qubit, 1, NULL, &measured) == QRACE_OK);
    CHECK(qrace_measured_state_get_value(measured, &value) == QRACE_OK);
    CHECK(qrace_measured_state_get_statevector(measured, &after) == QRACE_OK);
    CHECK(strcmp(value, "0") == 0 || strcmp(value, "1") == 0);
    CHECK(qrace_statevector_get_amplitude(after, value[0] == '1' ? 3 : 0, &amplitude) == QRACE_OK);
    CHECK(is_near(amplitude.re, 1));

    qrace_free_string(value);
    qrace_measured_state_free(measured);
    qrace_counts_free(counts);
    qrace_statevector_free(after);
    qrace_statevector_free(bell);
    qrace_statevector_free(label);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_that_measures_leaves_no_one_state(void) {
    QraceQuantumCircuit *circuit = new_bell_pair();
    QraceStatevector *statevector = NULL;

    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_INVALID_INPUT);

    CHECK(statevector == NULL);
    qrace_quantum_circuit_free(circuit);
}

static void the_state_of_more_than_28_qubits_is_unsupported(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceStatevector *statevector = NULL;
    CHECK(qrace_quantum_circuit_new(29, 0, &circuit) == QRACE_OK);

    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_UNSUPPORTED);

    CHECK(statevector == NULL);
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    a_bell_pair_with_a_seed_counts_only_00_and_11();
    a_result_names_its_shots_and_its_seed();
    a_run_without_options_is_repeated_with_the_seed_it_names();
    counts_outlive_the_result_they_are_of();
    a_count_at_an_index_the_counts_lack_is_refused();
    a_circuit_of_more_qubits_than_allowed_is_unsupported();
    a_run_of_no_shots_is_refused();
    the_state_of_a_bell_pair_is_half_00_and_half_11();
    an_amplitude_has_an_imaginary_part();
    a_state_says_how_likely_each_value_is();
    an_amplitude_is_read_by_itself();
    a_state_goes_on_from_a_label_and_is_measured();
    a_circuit_that_measures_leaves_no_one_state();
    the_state_of_more_than_28_qubits_is_unsupported();
    return 0;
}
