# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

qft <- function(num_qubits) {
  new_circuit(qrace_qft(num_qubits))
}

phase_estimation <- function(num_evaluation_qubits, unitary) {
  unitary <- get_handle(unitary, "quantum_circuit", "unitary")
  new_circuit(qrace_phase_estimation(num_evaluation_qubits, unitary))
}

grover_oracle <- function(marked_states) {
  new_circuit(qrace_grover_oracle(marked_states))
}

grover_operator <- function(oracle, state_preparation = NULL) {
  oracle <- get_handle(oracle, "quantum_circuit", "oracle")
  if (!is.null(state_preparation)) {
    state_preparation <- get_handle(state_preparation, "quantum_circuit", "state_preparation")
  }
  new_circuit(qrace_grover_operator(oracle, state_preparation))
}

optimal_num_iterations <- function(num_solutions, num_qubits) {
  qrace_optimal_num_iterations(num_solutions, num_qubits)
}

real_amplitudes <- function(num_qubits, entanglement = "reverse_linear", reps = 3) {
  new_circuit(qrace_real_amplitudes(num_qubits, entanglement, reps))
}

efficient_su2 <- function(num_qubits, entanglement = "reverse_linear", reps = 3) {
  new_circuit(qrace_efficient_su2(num_qubits, entanglement, reps))
}

qaoa_ansatz <- function(cost_operator, reps = 1) {
  new_circuit(qrace_qaoa_ansatz(get_handle(cost_operator, "sparse_pauli_op", "cost_operator"), reps))
}

adder <- function(num_state_qubits) {
  new_circuit(qrace_adder(num_state_qubits))
}

multiplier <- function(num_state_qubits) {
  new_circuit(qrace_multiplier(num_state_qubits))
}

prepare_state <- function(amplitudes) {
  if (!is.numeric(amplitudes) && !is.complex(amplitudes)) {
    stop("`amplitudes` must be numbers", call. = FALSE)
  }
  refuse_class(amplitudes, "amplitudes")
  new_circuit(qrace_prepare_state(Map(QraceComplex, Re(amplitudes), Im(amplitudes), USE.NAMES = FALSE)))
}
