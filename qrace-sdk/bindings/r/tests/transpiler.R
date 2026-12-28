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

test("A fitted circuit has the gates of the target only, on qubits it couples", {
  circuit <- quantum_circuit(3)$h(0)$cx(0, 1)$cx(0, 2)

  fitted <- transpile(circuit, make_row(), should_reset_qubits = FALSE)

  program <- fitted$circuit$to_qasm()
  stopifnot(all(names(fitted$circuit$count_ops()) %in% c("rx", "ry", "rz", "cz")))
  stopifnot(!grepl("cz \\$(0, \\$2|2, \\$0)", program))
  stopifnot(is_near(get_statevector(fitted$circuit)$probabilities()[c(1, 8)], c(0.5, 0.5)))
})

test("A circuit is fitted from the qubits it is told, and reset unless told otherwise", {
  fitted <- transpile(make_bell_pair(), make_row(), optimization_level = 0, initial_layout = c(2, 1))

  stopifnot(identical(fitted$initial_layout, c(2, 1)), fitted$circuit$count_ops()[["reset"]] == 2)
})

test("A circuit is fitted at level 2 unless told otherwise", {
  row <- target(12, lapply(0:10, function(qubit) c(qubit, qubit + 1)), c("rx", "ry", "rz", "cz"))
  # Far apart enough for each level to come to another circuit.
  circuit <- quantum_circuit(12)
  for (index in 1:20) {
    circuit$cx(index^2 %% 12, (11 * index + 1) %% 12)
  }
  fit <- function(...) transpile(circuit, row, ...)$circuit$to_qasm()

  stopifnot(identical(fit(), fit(optimization_level = 2)))
  stopifnot(fit() != fit(optimization_level = 1), fit() != fit(optimization_level = 3))
})

test("A target gives its qubits and couplings", {
  stopifnot(identical(make_row()$qubits, c(0, 1, 2)), identical(make_row()$coupling_map, list(c(0, 1), c(1, 2))))
})

test("What the library refuses of a device is an error", {
  stopifnot(is_alqontrol_error(get_error(target_from_device_config("{")), "invalid_input"))
  error <- get_error(transpile(make_bell_pair(), make_row(), initial_layout = c(0, 0)))
  stopifnot(is_alqontrol_error(error, "invalid_input"))
})

test("Shots are counted under the keys of a simulation", {
  counts <- get_counts_of_shots(make_bell_pair(), list("c[0]" = c(0, 1, 1), "c[1]" = c(0, 1, 0)))

  stopifnot(identical(counts, c("00" = 1, "01" = 1, "11" = 1)))
})

test("The columns of a data frame are the shots of its bits", {
  shots <- data.frame("c[0]" = c(0, 1, 1), "c[1]" = c(0, 1, 0), check.names = FALSE)

  stopifnot(identical(get_counts_of_shots(make_bell_pair(), shots), c("00" = 1, "01" = 1, "11" = 1)))
})

test("A value that is no bit is refused by the name of the bit", {
  get_error(get_counts_of_shots(make_bell_pair(), list("c[0]" = NaN, "c[1]" = 0)), "the bit 'c[0]' has the value NaN")
})
