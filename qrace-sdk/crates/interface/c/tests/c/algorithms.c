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

/* Each ready-made circuit is made, and does what it is for. */

#include <math.h>
#include <string.h>

#include "check.h"

static bool is_near(double value, double expected) {
    return fabs(value - expected) < 1e-9;
}

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

/* A circuit with another after it. Both are freed. */
static QraceQuantumCircuit *join(QraceQuantumCircuit *first, QraceQuantumCircuit *second) {
    QraceQuantumCircuit *joined = NULL;
    CHECK(qrace_quantum_circuit_compose(first, second, NULL, 0, NULL, 0, &joined) == QRACE_OK);
    qrace_quantum_circuit_free(second);
    qrace_quantum_circuit_free(first);
    return joined;
}

/* How likely the qubits of a circuit are to have the value of a number. The circuit is freed. */
static double get_probability(QraceQuantumCircuit *circuit, size_t value) {
    QraceStatevector *statevector = NULL;
    const double *probabilities = NULL;
    size_t count = 0;
    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    CHECK(qrace_statevector_get_probabilities(statevector, &probabilities, &count) == QRACE_OK);
    CHECK(value < count);
    double probability = probabilities[value];
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
    return probability;
}

static size_t count_parameters(const QraceQuantumCircuit *circuit) {
    size_t count = 0;
    CHECK(qrace_quantum_circuit_get_parameter_count(circuit, &count) == QRACE_OK);
    return count;
}

static void a_fourier_transform_makes_every_value_of_0_alike(void) {
    QraceQuantumCircuit *circuit = NULL;

    CHECK(qrace_qft(3, &circuit) == QRACE_OK);

    CHECK(is_near(get_probability(circuit, 5), 1.0 / 8.0));
}

static void a_phase_is_estimated(void) {
    /* A turn of 3/8 of a circle of a qubit that is 1, the one after the three evaluated. */
    QraceQuantumCircuit *turn = read_circuit("qubit q; p(3 * pi / 4) q;");
    QraceQuantumCircuit *estimation = NULL;

    CHECK(qrace_phase_estimation(3, turn, &estimation) == QRACE_OK);

    QraceQuantumCircuit *circuit = join(read_circuit("qubit[4] q; x q[3];"), estimation);
    CHECK(is_near(get_probability(circuit, 8 + 3), 1.0));
    qrace_quantum_circuit_free(turn);
}

static void a_marked_value_is_found(void) {
    const char *marked_states[] = {"10"};
    QraceQuantumCircuit *start = read_circuit("qubit[2] q; h q;");
    QraceQuantumCircuit *oracle = NULL;
    QraceQuantumCircuit *step = NULL;
    QraceQuantumCircuit *same_step = NULL;
    uint32_t num_iterations = 0;

    CHECK(qrace_grover_oracle(marked_states, 1, &oracle) == QRACE_OK);
    CHECK(qrace_grover_operator(oracle, NULL, &step) == QRACE_OK);
    CHECK(qrace_grover_operator(oracle, start, &same_step) == QRACE_OK);
    CHECK(qrace_optimal_num_iterations(1, 2, &num_iterations) == QRACE_OK);

    CHECK(num_iterations == 1);
    CHECK(is_near(get_probability(join(read_circuit("qubit[2] q; h q;"), step), 2), 1.0));
    CHECK(is_near(get_probability(join(start, same_step), 2), 1.0));
    qrace_quantum_circuit_free(oracle);
}

static void an_ansatz_has_its_angles_as_parameters(void) {
    QraceQuantumCircuit *real = NULL;
    QraceQuantumCircuit *su2 = NULL;

    CHECK(qrace_real_amplitudes(3, QRACE_ENTANGLEMENT_REVERSE_LINEAR, 1, &real) == QRACE_OK);
    CHECK(qrace_efficient_su2(3, QRACE_ENTANGLEMENT_CIRCULAR, 1, &su2) == QRACE_OK);

    CHECK(count_parameters(real) == 6);
    CHECK(count_parameters(su2) == 12);
    qrace_quantum_circuit_free(su2);
    qrace_quantum_circuit_free(real);
}

static void an_entanglement_says_which_qubits_a_layer_ties(void) {
    const QraceEntanglement entanglements[] = {QRACE_ENTANGLEMENT_REVERSE_LINEAR,
                                             QRACE_ENTANGLEMENT_LINEAR, QRACE_ENTANGLEMENT_CIRCULAR,
                                             QRACE_ENTANGLEMENT_FULL};
    const char *first_ties[] = {"cx q[2], q[3];", "cx q[0], q[1];", "cx q[3], q[0];",
                                "cx q[0], q[1];"};
    const size_t tie_counts[] = {3, 3, 4, 6};

    for (size_t index = 0; index < 4; index++) {
        QraceQuantumCircuit *circuit = NULL;
        char *qasm = NULL;
        CHECK(qrace_real_amplitudes(4, entanglements[index], 1, &circuit) == QRACE_OK);
        CHECK(qrace_quantum_circuit_to_qasm(circuit, &qasm) == QRACE_OK);

        const char *tie = strstr(qasm, "cx ");
        CHECK(tie != NULL);
        CHECK(strncmp(tie, first_ties[index], strlen(first_ties[index])) == 0);
        size_t tie_count = 0;
        for (; tie != NULL; tie = strstr(tie + 1, "cx ")) {
            tie_count++;
        }
        CHECK(tie_count == tie_counts[index]);
        qrace_free_string(qasm);
        qrace_quantum_circuit_free(circuit);
    }
}

static void a_cost_becomes_an_ansatz(void) {
    const char *labels[] = {"IZZ", "ZZI"};
    const double coefficients[] = {1.0, 1.0};
    QraceSparsePauliOp *cost = NULL;
    QraceQuantumCircuit *ansatz = NULL;
    const char *name = NULL;
    CHECK(qrace_sparse_pauli_op_from_list(labels, 2, coefficients, 2, &cost) == QRACE_OK);

    CHECK(qrace_qaoa_ansatz(cost, 2, &ansatz) == QRACE_OK);

    CHECK(count_parameters(ansatz) == 4);
    CHECK(qrace_quantum_circuit_get_parameter(ansatz, 2, &name) == QRACE_OK);
    CHECK(strcmp(name, "gamma_0") == 0);
    qrace_quantum_circuit_free(ansatz);
    qrace_sparse_pauli_op_free(cost);
}

static void numbers_are_added_and_multiplied(void) {
    QraceQuantumCircuit *sum = NULL;
    QraceQuantumCircuit *product = NULL;

    CHECK(qrace_adder(2, &sum) == QRACE_OK);
    CHECK(qrace_multiplier(2, &product) == QRACE_OK);

    /* 3 + 2 is 5: `a` 3, `b` 1 and `carry` 1. */
    sum = join(read_circuit("qubit[6] q; x q[0]; x q[1]; x q[3];"), sum);
    CHECK(is_near(get_probability(sum, 3 + (1 << 2) + (1 << 4)), 1.0));
    /* 3 * 2 is 6. */
    product = join(read_circuit("qubit[9] q; x q[0]; x q[1]; x q[3];"), product);
    CHECK(is_near(get_probability(product, 3 + (2 << 2) + (6 << 4)), 1.0));
}

static void a_state_is_prepared(void) {
    const QraceComplex state[] = {{0.6, 0.0}, {0.0, 0.8}};
    QraceQuantumCircuit *circuit = NULL;
    QraceStatevector *statevector = NULL;
    QraceComplex amplitude;

    CHECK(qrace_prepare_state(state, 2, &circuit) == QRACE_OK);

    CHECK(qrace_get_statevector(circuit, &statevector) == QRACE_OK);
    CHECK(qrace_statevector_get_amplitude(statevector, 1, &amplitude) == QRACE_OK);
    CHECK(is_near(amplitude.re, 0.0) && is_near(amplitude.im, 0.8));
    qrace_statevector_free(statevector);
    qrace_quantum_circuit_free(circuit);
}

static void what_cannot_be_made_is_refused(void) {
    const QraceComplex too_long[] = {{1.0, 0.0}, {1.0, 0.0}};
    QraceQuantumCircuit *measured = read_circuit("qubit q; bit c; c = measure q;");
    QraceQuantumCircuit *circuit = measured;
    uint32_t num_iterations = 7;

    CHECK(qrace_phase_estimation(1, measured, &circuit) == QRACE_INVALID_INPUT);
    CHECK(circuit == NULL);
    CHECK(qrace_grover_oracle(NULL, 0, &circuit) == QRACE_INVALID_INPUT);
    CHECK(qrace_prepare_state(too_long, 2, &circuit) == QRACE_INVALID_INPUT);
    CHECK(qrace_qft(1025, &circuit) == QRACE_UNSUPPORTED);
    CHECK(qrace_adder(10001, &circuit) == QRACE_UNSUPPORTED);
    CHECK(qrace_optimal_num_iterations(1, 53, &num_iterations) == QRACE_UNSUPPORTED);
    CHECK(num_iterations == 7);
    qrace_quantum_circuit_free(measured);
}

int main(void) {
    a_fourier_transform_makes_every_value_of_0_alike();
    a_phase_is_estimated();
    a_marked_value_is_found();
    an_ansatz_has_its_angles_as_parameters();
    an_entanglement_says_which_qubits_a_layer_ties();
    a_cost_becomes_an_ansatz();
    numbers_are_added_and_multiplied();
    a_state_is_prepared();
    what_cannot_be_made_is_refused();
    return 0;
}
