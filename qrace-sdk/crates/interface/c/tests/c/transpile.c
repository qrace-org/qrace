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

/* A circuit is fitted to a device, and what the device measured is counted. */

#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "check.h"

static const char *DEVICE =
    "{\"elements\": {"
    "\"q0\": {\"element_type\": \"BasicTransmonElement\", \"clock_freqs\": {\"f01\": 5e9},"
    " \"rxy\": {\"amp180\": 0.1, \"beta\": 0.0, \"duration\": 2e-8}},"
    "\"q2\": {\"element_type\": \"BasicTransmonElement\", \"clock_freqs\": {\"f01\": 5e9},"
    " \"rxy\": {\"amp180\": 0.1, \"beta\": 0.0, \"duration\": 2e-8}}},"
    "\"edges\": {\"q0_q2\": {\"edge_type\": \"CompositeSquareEdge\","
    " \"parent_element_name\": \"q0\", \"child_element_name\": \"q2\","
    " \"cz\": {\"square_amp\": 0.1, \"square_duration\": 4e-8}}}}";

/* Three qubits in a row. */
static AlqTarget *new_row(void) {
    AlqTarget *target = NULL;
    AlqCoupling couplings[] = {{0, 1}, {1, 2}};
    const char *gates[] = {"rx", "rz", "cz"};
    CHECK(alq_target_new(3, couplings, 2, gates, 3, &target) == ALQ_OK);
    return target;
}

static AlqQuantumCircuit *read_circuit(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    return circuit;
}

static bool contains(const AlqFittedCircuit *fitted, const char *statement) {
    AlqQuantumCircuit *circuit = NULL;
    char *qasm = NULL;
    CHECK(alq_fitted_circuit_get_circuit(fitted, &circuit) == ALQ_OK);
    CHECK(alq_quantum_circuit_to_qasm(circuit, &qasm) == ALQ_OK);
    bool does_contain = strstr(qasm, statement) != NULL;
    alq_free_string(qasm);
    alq_quantum_circuit_free(circuit);
    return does_contain;
}

static void a_circuit_is_fitted_to_a_device(void) {
    AlqTarget *target = new_row();
    AlqQuantumCircuit *circuit = read_circuit("qubit[2] q; bit c; cx q[0], q[1]; c = measure q[1];");
    AlqFittedCircuit *fitted = NULL;
    const size_t *layout = NULL;
    size_t qubit_count = 0;

    CHECK(alq_transpile(circuit, target, NULL, &fitted) == ALQ_OK);

    CHECK(contains(fitted, "cz $"));
    CHECK(contains(fitted, "reset $"));
    CHECK(alq_fitted_circuit_get_initial_layout(fitted, &layout, &qubit_count) == ALQ_OK);
    CHECK(qubit_count == 2);
    alq_fitted_circuit_free(fitted);
    alq_quantum_circuit_free(circuit);
    alq_target_free(target);
}

static void the_options_say_how(void) {
    AlqTarget *target = new_row();
    AlqQuantumCircuit *circuit = read_circuit("qubit[2] q; cx q[0], q[1];");
    AlqTranspileOptions *options = NULL;
    AlqFittedCircuit *fitted = NULL;
    size_t start[] = {0, 2};
    const size_t *layout = NULL;
    size_t qubit_count = 0;

    CHECK(alq_transpile_options_new(&options) == ALQ_OK);
    CHECK(alq_transpile_options_set_optimization_level(options, 0) == ALQ_OK);
    CHECK(alq_transpile_options_set_initial_layout(options, start, 2) == ALQ_OK);
    CHECK(alq_transpile_options_set_should_reset_qubits(options, false) == ALQ_OK);
    CHECK(alq_transpile(circuit, target, options, &fitted) == ALQ_OK);

    CHECK(!contains(fitted, "reset"));
    CHECK(alq_fitted_circuit_get_initial_layout(fitted, &layout, &qubit_count) == ALQ_OK);
    CHECK(qubit_count == 2 && layout[0] == 0 && layout[1] == 2);
    CHECK(alq_fitted_circuit_get_final_layout(fitted, &layout, &qubit_count) == ALQ_OK);
    CHECK(qubit_count == 2 && (layout[0] == 1 || layout[1] == 1));
    alq_fitted_circuit_free(fitted);

    CHECK(alq_transpile_options_set_optimization_level(options, 4) == ALQ_OK);
    CHECK(alq_transpile(circuit, target, options, &fitted) == ALQ_INVALID_INPUT);
    CHECK(fitted == NULL);
    alq_transpile_options_free(options);
    alq_quantum_circuit_free(circuit);
    alq_target_free(target);
}

static void a_copy_of_a_target_outlives_it(void) {
    AlqTarget *target = new_row();
    AlqTarget *copy = NULL;
    size_t count = 0;

    CHECK(alq_target_copy(target, &copy) == ALQ_OK);
    alq_target_free(target);

    CHECK(alq_target_get_coupling_count(copy, &count) == ALQ_OK);
    CHECK(count == 2);
    alq_target_free(copy);
}

static void a_device_configuration_is_a_target(void) {
    AlqTarget *target = NULL;
    AlqCoupling coupling;
    const size_t *qubits = NULL;
    size_t count = 0;

    CHECK(alq_target_from_device_config(DEVICE, &target) == ALQ_OK);

    CHECK(alq_target_get_qubits(target, &qubits, &count) == ALQ_OK);
    CHECK(count == 2 && qubits[0] == 0 && qubits[1] == 2);
    CHECK(alq_target_get_coupling_count(target, &count) == ALQ_OK);
    CHECK(count == 1);
    CHECK(alq_target_get_coupling(target, 0, &coupling) == ALQ_OK);
    CHECK(coupling.qubit1 == 0 && coupling.qubit2 == 2);
    CHECK(alq_target_get_coupling(target, 1, &coupling) == ALQ_INVALID_INPUT);
    alq_target_free(target);
    CHECK(alq_target_from_device_config("{", &target) != ALQ_OK);
    CHECK(target == NULL);
}

static void a_target_of_too_many_qubits_is_refused(void) {
    AlqTarget *target = NULL;
    CHECK(alq_target_new(2048, NULL, 0, NULL, 0, &target) == ALQ_OK);
    alq_target_free(target);
    CHECK(alq_target_new(SIZE_MAX, NULL, 0, NULL, 0, &target) == ALQ_UNSUPPORTED);
    CHECK(target == NULL);
}

static void what_a_device_measured_is_counted(void) {
    AlqQuantumCircuit *circuit = read_circuit("bit[2] c; c[0] = measure $0; c[1] = measure $1;");
    AlqMeasuredBits *measured = NULL;
    AlqCounts *counts = NULL;
    AlqCount entry;
    double first[] = {1, 1, 0};
    double second[] = {0, 0, 1};

    CHECK(alq_measured_bits_new(&measured) == ALQ_OK);
    CHECK(alq_measured_bits_set(measured, "c[0]", first, 3) == ALQ_OK);
    CHECK(alq_get_counts_of_shots(circuit, measured, &counts) == ALQ_INVALID_INPUT);
    CHECK(alq_measured_bits_set(measured, "c[1]", second, 3) == ALQ_OK);
    CHECK(alq_get_counts_of_shots(circuit, measured, &counts) == ALQ_OK);

    CHECK(alq_counts_get(counts, 0, &entry) == ALQ_OK);
    CHECK(strcmp(entry.key, "01") == 0 && entry.count == 2);
    CHECK(alq_counts_get(counts, 1, &entry) == ALQ_OK);
    CHECK(strcmp(entry.key, "10") == 0 && entry.count == 1);
    alq_counts_free(counts);
    alq_measured_bits_free(measured);
    alq_quantum_circuit_free(circuit);
}

int main(void) {
    a_circuit_is_fitted_to_a_device();
    the_options_say_how();
    a_copy_of_a_target_outlives_it();
    a_device_configuration_is_a_target();
    a_target_of_too_many_qubits_is_refused();
    what_a_device_measured_is_counted();
    return EXIT_SUCCESS;
}
