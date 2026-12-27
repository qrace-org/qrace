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

/* An observable is made, read, and asked of a state and of counts. */

#include <math.h>
#include <string.h>

#include "check.h"

static const char *BELL = "qubit[2] q; h q[0]; cx q[0], q[1];";

static bool is_near(double value, double expected) {
    return fabs(value - expected) < 1e-12;
}

/* An observable of one Pauli string, times 1. */
static AlqSparsePauliOp *new_observable(const char *label) {
    AlqSparsePauliOp *observable = NULL;
    double coefficient = 1.0;
    CHECK(alq_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &observable) == ALQ_OK);
    CHECK(observable != NULL);
    return observable;
}

static AlqStatevector *get_state(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    AlqStatevector *statevector = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_OK);
    alq_quantum_circuit_free(circuit);
    return statevector;
}

static AlqCounts *count_shots(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    AlqSimulationResult *result = NULL;
    AlqCounts *counts = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    CHECK(alq_simulate(circuit, NULL, &result) == ALQ_OK);
    CHECK(alq_simulation_result_get_counts(result, &counts) == ALQ_OK);
    alq_simulation_result_free(result);
    alq_quantum_circuit_free(circuit);
    return counts;
}

static void an_observable_gives_back_its_terms(void) {
    AlqSparsePauliOp *observable = NULL;
    const char *labels[] = {"ZZ", "XI"};
    double coefficients[] = {1.0, 0.5};
    AlqPauliTerm term;
    size_t count = 0;
    size_t num_qubits = 0;

    CHECK(alq_sparse_pauli_op_from_list(labels, 2, coefficients, 2, &observable) == ALQ_OK);

    CHECK(alq_sparse_pauli_op_num_qubits(observable, &num_qubits) == ALQ_OK);
    CHECK(num_qubits == 2);
    CHECK(alq_sparse_pauli_op_get_term_count(observable, &count) == ALQ_OK);
    CHECK(count == 2);
    CHECK(alq_sparse_pauli_op_get_term(observable, 0, &term) == ALQ_OK);
    CHECK(strcmp(term.label, "ZZ") == 0 && term.coefficient == 1.0);
    CHECK(alq_sparse_pauli_op_get_term(observable, 1, &term) == ALQ_OK);
    CHECK(strcmp(term.label, "XI") == 0 && term.coefficient == 0.5);
    CHECK(alq_sparse_pauli_op_get_term(observable, 2, &term) == ALQ_INVALID_INPUT);
    const char *expected = "invalid input: there is no term 2: the observable has 2";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    alq_sparse_pauli_op_free(observable);
}

static void what_is_no_observable_is_refused(void) {
    AlqSparsePauliOp *observable = NULL;
    const char *of_two_lengths[] = {"ZZ", "X"};
    const char *no_pauli[] = {"ZA"};
    double coefficients[] = {1.0, 0.5};

    CHECK(alq_sparse_pauli_op_from_list(NULL, 0, NULL, 0, &observable) == ALQ_INVALID_INPUT);
    CHECK(alq_sparse_pauli_op_from_list(of_two_lengths, 2, coefficients, 2, &observable) ==
          ALQ_INVALID_INPUT);
    CHECK(alq_sparse_pauli_op_from_list(no_pauli, 1, coefficients, 1, &observable) ==
          ALQ_INVALID_INPUT);
    CHECK(alq_sparse_pauli_op_from_list(no_pauli, 1, coefficients, 2, &observable) ==
          ALQ_INVALID_INPUT);
    const char *expected =
        "invalid input: 'labels' and 'coefficients' go together, and have 1 and 2 values";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    CHECK(observable == NULL);
}

static void the_qubits_of_a_bell_pair_agree_in_z_and_in_x(void) {
    AlqStatevector *statevector = get_state(BELL);
    AlqSparsePauliOp *observable = NULL;
    const char *labels[] = {"ZZ", "XX", "IZ"};
    double coefficients[] = {1.0, 0.5, 4.0};
    double value = 0;
    CHECK(alq_sparse_pauli_op_from_list(labels, 3, coefficients, 3, &observable) == ALQ_OK);

    CHECK(alq_statevector_expectation_value(statevector, observable, &value) == ALQ_OK);

    CHECK(is_near(value, 1.5));
    alq_sparse_pauli_op_free(observable);
    alq_statevector_free(statevector);
}

static void the_last_letter_is_qubit_0(void) {
    const char *qasm = "qubit[2] q; bit[2] c; x q[0]; c = measure q;";
    AlqStatevector *statevector = get_state("qubit[2] q; x q[0];");
    AlqCounts *counts = count_shots(qasm);
    AlqSparsePauliOp *on_qubit_0 = new_observable("IZ");
    AlqSparsePauliOp *on_qubit_1 = new_observable("ZI");
    double value = 0;

    CHECK(alq_statevector_expectation_value(statevector, on_qubit_0, &value) == ALQ_OK);
    CHECK(is_near(value, -1));
    CHECK(alq_statevector_expectation_value(statevector, on_qubit_1, &value) == ALQ_OK);
    CHECK(is_near(value, 1));
    CHECK(alq_get_expectation_value_of_counts(counts, on_qubit_0, &value) == ALQ_OK);
    CHECK(is_near(value, -1));
    CHECK(alq_get_expectation_value_of_counts(counts, on_qubit_1, &value) == ALQ_OK);
    CHECK(is_near(value, 1));
    alq_sparse_pauli_op_free(on_qubit_1);
    alq_sparse_pauli_op_free(on_qubit_0);
    alq_counts_free(counts);
    alq_statevector_free(statevector);
}

static void a_circuit_has_an_expectation_value_without_a_state(void) {
    /* A state of 500 qubits fits in no memory: only the gates being Clifford gates allows it. */
    enum { QUBIT_COUNT = 500 };
    char letters[QUBIT_COUNT + 1] = {0};
    const char *label = letters;
    double coefficient = 2.0;
    double value = 0.0;
    const char *program =
        "qubit[500] q; h q[0]; for int i in [0:498] { cx q[i], q[i + 1]; }";
    size_t first_qubit = 0;
    AlqQuantumCircuit *circuit = NULL;
    AlqSparsePauliOp *parity = NULL;
    memset(letters, 'X', QUBIT_COUNT);
    CHECK(alq_quantum_circuit_from_qasm(program, &circuit) == ALQ_OK);
    CHECK(alq_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &parity) == ALQ_OK);

    CHECK(alq_get_expectation_value(circuit, parity, &value) == ALQ_OK);
    CHECK(value == 2.0);

    CHECK(alq_quantum_circuit_append(circuit, "t", NULL, 0, &first_qubit, 1) == ALQ_OK);
    CHECK(alq_get_expectation_value(circuit, parity, &value) == ALQ_UNSUPPORTED);
    alq_sparse_pauli_op_free(parity);
    alq_quantum_circuit_free(circuit);
}

static void an_observable_is_estimated_on_noisy_qubits(void) {
    const char *label = "X";
    double coefficient = 1.0;
    double value = 0.0;
    AlqQuantumCircuit *circuit = NULL;
    AlqSparsePauliOp *observable = NULL;
    AlqNoiseModel *noise = NULL;
    AlqSimulationOptions *options = NULL;
    CHECK(alq_quantum_circuit_from_qasm("qubit q; h q;", &circuit) == ALQ_OK);
    CHECK(alq_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &observable) == ALQ_OK);
    CHECK(alq_noise_model_new(&noise) == ALQ_OK);
    CHECK(alq_noise_model_set_phase_flip(noise, 1.0) == ALQ_OK);
    CHECK(alq_simulation_options_new(&options) == ALQ_OK);
    CHECK(alq_simulation_options_set_shots(options, 10) == ALQ_OK);
    CHECK(alq_simulation_options_set_noise(options, noise) == ALQ_OK);

    CHECK(alq_estimate_expectation_value(circuit, observable, options, &value) == ALQ_OK);
    CHECK(fabs(value + 1.0) < 1e-12);
    CHECK(alq_estimate_expectation_value(circuit, observable, NULL, &value) == ALQ_OK);
    CHECK(fabs(value - 1.0) < 1e-12);
    alq_simulation_options_free(options);
    alq_noise_model_free(noise);
    alq_sparse_pauli_op_free(observable);
    alq_quantum_circuit_free(circuit);
}

static void counts_from_elsewhere_have_an_expectation_value(void) {
    AlqSparsePauliOp *observable = new_observable("ZZ");
    AlqCounts *counts = NULL;
    AlqCount entry;
    const char *keys[] = {"11", "00", "01"};
    uint64_t values[] = {30, 60, 10};
    double value = 0;

    CHECK(alq_counts_from_list(keys, 3, values, 3, &counts) == ALQ_OK);

    CHECK(alq_counts_get(counts, 0, &entry) == ALQ_OK);
    CHECK(strcmp(entry.key, "00") == 0 && entry.count == 60);
    CHECK(alq_get_expectation_value_of_counts(counts, observable, &value) == ALQ_OK);
    CHECK(is_near(value, 0.8));
    alq_counts_free(counts);
    alq_sparse_pauli_op_free(observable);
}

static void a_key_given_twice_or_without_a_count_is_refused(void) {
    AlqCounts *counts = NULL;
    const char *keys[] = {"0", "0"};
    uint64_t values[] = {1, 2};

    CHECK(alq_counts_from_list(keys, 2, values, 2, &counts) == ALQ_INVALID_INPUT);
    CHECK(strcmp(alq_last_error_message(), "invalid input: the key '0' is given twice") == 0);
    CHECK(alq_counts_from_list(keys, 2, values, 1, &counts) == ALQ_INVALID_INPUT);
    CHECK(counts == NULL);
}

static void an_observable_on_other_qubits_is_refused(void) {
    AlqStatevector *statevector = get_state(BELL);
    AlqCounts *counts = count_shots("qubit[2] q; bit[2] c; c = measure q;");
    AlqSparsePauliOp *observable = new_observable("ZZZ");
    double value = 99;

    CHECK(alq_statevector_expectation_value(statevector, observable, &value) ==
          ALQ_INVALID_INPUT);
    CHECK(alq_get_expectation_value_of_counts(counts, observable, &value) == ALQ_INVALID_INPUT);

    CHECK(value == 99);
    alq_sparse_pauli_op_free(observable);
    alq_counts_free(counts);
    alq_statevector_free(statevector);
}

static void counts_say_nothing_of_an_x(void) {
    AlqCounts *counts = count_shots("qubit[2] q; bit[2] c; c = measure q;");
    AlqSparsePauliOp *observable = new_observable("XX");
    double value = 99;

    CHECK(alq_get_expectation_value_of_counts(counts, observable, &value) == ALQ_INVALID_INPUT);

    CHECK(strstr(alq_last_error_message(), "'XX' has an X or a Y") != NULL);
    CHECK(value == 99);
    alq_sparse_pauli_op_free(observable);
    alq_counts_free(counts);
}

static void counts_of_operations_have_no_expectation_value(void) {
    AlqQuantumCircuit *circuit = NULL;
    AlqCounts *counts = NULL;
    AlqSparsePauliOp *observable = new_observable("Z");
    double value = 99;
    CHECK(alq_quantum_circuit_from_qasm("qubit q; h q;", &circuit) == ALQ_OK);
    CHECK(alq_quantum_circuit_count_ops(circuit, &counts) == ALQ_OK);

    CHECK(alq_get_expectation_value_of_counts(counts, observable, &value) == ALQ_INVALID_INPUT);

    const char *expected = "invalid input: a key of counts is of 0 and 1, and not 'h'";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
    alq_counts_free(counts);
    alq_quantum_circuit_free(circuit);
    alq_sparse_pauli_op_free(observable);
}

int main(void) {
    an_observable_gives_back_its_terms();
    what_is_no_observable_is_refused();
    the_qubits_of_a_bell_pair_agree_in_z_and_in_x();
    the_last_letter_is_qubit_0();
    a_circuit_has_an_expectation_value_without_a_state();
    an_observable_is_estimated_on_noisy_qubits();
    counts_from_elsewhere_have_an_expectation_value();
    a_key_given_twice_or_without_a_count_is_refused();
    an_observable_on_other_qubits_is_refused();
    counts_say_nothing_of_an_x();
    counts_of_operations_have_no_expectation_value();
    return 0;
}
