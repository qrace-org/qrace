# This code is part of alqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

library(alqontrol)
source("utils/checks.R")
source("utils/circuits.R")

# Whether a circuit leaves each value of its qubits as likely as expected, and no other.
has_probabilities <- function(circuit, expected) {
  probabilities <- get_statevector(circuit)$probabilities_dict()
  is_near(sum(expected), 1) && is_near(unname(probabilities[names(expected)]), unname(expected))
}

test("The Fourier transform of 0 has every value alike", {
  stopifnot(has_probabilities(qft(2), c("00" = 0.25, "01" = 0.25, "10" = 0.25, "11" = 0.25)))
})

test("A phase is estimated", {
  turn <- quantum_circuit(1)$p(3 / 8 * 2 * pi, 0)
  start <- quantum_circuit(4)$x(3)

  stopifnot(has_probabilities(start$compose(phase_estimation(3, turn)), c("1011" = 1)))
})

test("A search finds the value that is marked, from either start", {
  start <- quantum_circuit(2)$h(0)$h(1)
  oracle <- grover_oracle("10")

  stopifnot(optimal_num_iterations(1, 2) == 1)
  stopifnot(has_probabilities(start$compose(grover_operator(oracle)), c("10" = 1)))
  stopifnot(has_probabilities(start$compose(grover_operator(oracle, start)), c("10" = 1)))
})

test("An ansatz has 3 layers and reverse linear ties unless told otherwise", {
  stopifnot(identical(real_amplitudes(3)$to_qasm(), real_amplitudes(3, "reverse_linear", 3)$to_qasm()))
  stopifnot(length(real_amplitudes(3)$parameters) == 12, length(efficient_su2(3)$parameters) == 24)
})

test("An entanglement says which qubits a layer ties", {
  count_ties <- function(entanglement) {
    ansatz <- real_amplitudes(4, entanglement, 1)
    angles <- setNames(rep(0, 8), ansatz$parameters)
    ansatz$assign_parameters(angles)$count_ops()[["cx"]]
  }

  ties <- vapply(c("reverse_linear", "linear", "circular", "full"), count_ties, numeric(1))

  stopifnot(identical(unname(ties), c(3, 3, 4, 6)))
})

test("A cost becomes an ansatz of one layer unless told otherwise", {
  cost <- sparse_pauli_op(c(IZZ = 1, ZZI = 1))

  stopifnot(identical(qaoa_ansatz(cost)$parameters, c("beta_0", "gamma_0")))
  stopifnot(identical(qaoa_ansatz(cost, 2)$parameters, c("beta_0", "beta_1", "gamma_0", "gamma_1")))
})

test("Numbers are added and multiplied", {
  # a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
  numbers <- quantum_circuit(4)$x(0)$x(1)$x(3)

  stopifnot(has_probabilities(quantum_circuit(6)$compose(numbers)$compose(adder(2)), c("010111" = 1)))
  stopifnot(has_probabilities(quantum_circuit(9)$compose(numbers)$compose(multiplier(2)), c("001101011" = 1)))
})

test("A state is prepared, and one that a circuit left is prepared again", {
  state <- get_statevector(prepare_state(c(0.6, 0.8i)))

  stopifnot(is_near(get_statevector(prepare_state(state$amplitudes()))$amplitudes(), c(0.6, 0.8i)))
})

test("What cannot be part of a ready-made circuit is refused", {
  stopifnot(is_alqontrol_error(get_error(phase_estimation(1, make_bell_pair())), "invalid_input"))
  stopifnot(is_alqontrol_error(get_error(grover_oracle(c("0", "00"))), "invalid_input"))
  stopifnot(is_alqontrol_error(get_error(prepare_state(c(1, 1))), "invalid_input"))
  stopifnot(is_alqontrol_error(get_error(adder(10001)), "unsupported"))
  get_error(prepare_state(c("1", "0")), "`amplitudes` must be numbers")
})
