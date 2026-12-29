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

/* A circuit is simulated with noise. A chance of 1 makes an error certain, so that what is
 * counted does not depend on the seed. */

#include <string.h>

#include "check.h"

typedef QraceStatus (*SetChance)(QraceNoiseModel *noise, double chance);

static QraceNoiseModel *new_noise(void) {
    QraceNoiseModel *noise = NULL;
    CHECK(qrace_noise_model_new(&noise) == QRACE_OK);
    CHECK(noise != NULL);
    return noise;
}

/* Runs a program 100 times with noise, giving the status of the simulation. */
static QraceStatus simulate(const char *qasm, const QraceNoiseModel *noise,
                          QraceSimulationResult **result) {
    QraceQuantumCircuit *circuit = NULL;
    QraceSimulationOptions *options = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    CHECK(qrace_simulation_options_new(&options) == QRACE_OK);
    CHECK(qrace_simulation_options_set_shots(options, 100) == QRACE_OK);
    CHECK(qrace_simulation_options_set_seed(options, 7) == QRACE_OK);
    CHECK(qrace_simulation_options_set_noise(options, noise) == QRACE_OK);

    QraceStatus status = qrace_simulate(circuit, options, result);

    qrace_simulation_options_free(options);
    qrace_quantum_circuit_free(circuit);
    return status;
}

/* How many of 100 shots of a program with noise measure a key. */
static uint64_t count_key(const char *qasm, const QraceNoiseModel *noise, const char *key) {
    QraceSimulationResult *result = NULL;
    QraceCounts *counts = NULL;
    size_t key_count = 0;
    uint64_t count = 0;
    CHECK(simulate(qasm, noise, &result) == QRACE_OK);
    CHECK(qrace_simulation_result_get_counts(result, &counts) == QRACE_OK);
    CHECK(qrace_counts_get_count(counts, &key_count) == QRACE_OK);
    for (size_t index = 0; index < key_count; index++) {
        QraceCount entry;
        CHECK(qrace_counts_get(counts, index, &entry) == QRACE_OK);
        if (strcmp(entry.key, key) == 0) {
            count = entry.count;
        }
    }
    qrace_counts_free(counts);
    qrace_simulation_result_free(result);
    return count;
}

/* How many of 100 shots of a program measure a key when one error has a chance of 1. */
static uint64_t count_key_with(SetChance set_chance, const char *qasm, const char *key) {
    QraceNoiseModel *noise = new_noise();
    CHECK(set_chance(noise, 1.0) == QRACE_OK);
    uint64_t count = count_key(qasm, noise, key);
    qrace_noise_model_free(noise);
    return count;
}

static void a_new_noise_model_has_no_noise(void) {
    QraceNoiseModel *noise = new_noise();

    CHECK(count_key("qubit q; bit c; x q; c = measure q;", noise, "1") == 100);
    qrace_noise_model_free(noise);
}

static void each_chance_is_that_of_its_own_error(void) {
    const char *read_0 = "qubit q; bit c; c = measure q;";
    const char *read_1 = "qubit q; bit c; x q; c = measure q;";
    /* Two h undo each other, unless the phase is flipped between them. */
    const char *two_h = "qubit q; bit c; h q; h q; c = measure q;";
    const char *one_gate = "qubit q; bit c; id q; c = measure q;";
    const char *two_qubit_gate = "qubit[2] q; bit[2] c; cx q[0], q[1]; c = measure q;";

    CHECK(count_key_with(qrace_noise_model_set_bit_flip, read_1, "0") == 100);
    CHECK(count_key_with(qrace_noise_model_set_phase_flip, read_1, "1") == 100);
    CHECK(count_key_with(qrace_noise_model_set_phase_flip, two_h, "1") == 100);
    CHECK(count_key_with(qrace_noise_model_set_readout_0_as_1, read_0, "1") == 100);
    CHECK(count_key_with(qrace_noise_model_set_readout_0_as_1, read_1, "1") == 100);
    CHECK(count_key_with(qrace_noise_model_set_readout_1_as_0, read_1, "0") == 100);
    CHECK(count_key_with(qrace_noise_model_set_readout_1_as_0, read_0, "0") == 100);
    CHECK(count_key_with(qrace_noise_model_set_depolarizing, one_gate, "0") < 100);
    CHECK(count_key_with(qrace_noise_model_set_depolarizing, two_qubit_gate, "00") == 100);
    CHECK(count_key_with(qrace_noise_model_set_depolarizing_two_qubit, two_qubit_gate, "00") < 100);
    CHECK(count_key_with(qrace_noise_model_set_depolarizing_two_qubit, one_gate, "0") == 100);
    CHECK(count_key_with(qrace_noise_model_set_depolarizing_pair, two_qubit_gate, "00") < 100);
    CHECK(count_key_with(qrace_noise_model_set_depolarizing_pair, one_gate, "0") == 100);
}

static void some_gates_and_qubits_have_noise_of_their_own(void) {
    const char *both_flipped = "qubit[2] q; bit[2] c; x q; c = measure q;";
    const size_t second[] = {1};
    QraceNoiseModel *noise = new_noise();
    QraceNoiseModel *flip = new_noise();
    QraceNoiseModel *quiet = new_noise();
    CHECK(qrace_noise_model_set_bit_flip(flip, 1.0) == QRACE_OK);

    CHECK(qrace_noise_model_add_local(noise, "x", second, 1, flip) == QRACE_OK);
    CHECK(count_key(both_flipped, noise, "01") == 100);

    CHECK(qrace_noise_model_add_local(noise, NULL, NULL, 0, quiet) == QRACE_OK);
    CHECK(count_key(both_flipped, noise, "11") == 100);
    qrace_noise_model_free(noise);
    qrace_noise_model_free(flip);
    qrace_noise_model_free(quiet);
}

static void a_qubit_that_waits_relaxes(void) {
    const char *waits = "qubit q; bit c; x q; delay[1s] q; c = measure q;";
    const char *does_not_wait = "qubit q; bit c; x q; c = measure q;";
    QraceNoiseModel *noise = new_noise();
    CHECK(qrace_noise_model_set_relaxation(noise, 0.001, 0.002, 0.0) == QRACE_OK);

    CHECK(count_key(waits, noise, "0") == 100);
    CHECK(count_key(does_not_wait, noise, "1") == 100);

    CHECK(qrace_noise_model_set_relaxation(noise, 0.001, 0.002, 1.0) == QRACE_OK);
    CHECK(count_key(does_not_wait, noise, "0") == 100);
    qrace_noise_model_free(noise);
}

static void options_keep_the_noise_they_were_given(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceSimulationOptions *options = NULL;
    QraceSimulationResult *result = NULL;
    QraceCounts *counts = NULL;
    QraceCount entry;
    QraceNoiseModel *noise = new_noise();
    CHECK(qrace_quantum_circuit_from_qasm("qubit q; bit c; c = measure q;", &circuit) == QRACE_OK);
    CHECK(qrace_simulation_options_new(&options) == QRACE_OK);
    CHECK(qrace_noise_model_set_readout_0_as_1(noise, 1.0) == QRACE_OK);
    CHECK(qrace_simulation_options_set_noise(options, noise) == QRACE_OK);

    CHECK(qrace_noise_model_set_readout_0_as_1(noise, 0.0) == QRACE_OK);
    qrace_noise_model_free(noise);

    CHECK(qrace_simulate(circuit, options, &result) == QRACE_OK);
    CHECK(qrace_simulation_result_get_counts(result, &counts) == QRACE_OK);
    CHECK(qrace_counts_get(counts, 0, &entry) == QRACE_OK);
    CHECK(strcmp(entry.key, "1") == 0);
    CHECK(entry.count == 1024);
    qrace_counts_free(counts);
    qrace_simulation_result_free(result);
    qrace_simulation_options_free(options);
    qrace_quantum_circuit_free(circuit);
}

static void noise_that_cannot_be_is_refused_by_the_simulation(void) {
    const char *qasm = "qubit q; bit c; c = measure q;";
    QraceSimulationResult *result = NULL;
    QraceNoiseModel *noise = new_noise();

    CHECK(qrace_noise_model_set_bit_flip(noise, 1.5) == QRACE_OK);
    CHECK(simulate(qasm, noise, &result) == QRACE_INVALID_INPUT);
    const char *expected =
        "invalid input: the chance of a bit flip is from 0 to 1, and not 1.5";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    CHECK(result == NULL);

    CHECK(qrace_noise_model_set_bit_flip(noise, 0.0) == QRACE_OK);
    CHECK(qrace_noise_model_set_relaxation(noise, 1.0, 3.0, 0.0) == QRACE_OK);
    CHECK(simulate(qasm, noise, &result) == QRACE_INVALID_INPUT);
    CHECK(strstr(qrace_last_error_message(), "T2 is at most twice T1") != NULL);
    qrace_noise_model_free(noise);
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
