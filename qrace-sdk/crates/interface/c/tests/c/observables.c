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

/* An observable is made, read, and asked of a state and of counts. */

#include <math.h>
#include <string.h>

#include "check.h"

static const char *BELL = "qubit[2] q; h q[0]; cx q[0], q[1];";

static bool is_near(double value, double expected) {
    return fabs(value - expected) < 1e-12;
}

/* An observable of one Pauli string, times 1. */
static QraceSparsePauliOp *new_observable(const char *label) {
    QraceSparsePauliOp *observable = NULL;
    double coefficient = 1.0;
    CHECK(qrace_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &observable) == QRACE_OK);
    CHECK(observable != NULL);
    return observable;
}

static QraceStatevector *get_state(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    QraceStatevector *statevector = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    qrace_quantum_circuit_free(circuit);
    return statevector;
}

static QraceCounts *count_shots(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    QraceSimulationResult *result = NULL;
    QraceCounts *counts = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    CHECK(qrace_simulate(circuit, NULL, &result) == QRACE_OK);
    CHECK(qrace_simulation_result_get_counts(result, &counts) == QRACE_OK);
    qrace_simulation_result_free(result);
    qrace_quantum_circuit_free(circuit);
    return counts;
}

static void an_observable_gives_back_its_terms(void) {
    QraceSparsePauliOp *observable = NULL;
    const char *labels[] = {"ZZ", "XI"};
    double coefficients[] = {1.0, 0.5};
    QracePauliTerm term;
    size_t count = 0;
    size_t num_qubits = 0;

    CHECK(qrace_sparse_pauli_op_from_list(labels, 2, coefficients, 2, &observable) == QRACE_OK);

    CHECK(qrace_sparse_pauli_op_num_qubits(observable, &num_qubits) == QRACE_OK);
    CHECK(num_qubits == 2);
    CHECK(qrace_sparse_pauli_op_get_term_count(observable, &count) == QRACE_OK);
    CHECK(count == 2);
    CHECK(qrace_sparse_pauli_op_get_term(observable, 0, &term) == QRACE_OK);
    CHECK(strcmp(term.label, "ZZ") == 0 && term.coefficient == 1.0);
    CHECK(qrace_sparse_pauli_op_get_term(observable, 1, &term) == QRACE_OK);
    CHECK(strcmp(term.label, "XI") == 0 && term.coefficient == 0.5);
    CHECK(qrace_sparse_pauli_op_get_term(observable, 2, &term) == QRACE_INVALID_INPUT);
    const char *expected = "invalid input: there is no term 2: the observable has 2";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    qrace_sparse_pauli_op_free(observable);
}

static void what_is_no_observable_is_refused(void) {
    QraceSparsePauliOp *observable = NULL;
    const char *of_two_lengths[] = {"ZZ", "X"};
    const char *no_pauli[] = {"ZA"};
    double coefficients[] = {1.0, 0.5};

    CHECK(qrace_sparse_pauli_op_from_list(NULL, 0, NULL, 0, &observable) == QRACE_INVALID_INPUT);
    CHECK(qrace_sparse_pauli_op_from_list(of_two_lengths, 2, coefficients, 2, &observable) ==
          QRACE_INVALID_INPUT);
    CHECK(qrace_sparse_pauli_op_from_list(no_pauli, 1, coefficients, 1, &observable) ==
          QRACE_INVALID_INPUT);
    CHECK(qrace_sparse_pauli_op_from_list(no_pauli, 1, coefficients, 2, &observable) ==
          QRACE_INVALID_INPUT);
    const char *expected =
        "invalid input: 'labels' and 'coefficients' go together, and have 1 and 2 values";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    CHECK(observable == NULL);
}

static void the_qubits_of_a_bell_pair_agree_in_z_and_in_x(void) {
    QraceStatevector *statevector = get_state(BELL);
    QraceSparsePauliOp *observable = NULL;
    const char *labels[] = {"ZZ", "XX", "IZ"};
    double coefficients[] = {1.0, 0.5, 4.0};
    double value = 0;
    CHECK(qrace_sparse_pauli_op_from_list(labels, 3, coefficients, 3, &observable) == QRACE_OK);

    CHECK(qrace_statevector_expectation_value(statevector, observable, &value) == QRACE_OK);

    CHECK(is_near(value, 1.5));
    qrace_sparse_pauli_op_free(observable);
    qrace_statevector_free(statevector);
}

static void the_last_letter_is_qubit_0(void) {
    const char *qasm = "qubit[2] q; bit[2] c; x q[0]; c = measure q;";
    QraceStatevector *statevector = get_state("qubit[2] q; x q[0];");
    QraceCounts *counts = count_shots(qasm);
    QraceSparsePauliOp *on_qubit_0 = new_observable("IZ");
    QraceSparsePauliOp *on_qubit_1 = new_observable("ZI");
    double value = 0;

    CHECK(qrace_statevector_expectation_value(statevector, on_qubit_0, &value) == QRACE_OK);
    CHECK(is_near(value, -1));
    CHECK(qrace_statevector_expectation_value(statevector, on_qubit_1, &value) == QRACE_OK);
    CHECK(is_near(value, 1));
    CHECK(qrace_get_expectation_value_of_counts(counts, on_qubit_0, &value) == QRACE_OK);
    CHECK(is_near(value, -1));
    CHECK(qrace_get_expectation_value_of_counts(counts, on_qubit_1, &value) == QRACE_OK);
    CHECK(is_near(value, 1));
    qrace_sparse_pauli_op_free(on_qubit_1);
    qrace_sparse_pauli_op_free(on_qubit_0);
    qrace_counts_free(counts);
    qrace_statevector_free(statevector);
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
    QraceQuantumCircuit *circuit = NULL;
    QraceSparsePauliOp *parity = NULL;
    memset(letters, 'X', QUBIT_COUNT);
    CHECK(qrace_quantum_circuit_from_qasm(program, &circuit) == QRACE_OK);
    CHECK(qrace_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &parity) == QRACE_OK);

    CHECK(qrace_get_expectation_value(circuit, parity, &value) == QRACE_OK);
    CHECK(value == 2.0);

    CHECK(qrace_quantum_circuit_append(circuit, "t", NULL, 0, &first_qubit, 1) == QRACE_OK);
    CHECK(qrace_get_expectation_value(circuit, parity, &value) == QRACE_UNSUPPORTED);
    qrace_sparse_pauli_op_free(parity);
    qrace_quantum_circuit_free(circuit);
}

static void an_observable_is_estimated_on_noisy_qubits(void) {
    const char *label = "X";
    double coefficient = 1.0;
    double value = 0.0;
    QraceQuantumCircuit *circuit = NULL;
    QraceSparsePauliOp *observable = NULL;
    QraceNoiseModel *noise = NULL;
    QraceSimulationOptions *options = NULL;
    CHECK(qrace_quantum_circuit_from_qasm("qubit q; h q;", &circuit) == QRACE_OK);
    CHECK(qrace_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &observable) == QRACE_OK);
    CHECK(qrace_noise_model_new(&noise) == QRACE_OK);
    CHECK(qrace_noise_model_set_phase_flip(noise, 1.0) == QRACE_OK);
    CHECK(qrace_simulation_options_new(&options) == QRACE_OK);
    CHECK(qrace_simulation_options_set_shots(options, 10) == QRACE_OK);
    CHECK(qrace_simulation_options_set_noise(options, noise) == QRACE_OK);

    CHECK(qrace_estimate_expectation_value(circuit, observable, options, &value) == QRACE_OK);
    CHECK(fabs(value + 1.0) < 1e-12);
    CHECK(qrace_estimate_expectation_value(circuit, observable, NULL, &value) == QRACE_OK);
    CHECK(fabs(value - 1.0) < 1e-12);
    qrace_simulation_options_free(options);
    qrace_noise_model_free(noise);
    qrace_sparse_pauli_op_free(observable);
    qrace_quantum_circuit_free(circuit);
}

static void counts_from_elsewhere_have_an_expectation_value(void) {
    QraceSparsePauliOp *observable = new_observable("ZZ");
    QraceCounts *counts = NULL;
    QraceCount entry;
    const char *keys[] = {"11", "00", "01"};
    uint64_t values[] = {30, 60, 10};
    double value = 0;

    CHECK(qrace_counts_from_list(keys, 3, values, 3, &counts) == QRACE_OK);

    CHECK(qrace_counts_get(counts, 0, &entry) == QRACE_OK);
    CHECK(strcmp(entry.key, "00") == 0 && entry.count == 60);
    CHECK(qrace_get_expectation_value_of_counts(counts, observable, &value) == QRACE_OK);
    CHECK(is_near(value, 0.8));
    qrace_counts_free(counts);
    qrace_sparse_pauli_op_free(observable);
}

static void a_key_given_twice_or_without_a_count_is_refused(void) {
    QraceCounts *counts = NULL;
    const char *keys[] = {"0", "0"};
    uint64_t values[] = {1, 2};

    CHECK(qrace_counts_from_list(keys, 2, values, 2, &counts) == QRACE_INVALID_INPUT);
    CHECK(strcmp(qrace_last_error_message(), "invalid input: the key '0' is given twice") == 0);
    CHECK(qrace_counts_from_list(keys, 2, values, 1, &counts) == QRACE_INVALID_INPUT);
    CHECK(counts == NULL);
}

static void an_observable_on_other_qubits_is_refused(void) {
    QraceStatevector *statevector = get_state(BELL);
    QraceCounts *counts = count_shots("qubit[2] q; bit[2] c; c = measure q;");
    QraceSparsePauliOp *observable = new_observable("ZZZ");
    double value = 99;

    CHECK(qrace_statevector_expectation_value(statevector, observable, &value) ==
          QRACE_INVALID_INPUT);
    CHECK(qrace_get_expectation_value_of_counts(counts, observable, &value) == QRACE_INVALID_INPUT);

    CHECK(value == 99);
    qrace_sparse_pauli_op_free(observable);
    qrace_counts_free(counts);
    qrace_statevector_free(statevector);
}

static void counts_say_nothing_of_an_x(void) {
    QraceCounts *counts = count_shots("qubit[2] q; bit[2] c; c = measure q;");
    QraceSparsePauliOp *observable = new_observable("XX");
    double value = 99;

    CHECK(qrace_get_expectation_value_of_counts(counts, observable, &value) == QRACE_INVALID_INPUT);

    CHECK(strstr(qrace_last_error_message(), "'XX' has an X or a Y") != NULL);
    CHECK(value == 99);
    qrace_sparse_pauli_op_free(observable);
    qrace_counts_free(counts);
}

static void counts_of_operations_have_no_expectation_value(void) {
    QraceQuantumCircuit *circuit = NULL;
    QraceCounts *counts = NULL;
    QraceSparsePauliOp *observable = new_observable("Z");
    double value = 99;
    CHECK(qrace_quantum_circuit_from_qasm("qubit q; h q;", &circuit) == QRACE_OK);
    CHECK(qrace_quantum_circuit_count_ops(circuit, &counts) == QRACE_OK);

    CHECK(qrace_get_expectation_value_of_counts(counts, observable, &value) == QRACE_INVALID_INPUT);

    const char *expected = "invalid input: a key of counts is of 0 and 1, and not 'h'";
    CHECK(strcmp(qrace_last_error_message(), expected) == 0);
    qrace_counts_free(counts);
    qrace_quantum_circuit_free(circuit);
    qrace_sparse_pauli_op_free(observable);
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
