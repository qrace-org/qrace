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

/* A circuit is simulated with noise. A chance of 1 makes an error certain, so that what is
 * counted does not depend on the seed. */

#include <string.h>

#include "check.h"

typedef AlqStatus (*SetChance)(AlqNoiseModel *noise, double chance);

static AlqNoiseModel *new_noise(void) {
    AlqNoiseModel *noise = NULL;
    CHECK(alq_noise_model_new(&noise) == ALQ_OK);
    CHECK(noise != NULL);
    return noise;
}

/* Runs a program 100 times with noise, giving the status of the simulation. */
static AlqStatus simulate(const char *qasm, const AlqNoiseModel *noise,
                          AlqSimulationResult **result) {
    AlqQuantumCircuit *circuit = NULL;
    AlqSimulationOptions *options = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    CHECK(alq_simulation_options_new(&options) == ALQ_OK);
    CHECK(alq_simulation_options_set_shots(options, 100) == ALQ_OK);
    CHECK(alq_simulation_options_set_seed(options, 7) == ALQ_OK);
    CHECK(alq_simulation_options_set_noise(options, noise) == ALQ_OK);

    AlqStatus status = alq_simulate(circuit, options, result);

    alq_simulation_options_free(options);
    alq_quantum_circuit_free(circuit);
    return status;
}

/* How many of 100 shots of a program with noise measure a key. */
static uint64_t count_key(const char *qasm, const AlqNoiseModel *noise, const char *key) {
    AlqSimulationResult *result = NULL;
    AlqCounts *counts = NULL;
    size_t key_count = 0;
    uint64_t count = 0;
    CHECK(simulate(qasm, noise, &result) == ALQ_OK);
    CHECK(alq_simulation_result_get_counts(result, &counts) == ALQ_OK);
    CHECK(alq_counts_get_count(counts, &key_count) == ALQ_OK);
    for (size_t index = 0; index < key_count; index++) {
        AlqCount entry;
        CHECK(alq_counts_get(counts, index, &entry) == ALQ_OK);
        if (strcmp(entry.key, key) == 0) {
            count = entry.count;
        }
    }
    alq_counts_free(counts);
    alq_simulation_result_free(result);
    return count;
}

/* How many of 100 shots of a program measure a key when one error has a chance of 1. */
static uint64_t count_key_with(SetChance set_chance, const char *qasm, const char *key) {
    AlqNoiseModel *noise = new_noise();
    CHECK(set_chance(noise, 1.0) == ALQ_OK);
    uint64_t count = count_key(qasm, noise, key);
    alq_noise_model_free(noise);
    return count;
}

static void a_new_noise_model_has_no_noise(void) {
    AlqNoiseModel *noise = new_noise();

    CHECK(count_key("qubit q; bit c; x q; c = measure q;", noise, "1") == 100);
    alq_noise_model_free(noise);
}

static void each_chance_is_that_of_its_own_error(void) {
    const char *read_0 = "qubit q; bit c; c = measure q;";
    const char *read_1 = "qubit q; bit c; x q; c = measure q;";
    /* Two h undo each other, unless the phase is flipped between them. */
    const char *two_h = "qubit q; bit c; h q; h q; c = measure q;";
    const char *one_gate = "qubit q; bit c; id q; c = measure q;";
    const char *two_qubit_gate = "qubit[2] q; bit[2] c; cx q[0], q[1]; c = measure q;";

    CHECK(count_key_with(alq_noise_model_set_bit_flip, read_1, "0") == 100);
    CHECK(count_key_with(alq_noise_model_set_phase_flip, read_1, "1") == 100);
    CHECK(count_key_with(alq_noise_model_set_phase_flip, two_h, "1") == 100);
    CHECK(count_key_with(alq_noise_model_set_readout_0_as_1, read_0, "1") == 100);
    CHECK(count_key_with(alq_noise_model_set_readout_0_as_1, read_1, "1") == 100);
    CHECK(count_key_with(alq_noise_model_set_readout_1_as_0, read_1, "0") == 100);
    CHECK(count_key_with(alq_noise_model_set_readout_1_as_0, read_0, "0") == 100);
    CHECK(count_key_with(alq_noise_model_set_depolarizing, one_gate, "0") < 100);
    CHECK(count_key_with(alq_noise_model_set_depolarizing, two_qubit_gate, "00") == 100);
    CHECK(count_key_with(alq_noise_model_set_depolarizing_two_qubit, two_qubit_gate, "00") < 100);
    CHECK(count_key_with(alq_noise_model_set_depolarizing_two_qubit, one_gate, "0") == 100);
    CHECK(count_key_with(alq_noise_model_set_depolarizing_pair, two_qubit_gate, "00") < 100);
    CHECK(count_key_with(alq_noise_model_set_depolarizing_pair, one_gate, "0") == 100);
}

static void some_gates_and_qubits_have_noise_of_their_own(void) {
    const char *both_flipped = "qubit[2] q; bit[2] c; x q; c = measure q;";
    const size_t second[] = {1};
    AlqNoiseModel *noise = new_noise();
    AlqNoiseModel *flip = new_noise();
    AlqNoiseModel *quiet = new_noise();
    CHECK(alq_noise_model_set_bit_flip(flip, 1.0) == ALQ_OK);

    CHECK(alq_noise_model_add_local(noise, "x", second, 1, flip) == ALQ_OK);
    CHECK(count_key(both_flipped, noise, "01") == 100);

    CHECK(alq_noise_model_add_local(noise, NULL, NULL, 0, quiet) == ALQ_OK);
    CHECK(count_key(both_flipped, noise, "11") == 100);
    alq_noise_model_free(noise);
    alq_noise_model_free(flip);
    alq_noise_model_free(quiet);
}

static void a_qubit_that_waits_relaxes(void) {
    const char *waits = "qubit q; bit c; x q; delay[1s] q; c = measure q;";
    const char *does_not_wait = "qubit q; bit c; x q; c = measure q;";
    AlqNoiseModel *noise = new_noise();
    CHECK(alq_noise_model_set_relaxation(noise, 0.001, 0.002, 0.0) == ALQ_OK);

    CHECK(count_key(waits, noise, "0") == 100);
    CHECK(count_key(does_not_wait, noise, "1") == 100);

    CHECK(alq_noise_model_set_relaxation(noise, 0.001, 0.002, 1.0) == ALQ_OK);
    CHECK(count_key(does_not_wait, noise, "0") == 100);
    alq_noise_model_free(noise);
}

static void options_keep_the_noise_they_were_given(void) {
    AlqQuantumCircuit *circuit = NULL;
    AlqSimulationOptions *options = NULL;
    AlqSimulationResult *result = NULL;
    AlqCounts *counts = NULL;
    AlqCount entry;
    AlqNoiseModel *noise = new_noise();
    CHECK(alq_quantum_circuit_from_qasm("qubit q; bit c; c = measure q;", &circuit) == ALQ_OK);
    CHECK(alq_simulation_options_new(&options) == ALQ_OK);
    CHECK(alq_noise_model_set_readout_0_as_1(noise, 1.0) == ALQ_OK);
    CHECK(alq_simulation_options_set_noise(options, noise) == ALQ_OK);

    CHECK(alq_noise_model_set_readout_0_as_1(noise, 0.0) == ALQ_OK);
    alq_noise_model_free(noise);

    CHECK(alq_simulate(circuit, options, &result) == ALQ_OK);
    CHECK(alq_simulation_result_get_counts(result, &counts) == ALQ_OK);
    CHECK(alq_counts_get(counts, 0, &entry) == ALQ_OK);
    CHECK(strcmp(entry.key, "1") == 0);
    CHECK(entry.count == 1024);
    alq_counts_free(counts);
    alq_simulation_result_free(result);
    alq_simulation_options_free(options);
    alq_quantum_circuit_free(circuit);
}

static void noise_that_cannot_be_is_refused_by_the_simulation(void) {
    const char *qasm = "qubit q; bit c; c = measure q;";
    AlqSimulationResult *result = NULL;
    AlqNoiseModel *noise = new_noise();

    CHECK(alq_noise_model_set_bit_flip(noise, 1.5) == ALQ_OK);
    CHECK(simulate(qasm, noise, &result) == ALQ_INVALID_INPUT);
    const char *expected =
        "invalid input: the chance of a bit flip is from 0 to 1, and not 1.5";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    CHECK(result == NULL);

    CHECK(alq_noise_model_set_bit_flip(noise, 0.0) == ALQ_OK);
    CHECK(alq_noise_model_set_relaxation(noise, 1.0, 3.0, 0.0) == ALQ_OK);
    CHECK(simulate(qasm, noise, &result) == ALQ_INVALID_INPUT);
    CHECK(strstr(alq_last_error_message(), "T2 is at most twice T1") != NULL);
    alq_noise_model_free(noise);
}

int main(void) {
    a_new_noise_model_has_no_noise();
    each_chance_is_that_of_its_own_error();
    some_gates_and_qubits_have_noise_of_their_own();
    a_qubit_that_waits_relaxes();
    options_keep_the_noise_they_were_given();
    noise_that_cannot_be_is_refused_by_the_simulation();
    return 0;
}
