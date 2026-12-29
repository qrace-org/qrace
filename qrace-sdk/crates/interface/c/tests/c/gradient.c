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

/* The slope of an expected value is worked out for each parameter of a circuit. */

#include <math.h>

#include "check.h"

/* Its state is expected to measure cos(a) * cos(b) of ZZ. */
static const char *TWO_ANGLES =
    "input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];";

static bool is_near(double value, double expected) {
    return fabs(value - expected) < 1e-8;
}

static QraceQuantumCircuit *read_circuit(const char *qasm) {
    QraceQuantumCircuit *circuit = NULL;
    CHECK(qrace_quantum_circuit_from_qasm(qasm, &circuit) == QRACE_OK);
    return circuit;
}

/* An observable of one Pauli string, times 2. */
static QraceSparsePauliOp *new_observable(const char *label) {
    QraceSparsePauliOp *observable = NULL;
    double coefficient = 2.0;
    CHECK(qrace_sparse_pauli_op_from_list(&label, 1, &coefficient, 1, &observable) == QRACE_OK);
    return observable;
}

static void a_gradient_has_a_number_a_parameter(void) {
    QraceQuantumCircuit *circuit = read_circuit(TWO_ANGLES);
    QraceSparsePauliOp *observable = new_observable("ZZ");
    QraceGradient *gradient = NULL;
    /* The values are given in another order than the circuit has its parameters in. */
    const char *names[] = {"b", "a"};
    const double angles[] = {0.3, 0.7};
    const double *values = NULL;
    size_t count = 0;

    CHECK(qrace_get_gradient(circuit, names, 2, angles, 2, observable, &gradient) == QRACE_OK);

    CHECK(qrace_gradient_get_values(gradient, &values, &count) == QRACE_OK);
    CHECK(count == 2);
    CHECK(is_near(values[0], -2.0 * sin(0.7) * cos(0.3)));
    CHECK(is_near(values[1], -2.0 * cos(0.7) * sin(0.3)));
    qrace_gradient_free(gradient);
    qrace_sparse_pauli_op_free(observable);
    qrace_quantum_circuit_free(circuit);
}

static void a_circuit_without_parameters_has_an_empty_gradient(void) {
    QraceQuantumCircuit *circuit = read_circuit("qubit q; h q;");
    QraceSparsePauliOp *observable = new_observable("Z");
    QraceGradient *gradient = NULL;
    const double *values = NULL;
    size_t count = 7;

    CHECK(qrace_get_gradient(circuit, NULL, 0, NULL, 0, observable, &gradient) == QRACE_OK);

    CHECK(qrace_gradient_get_values(gradient, &values, &count) == QRACE_OK);
    CHECK(count == 0);
    qrace_gradient_free(gradient);
    qrace_sparse_pauli_op_free(observable);
    qrace_quantum_circuit_free(circuit);
}

static void an_observable_outlives_the_one_it_is_a_copy_of(void) {
    QraceSparsePauliOp *observable = new_observable("ZZ");
    QraceSparsePauliOp *copy = NULL;
    QracePauliTerm term;

    CHECK(qrace_sparse_pauli_op_copy(observable, &copy) == QRACE_OK);
    qrace_sparse_pauli_op_free(observable);

    CHECK(qrace_sparse_pauli_op_get_term(copy, 0, &term) == QRACE_OK);
    CHECK(term.label[0] == 'Z' && term.coefficient == 2.0);
    qrace_sparse_pauli_op_free(copy);
}

static void what_has_no_gradient_is_refused(void) {
    QraceQuantumCircuit *circuit = read_circuit(TWO_ANGLES);
    QraceQuantumCircuit *measured =
        read_circuit("input float a; qubit q; bit c; rx(a) q; c = measure q; h q;");
    QraceSparsePauliOp *observable = new_observable("ZZ");
    QraceSparsePauliOp *small_observable = new_observable("Z");
    QraceGradient *gradient = NULL;
    const char *names[] = {"a", "b"};
    const double angles[] = {0.3, 0.7};

    CHECK(qrace_get_gradient(circuit, names, 1, angles, 1, observable, &gradient) ==
          QRACE_INVALID_INPUT);
    CHECK(qrace_get_gradient(circuit, names, 2, angles, 1, observable, &gradient) ==
          QRACE_INVALID_INPUT);
    CHECK(qrace_get_gradient(circuit, names, 2, angles, 2, small_observable, &gradient) ==
          QRACE_INVALID_INPUT);
    CHECK(qrace_get_gradient(measured, names, 1, angles, 1, small_observable, &gradient) ==
          QRACE_INVALID_INPUT);
    CHECK(gradient == NULL);
    qrace_sparse_pauli_op_free(small_observable);
    qrace_sparse_pauli_op_free(observable);
    qrace_quantum_circuit_free(measured);
    qrace_quantum_circuit_free(circuit);
}

int main(void) {
    a_gradient_has_a_number_a_parameter();
    a_circuit_without_parameters_has_an_empty_gradient();
    an_observable_outlives_the_one_it_is_a_copy_of();
    what_has_no_gradient_is_refused();
    return 0;
}
