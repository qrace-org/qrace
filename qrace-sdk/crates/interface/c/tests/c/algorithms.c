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

/* Each ready-made circuit is made, and does what it is for. */

#include <math.h>
#include <string.h>

#include "check.h"

static bool is_near(double value, double expected) {
    return fabs(value - expected) < 1e-9;
}

static AlqQuantumCircuit *read_circuit(const char *qasm) {
    AlqQuantumCircuit *circuit = NULL;
    CHECK(alq_quantum_circuit_from_qasm(qasm, &circuit) == ALQ_OK);
    return circuit;
}

/* A circuit with another after it. Both are freed. */
static AlqQuantumCircuit *join(AlqQuantumCircuit *first, AlqQuantumCircuit *second) {
    AlqQuantumCircuit *joined = NULL;
    CHECK(alq_quantum_circuit_compose(first, second, NULL, 0, NULL, 0, &joined) == ALQ_OK);
    alq_quantum_circuit_free(second);
    alq_quantum_circuit_free(first);
    return joined;
}

/* How likely the qubits of a circuit are to have the value of a number. The circuit is freed. */
static double get_probability(AlqQuantumCircuit *circuit, size_t value) {
    AlqStatevector *statevector = NULL;
    const double *probabilities = NULL;
    size_t count = 0;
    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_OK);
    CHECK(alq_statevector_get_probabilities(statevector, &probabilities, &count) == ALQ_OK);
    CHECK(value < count);
    double probability = probabilities[value];
    alq_statevector_free(statevector);
    alq_quantum_circuit_free(circuit);
    return probability;
}

static size_t count_parameters(const AlqQuantumCircuit *circuit) {
    size_t count = 0;
    CHECK(alq_quantum_circuit_get_parameter_count(circuit, &count) == ALQ_OK);
    return count;
}

static void a_fourier_transform_makes_every_value_of_0_alike(void) {
    AlqQuantumCircuit *circuit = NULL;

    CHECK(alq_qft(3, &circuit) == ALQ_OK);

    CHECK(is_near(get_probability(circuit, 5), 1.0 / 8.0));
}

static void a_phase_is_estimated(void) {
    /* A turn of 3/8 of a circle of a qubit that is 1, the one after the three evaluated. */
    AlqQuantumCircuit *turn = read_circuit("qubit q; p(3 * pi / 4) q;");
    AlqQuantumCircuit *estimation = NULL;

    CHECK(alq_phase_estimation(3, turn, &estimation) == ALQ_OK);

    AlqQuantumCircuit *circuit = join(read_circuit("qubit[4] q; x q[3];"), estimation);
    CHECK(is_near(get_probability(circuit, 8 + 3), 1.0));
    alq_quantum_circuit_free(turn);
}

static void a_marked_value_is_found(void) {
    const char *marked_states[] = {"10"};
    AlqQuantumCircuit *start = read_circuit("qubit[2] q; h q;");
    AlqQuantumCircuit *oracle = NULL;
    AlqQuantumCircuit *step = NULL;
    AlqQuantumCircuit *same_step = NULL;
    uint32_t num_iterations = 0;

    CHECK(alq_grover_oracle(marked_states, 1, &oracle) == ALQ_OK);
    CHECK(alq_grover_operator(oracle, NULL, &step) == ALQ_OK);
    CHECK(alq_grover_operator(oracle, start, &same_step) == ALQ_OK);
    CHECK(alq_optimal_num_iterations(1, 2, &num_iterations) == ALQ_OK);

    CHECK(num_iterations == 1);
    CHECK(is_near(get_probability(join(read_circuit("qubit[2] q; h q;"), step), 2), 1.0));
    CHECK(is_near(get_probability(join(start, same_step), 2), 1.0));
    alq_quantum_circuit_free(oracle);
}

static void an_ansatz_has_its_angles_as_parameters(void) {
    AlqQuantumCircuit *real = NULL;
    AlqQuantumCircuit *su2 = NULL;

    CHECK(alq_real_amplitudes(3, ALQ_ENTANGLEMENT_REVERSE_LINEAR, 1, &real) == ALQ_OK);
    CHECK(alq_efficient_su2(3, ALQ_ENTANGLEMENT_CIRCULAR, 1, &su2) == ALQ_OK);

    CHECK(count_parameters(real) == 6);
    CHECK(count_parameters(su2) == 12);
    alq_quantum_circuit_free(su2);
    alq_quantum_circuit_free(real);
}

static void an_entanglement_says_which_qubits_a_layer_ties(void) {
    const AlqEntanglement entanglements[] = {ALQ_ENTANGLEMENT_REVERSE_LINEAR,
                                             ALQ_ENTANGLEMENT_LINEAR, ALQ_ENTANGLEMENT_CIRCULAR,
                                             ALQ_ENTANGLEMENT_FULL};
    const char *first_ties[] = {"cx q[2], q[3];", "cx q[0], q[1];", "cx q[3], q[0];",
                                "cx q[0], q[1];"};
    const size_t tie_counts[] = {3, 3, 4, 6};

    for (size_t index = 0; index < 4; index++) {
        AlqQuantumCircuit *circuit = NULL;
        char *qasm = NULL;
        CHECK(alq_real_amplitudes(4, entanglements[index], 1, &circuit) == ALQ_OK);
        CHECK(alq_quantum_circuit_to_qasm(circuit, &qasm) == ALQ_OK);

        const char *tie = strstr(qasm, "cx ");
        CHECK(tie != NULL);
        CHECK(strncmp(tie, first_ties[index], strlen(first_ties[index])) == 0);
        size_t tie_count = 0;
        for (; tie != NULL; tie = strstr(tie + 1, "cx ")) {
            tie_count++;
        }
        CHECK(tie_count == tie_counts[index]);
        alq_free_string(qasm);
        alq_quantum_circuit_free(circuit);
    }
}

static void a_cost_becomes_an_ansatz(void) {
    const char *labels[] = {"IZZ", "ZZI"};
    const double coefficients[] = {1.0, 1.0};
    AlqSparsePauliOp *cost = NULL;
    AlqQuantumCircuit *ansatz = NULL;
    const char *name = NULL;
    CHECK(alq_sparse_pauli_op_from_list(labels, 2, coefficients, 2, &cost) == ALQ_OK);

    CHECK(alq_qaoa_ansatz(cost, 2, &ansatz) == ALQ_OK);

    CHECK(count_parameters(ansatz) == 4);
    CHECK(alq_quantum_circuit_get_parameter(ansatz, 2, &name) == ALQ_OK);
    CHECK(strcmp(name, "gamma_0") == 0);
    alq_quantum_circuit_free(ansatz);
    alq_sparse_pauli_op_free(cost);
}

static void numbers_are_added_and_multiplied(void) {
    AlqQuantumCircuit *sum = NULL;
    AlqQuantumCircuit *product = NULL;

    CHECK(alq_adder(2, &sum) == ALQ_OK);
    CHECK(alq_multiplier(2, &product) == ALQ_OK);

    /* 3 + 2 is 5: `a` 3, `b` 1 and `carry` 1. */
    sum = join(read_circuit("qubit[6] q; x q[0]; x q[1]; x q[3];"), sum);
    CHECK(is_near(get_probability(sum, 3 + (1 << 2) + (1 << 4)), 1.0));
    /* 3 * 2 is 6. */
    product = join(read_circuit("qubit[9] q; x q[0]; x q[1]; x q[3];"), product);
    CHECK(is_near(get_probability(product, 3 + (2 << 2) + (6 << 4)), 1.0));
}

static void a_state_is_prepared(void) {
    const AlqComplex state[] = {{0.6, 0.0}, {0.0, 0.8}};
    AlqQuantumCircuit *circuit = NULL;
    AlqStatevector *statevector = NULL;
    AlqComplex amplitude;

    CHECK(alq_prepare_state(state, 2, &circuit) == ALQ_OK);

    CHECK(alq_get_statevector(circuit, &statevector) == ALQ_OK);
    CHECK(alq_statevector_get_amplitude(statevector, 1, &amplitude) == ALQ_OK);
    CHECK(is_near(amplitude.re, 0.0) && is_near(amplitude.im, 0.8));
    alq_statevector_free(statevector);
    alq_quantum_circuit_free(circuit);
}

static void what_cannot_be_made_is_refused(void) {
    const AlqComplex too_long[] = {{1.0, 0.0}, {1.0, 0.0}};
    AlqQuantumCircuit *measured = read_circuit("qubit q; bit c; c = measure q;");
    AlqQuantumCircuit *circuit = measured;
    uint32_t num_iterations = 7;

    CHECK(alq_phase_estimation(1, measured, &circuit) == ALQ_INVALID_INPUT);
    CHECK(circuit == NULL);
    CHECK(alq_grover_oracle(NULL, 0, &circuit) == ALQ_INVALID_INPUT);
    CHECK(alq_prepare_state(too_long, 2, &circuit) == ALQ_INVALID_INPUT);
    CHECK(alq_qft(1025, &circuit) == ALQ_UNSUPPORTED);
    CHECK(alq_adder(10001, &circuit) == ALQ_UNSUPPORTED);
    CHECK(alq_optimal_num_iterations(1, 53, &num_iterations) == ALQ_UNSUPPORTED);
    CHECK(num_iterations == 7);
    alq_quantum_circuit_free(measured);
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
