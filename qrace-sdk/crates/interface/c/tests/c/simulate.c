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

/* A circuit is simulated, and its counts and its state are read. */

#include <math.h>
#include <string.h>

#include "check.h"

/* A Bell pair, built gate by gate as a wrapper builds it. */
static AlqQuantumCircuit *new_bell_pair(void) {
    AlqQuantumCircuit *circuit = NULL;
    size_t first = 0;
    size_t both[] = {0, 1};
    CHECK(alq_quantum_circuit_new(2, 2, &circuit) == ALQ_OK);
    CHECK(alq_quantum_circuit_append(circuit, "h", NULL, 0, &first, 1) == ALQ_OK);
    CHECK(alq_quantum_circuit_append(circuit, "cx", NULL, 0, both, 2) == ALQ_OK);
    CHECK(alq_quantum_circuit_measure(circuit, 0, 0) == ALQ_OK);
    CHECK(alq_quantum_circuit_measure(circuit, 1, 1) == ALQ_OK);
    return circuit;
}

static AlqQuantumCircuit *read_circuit(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    return circuit;
}

static AlqSimulationOptions *new_options(uint64_t shots, uint64_t seed) {
    AlqSimulationOptions *options = NULL;
    CHECK(alq_simulation_options_new(&options) == ALQ_OK);
    CHECK(options != NULL);
    CHECK(alq_simulation_options_set_shots(options, shots) == ALQ_OK);
    CHECK(alq_simulation_options_set_seed(options, seed) == ALQ_OK);
    return options;
}

static AlqCounts *simulate(const AlqQuantumCircuit *circuit, const AlqSimulationOptions *options) {
    AlqSimulationResult *result = NULL;
    AlqCounts *counts = NULL;
    CHECK(alq_simulate(circuit, options, &result) == ALQ_OK);
    CHECK(alq_simulation_result_get_counts(result, &counts) == ALQ_OK);
    alq_simulation_result_free(result);
    return counts;
}

static AlqCount get_count(const AlqCounts *counts, size_t index) {
    AlqCount entry;
    CHECK(alq_counts_get(counts, index, &entry) == ALQ_OK);
    return entry;
}

static bool is_near(double value, double expected) {
    return fabs(value - expected) < 1e-12;
}

static void a_bell_pair_with_a_seed_counts_only_00_and_11(void) {
    AlqQuantumCircuit *circuit = new_bell_pair();
    AlqSimulationOptions *options = new_options(1000, 1);
    size_t count = 0;

    AlqCounts *counts = simulate(circuit, options);

    CHECK(alq_counts_get_count(counts, &count) == ALQ_OK);
    CHECK(count == 2);
    AlqCount zeros = get_count(counts, 0);
    AlqCount ones = get_count(counts, 1);
    CHECK(strcmp(zeros.key, "00") == 0);
    CHECK(strcmp(ones.key, "11") == 0);
    CHECK(zeros.count + ones.count == 1000);
    CHECK(zeros.count >= 420 && zeros.count <= 580);
    alq_counts_free(counts);
    alq_simulation_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void a_result_names_its_shots_and_its_seed(void) {
    AlqQuantumCircuit *circuit = new_bell_pair();
    AlqSimulationOptions *options = new_options(50, 12345678901234567890u);
    AlqSimulationResult *result = NULL;
    uint64_t shots = 0;
    uint64_t seed = 0;

    CHECK(alq_simulate(circuit, options, &result) == ALQ_OK);

    CHECK(alq_simulation_result_get_shots(result, &shots) == ALQ_OK);
    CHECK(alq_simulation_result_get_seed(result, &seed) == ALQ_OK);
    CHECK(shots == 50);
    CHECK(seed == 12345678901234567890u);
    alq_simulation_result_free(result);
    alq_simulation_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void a_run_without_options_is_repeated_with_the_seed_it_names(void) {
    AlqQuantumCircuit *circuit = new_bell_pair();
    AlqSimulationResult *result = NULL;
    AlqCounts *counts = NULL;
    uint64_t shots = 0;
    uint64_t seed = 0;
    CHECK(alq_simulate(circuit, NULL, &result) == ALQ_OK);
    CHECK(alq_simulation_result_get_counts(result, &counts) == ALQ_OK);
    CHECK(alq_simulation_result_get_shots(result, &shots) == ALQ_OK);
    CHECK(alq_simulation_result_get_seed(result, &seed) == ALQ_OK);
    AlqSimulationOptions *options = new_options(shots, seed);

    AlqCounts *repeated = simulate(circuit, options);

    CHECK(shots == 1024);
    CHECK(get_count(repeated, 0).count == get_count(counts, 0).count);
    CHECK(get_count(repeated, 1).count == get_count(counts, 1).count);
    alq_counts_free(repeated);
    alq_counts_free(counts);
    alq_simulation_options_free(options);
    alq_simulation_result_free(result);
    alq_quantum_circuit_free(circuit);
}

static void counts_outlive_the_result_they_are_of(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit[2] q; bit[2] c; x q[0]; c = measure q;");

    AlqCounts *counts = simulate(circuit, NULL);

    AlqCount only = get_count(counts, 0);
    CHECK(strcmp(only.key, "01") == 0);
    CHECK(only.count == 1024);
    alq_counts_free(counts);
    alq_quantum_circuit_free(circuit);
}

static void a_count_at_an_index_the_counts_lack_is_refused(void) {
    AlqQuantumCircuit *circuit = new_bell_pair();
    AlqCounts *counts = simulate(circuit, NULL);
    AlqCount entry;

    CHECK(alq_counts_get(counts, 2, &entry) == ALQ_INVALID_INPUT);

    const char *expected = "invalid input: there is no key 2: the counts have 2";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    alq_counts_free(counts);
    alq_quantum_circuit_free(circuit);
}

static void a_circuit_of_more_qubits_than_allowed_is_unsupported(void) {
    AlqQuantumCircuit *circuit = new_bell_pair();
    AlqSimulationOptions *options = new_options(10, 1);
    AlqSimulationResult *result = NULL;
    // Clifford gates alone would be simulated on any number of qubits.
    const size_t first = 0;
    CHECK(alq_quantum_circuit_append(circuit, "t", NULL, 0, &first, 1) == ALQ_OK);
    CHECK(alq_simulation_options_set_max_qubits(options, 1) == ALQ_OK);

    CHECK(alq_simulate(circuit, options, &result) == ALQ_UNSUPPORTED);

    CHECK(result == NULL);
    alq_simulation_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void a_run_of_no_shots_is_refused(void) {
    AlqQuantumCircuit *circuit = new_bell_pair();
    AlqSimulationOptions *options = new_options(0, 1);
    AlqSimulationResult *result = NULL;

    CHECK(alq_simulate(circuit, options, &result) == ALQ_INVALID_INPUT);

    CHECK(result == NULL);
    alq_simulation_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void the_state_of_a_bell_pair_is_half_00_and_half_11(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit[2] q; h q[0]; cx q[0], q[1];");
    AlqStatevector *statevector = NULL;
    const AlqComplex *amplitudes = NULL;
    size_t amplitude_count = 0;

    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_OK);
    CHECK(alq_statevector_get_amplitudes(statevector, &amplitudes, &amplitude_count) == ALQ_OK);

    CHECK(amplitude_count == 4);
    CHECK(is_near(amplitudes[0].re, sqrt(0.5)) && is_near(amplitudes[0].im, 0));
    CHECK(is_near(amplitudes[1].re, 0) && is_near(amplitudes[1].im, 0));
    CHECK(is_near(amplitudes[2].re, 0) && is_near(amplitudes[2].im, 0));
    CHECK(is_near(amplitudes[3].re, sqrt(0.5)) && is_near(amplitudes[3].im, 0));
    alq_statevector_free(statevector);
    alq_quantum_circuit_free(circuit);
}

static void an_amplitude_has_an_imaginary_part(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit q; x q; s q;");
    AlqStatevector *statevector = NULL;
    const AlqComplex *amplitudes = NULL;
    size_t amplitude_count = 0;

    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_OK);
    CHECK(alq_statevector_get_amplitudes(statevector, &amplitudes, &amplitude_count) == ALQ_OK);

    CHECK(amplitude_count == 2);
    CHECK(is_near(amplitudes[0].re, 0) && is_near(amplitudes[0].im, 0));
    CHECK(is_near(amplitudes[1].re, 0) && is_near(amplitudes[1].im, 1));
    alq_statevector_free(statevector);
    alq_quantum_circuit_free(circuit);
}

static void an_amplitude_is_read_by_itself(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit[2] q; x q[1]; ry(pi / 3) q[0]; s q[1];");
    AlqStatevector *statevector = NULL;
    AlqComplex amplitude = {0, 0};
    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_OK);

    CHECK(alq_statevector_get_amplitude(statevector, 3, &amplitude) == ALQ_OK);
    CHECK(is_near(amplitude.re, 0) && is_near(amplitude.im, 0.5));
    CHECK(alq_statevector_get_amplitude(statevector, 4, &amplitude) == ALQ_INVALID_INPUT);
    const char *no_amplitude = "invalid input: there is no amplitude 4: the state has 4";
    CHECK(strcmp(alq_last_error_message(), no_amplitude) == 0);
    alq_statevector_free(statevector);
    alq_quantum_circuit_free(circuit);
}

static void a_state_says_how_likely_each_value_is(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit[2] q; x q[1]; ry(pi / 3) q[0];");
    AlqStatevector *statevector = NULL;
    const double *probabilities = NULL;
    const double *same_probabilities = NULL;
    size_t probabilities_count = 0;
    size_t num_qubits = 0;

    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_OK);
    CHECK(alq_statevector_num_qubits(statevector, &num_qubits) == ALQ_OK);
    CHECK(alq_statevector_get_probabilities(statevector, &probabilities, &probabilities_count) ==
          ALQ_OK);

    CHECK(num_qubits == 2);
    CHECK(alq_statevector_get_memory_size(statevector) == 4 * sizeof(AlqComplex));
    CHECK(probabilities_count == 4);
    CHECK(is_near(probabilities[0], 0));
    CHECK(is_near(probabilities[1], 0));
    CHECK(is_near(probabilities[2], 0.75));
    CHECK(is_near(probabilities[3], 0.25));
    CHECK(alq_statevector_get_probabilities(statevector, &same_probabilities,
                                            &probabilities_count) == ALQ_OK);
    CHECK(same_probabilities == probabilities);
    alq_statevector_free(statevector);
    alq_quantum_circuit_free(circuit);
}

static void a_state_goes_on_from_a_label_and_is_measured(void) {
    AlqQuantumCircuit *circuit = read_circuit("qubit[2] q; cx q[1], q[0];");
    AlqStatevector *label = NULL;
    AlqStatevector *bell = NULL;
    AlqStatevector *after = NULL;
    AlqMeasuredState *measured = NULL;
    AlqCounts *counts = NULL;
    AlqComplex amplitude = {0};
    char *value = NULL;
    const size_t qubit = 0;
    const uint64_t seed = 7;
    size_t count = 0;

    CHECK(alq_statevector_from_label("+0", &label) == ALQ_OK);
    CHECK(alq_statevector_evolve(label, circuit, &bell) == ALQ_OK);
    CHECK(alq_statevector_sample_counts(bell, 1000, &seed, &counts) == ALQ_OK);
    CHECK(alq_counts_get_count(counts, &count) == ALQ_OK);
    CHECK(count == 2);

    CHECK(alq_statevector_measure(bell, &qubit, 1, NULL, &measured) == ALQ_OK);
    CHECK(alq_measured_state_get_value(measured, &value) == ALQ_OK);
    CHECK(alq_measured_state_get_statevector(measured, &after) == ALQ_OK);
    CHECK(strcmp(value, "0") == 0 || strcmp(value, "1") == 0);
    CHECK(alq_statevector_get_amplitude(after, value[0] == '1' ? 3 : 0, &amplitude) == ALQ_OK);
    CHECK(is_near(amplitude.re, 1));

    alq_free_string(value);
    alq_measured_state_free(measured);
    alq_counts_free(counts);
    alq_statevector_free(after);
    alq_statevector_free(bell);
    alq_statevector_free(label);
    alq_quantum_circuit_free(circuit);
}

static void a_circuit_that_measures_leaves_no_one_state(void) {
    AlqQuantumCircuit *circuit = new_bell_pair();
    AlqStatevector *statevector = NULL;

    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_INVALID_INPUT);

    CHECK(statevector == NULL);
    alq_quantum_circuit_free(circuit);
}

static void the_state_of_more_than_28_qubits_is_unsupported(void) {
    AlqQuantumCircuit *circuit = NULL;
    AlqStatevector *statevector = NULL;
    CHECK(alq_quantum_circuit_new(29, 0, &circuit) == ALQ_OK);

    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_UNSUPPORTED);

    CHECK(statevector == NULL);
    alq_quantum_circuit_free(circuit);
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
