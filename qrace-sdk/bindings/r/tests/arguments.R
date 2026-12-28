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

# An argument that cannot be right is refused by its name, and changes nothing.

library(alqontrol)
source("utils/checks.R")
source("utils/circuits.R")

test("A number below 0 is refused", {
  circuit <- quantum_circuit(2, 2)
  state <- get_statevector(quantum_circuit(1))

  get_error(quantum_circuit(-1), "`num_qubits`")
  get_error(quantum_circuit(1, -1), "`num_clbits`")
  get_error(circuit$h(-1), "`qubits`")
  get_error(circuit$cx(0, -1), "`qubits`")
  get_error(circuit$measure(-1, 0), "`qubit`")
  get_error(circuit$measure(0:1, c(0, -1)), "`clbit`")
  get_error(circuit$reset(-1), "`qubit`")
  get_error(circuit$barrier(0, -1), "`qubits`")
  get_error(circuit$compose(circuit, -1), "`qubits`")
  get_error(circuit$control(-1), "`num_ctrl_qubits`")
  get_error(circuit$add_quantum_register(-1, "a"), "`size`")
  get_error(simulate(circuit, shots = -1), "`shots`")
  get_error(simulate(circuit, seed = -1), "`seed`")
  get_error(simulate(circuit, max_qubits = -1), "`max_qubits`")
  get_error(state$amplitude(-1), "`index`")
  get_error(target(2, list(c(0, -1)), "cz"), "`qubit2`")
  get_error(transpile(circuit, make_row(), initial_layout = c(0, -1)), "`qubits`")
  get_error(real_amplitudes(2, reps = -1), "`reps`")
  get_error(draw_histogram_svg(c("0" = -1)), "`values`")
  stopifnot(circuit$size() == 0)
})

test("What is no whole number is no qubit", {
  circuit <- quantum_circuit(2, 2)

  for (qubit in list(0.5, "1", TRUE, NA, NaN, Inf, NULL, NA_real_)) {
    get_error(circuit$h(qubit))
    get_error(circuit$measure(qubit, 0))
  }
  get_error(circuit$rz(0, 0.5), "`qubits`")
  get_error(circuit$h(factor(1)))
  stopifnot(circuit$size() == 0)
})

test("Each argument of a gate is one number", {
  circuit <- quantum_circuit(2, 2)

  get_error(circuit$cx(c(0, 1), NULL), "`control` must be one number")
  get_error(circuit$cx(0, NULL), "`target` must be one number")
  get_error(circuit$cx(TRUE, 0), "`control`")
  get_error(circuit$h(c(0, 1)), "`qubit`")
  get_error(circuit$cp(0.5, numeric(), c(0, 1)), "`control`")
  get_error(circuit$u(c(1, 2), numeric(), 3, 0), "`theta`")
  get_error(circuit$cu(1:4, numeric(), numeric(), numeric(), 0, 1), "`theta`")
  get_error(circuit$cu(1, 2, 3, NULL, 0, 1), "`gamma`")
  get_error(circuit$swap(0, 0:1), "`qubit2`")
  get_error(circuit$ccx(0:2, NULL, NULL), "`control1`")
  get_error(circuit$cswap(0, 1:2, NULL), "`target1`")
  get_error(circuit$barrier(TRUE, 0), "`qubits` must be numbers")
  get_error(circuit$barrier(factor("1"), 0), "`qubits` must be numbers")
  get_error(circuit$barrier(0, NULL), "`qubits` must be numbers")
  stopifnot(circuit$size() == 0)
})

test("What R keeps as a number and is none is not taken for one", {
  circuit <- quantum_circuit_from_qasm("input float a; input float b; qubit q; rx(a) q; rx(b) q;")
  observable <- sparse_pauli_op(c(Z = 1))

  # The package bit64 keeps a whole number in the bits of a double.
  integer64 <- structure(5e-324, class = "integer64")

  for (value in list(factor("3.14"), TRUE, "3.14", as.Date("2026-01-01"), integer64, NA, NULL, list(1))) {
    get_error(circuit$assign_parameters(list(a = value, b = 1)), "each of `values` must be one number")
    get_error(sparse_pauli_op(list(Z = value, X = 1)), "each of `terms` must be one number")
    get_error(get_expectation_value_of_counts(list("0" = value, "1" = 3), observable), "each of `counts`")
    get_error(noise_model(relaxation = list(t1 = value, t2 = 1, gate_seconds = 1)), "each of `relaxation`")
    if (!is.character(value)) {
      get_error(quantum_circuit(1)$rx(value, 0), "`theta` must be one number")
    }
  }
  get_error(circuit$assign_parameters(c(a = as.Date("2026-01-01"))), "each of `values`")
  get_error(circuit$assign_parameters(c(a = TRUE)), "each of `values`")
  get_error(prepare_state(as.Date(c(0, 1))), "`amplitudes` must be numbers")
})

test("A number with a class is refused, alone and in a vector", {
  circuit <- quantum_circuit(2, 2)
  basis_gates <- c("rx", "rz", "cz")

  for (values in list(as.Date(c(0, 1)), as.difftime(c(0, 1), units = "secs"), structure(c(0, 1), class = "other"))) {
    value <- values[2]
    class(value) <- class(values)
    get_error(circuit$measure(value, 0), "`qubit` must be a number with no class")
    get_error(circuit$measure(0, value), "`clbit` must be a number with no class")
    get_error(circuit$reset(value), "`qubit`")
    get_error(circuit$delay(1, value, "ns"), "`qubits`")
    get_error(circuit$delay(value, 0, "ns"), "`duration`")
    get_error(circuit$append("rx", value, 0), "`params`")
    get_error(circuit$draw(fold = value), "`fold`")
    get_error(simulate(circuit, shots = value), "`shots`")
    get_error(simulate(circuit, seed = value), "`seed`")
    get_error(noise_model(bit_flip = value), "with no class")
    get_error(qft(value), "`num_qubits`")

    get_error(circuit$measure(values, 0:1), "`qubits` must be numbers with no class")
    get_error(circuit$measure(0:1, values), "`clbits` must be numbers with no class")
    get_error(circuit$barrier(values), "`qubits`")
    get_error(target(3, list(values, c(1, 2)), basis_gates), "`coupling_map` must be numbers with no class")
    get_error(transpile(circuit, make_row(), initial_layout = values), "with no class")
    get_error(prepare_state(values), "`amplitudes`")
    get_error(get_counts_of_shots(circuit, list("c[0]" = values, "c[1]" = 0:1)), "`measured` must be numbers")
    get_error(get_counts_of_shots(circuit, setNames(values, c("c[0]", "c[1]"))), "`measured`")
  }
  get_error(circuit$measure(as.Date("1970-01-02"), 0), "`qubit` must be a number with no class")
  get_error(prepare_state(structure(c(1i, 0i), class = "other")), "`amplitudes` must be numbers with no class")
  stopifnot(circuit$size() == 0)
})

test("An angle beside a text is a number still", {
  circuit <- quantum_circuit(1)

  for (value in list(NA_real_, TRUE, factor("a"), as.Date("2026-01-01"), NULL, c(1, 2))) {
    get_error(circuit$u("theta", value, 0, 0), "`phi` must be one number or one text")
    get_error(circuit$append("U", list("theta", value, 0), 0), "`params` must be one number or one text")
  }
  get_error(circuit$rx(NA, 0), "`theta`")
  get_error(circuit$draw("svg", scale = "2"), "`scale`")
  stopifnot(circuit$size() == 0)
})

test("A number the library has no room for is refused, and not cut", {
  circuit <- quantum_circuit(1)

  get_error(circuit$draw(fold = 2^32), "`fold`")
  get_error(circuit$power(-2^31 - 1), "`exponent`")
  get_error(simulate(circuit, seed = 2^54), "`seed`")
  get_error(transpile(circuit, make_row(), optimization_level = 256), "`level`")
  stopifnot(is_alqontrol_error(get_error(transpile(circuit, make_row(), optimization_level = 4)), "invalid_input"))
})

test("A name that is not known is refused", {
  circuit <- make_bell_pair()

  get_error(circuit$hh(0), "a quantum circuit has no `hh`")
  get_error(circuit$num_qubits <- 3, "`num_qubits` of a quantum circuit cannot be set")
  get_error(circuit$draw("png"), "`output` must be")
  get_error(circuit$draw("text", scale = 2), "`scale` and `theme` are for")
  get_error(circuit$draw("svg", theme = "blue"), "\"blue\"")
  get_error(real_amplitudes(2, "ring"), "\"ring\"")
  get_error(simulate(circuit, shot = 5), "`shot`")
  get_error(simulate(circuit, 5, 1, 2))
  get_error(noise_model(bitflip = 0.1), "bitflip")
  get_error(noise_model(relaxation = c(t1 = 1, t2 = 1)), "`gate_seconds`")
})

test("An object of another type is refused", {
  circuit <- quantum_circuit(1)
  observable <- sparse_pauli_op(c(Z = 1))

  get_error(circuit$compose(observable), "`other` must be a quantum circuit of alqontrol, not alqontrol_sparse")
  get_error(get_statevector("circuit"), "`circuit` must be a quantum circuit")
  get_error(get_expectation_value(circuit, circuit), "`observable` must be a sparse pauli op")
  get_error(simulate(circuit, noise = list(bit_flip = 1)), "`noise` must be a noise model")
})

test("Values have a name each, and one of their own", {
  circuit <- quantum_circuit_from_qasm("input float a; qubit q; rx(a) q;")

  get_error(circuit$assign_parameters(0.5), "`values` must have a name")
  get_error(circuit$assign_parameters(c(a = 1, a = 2)), "have the name \"a\"")
  get_error(circuit$assign_parameters(list(a = c(1, 2))), "each of `values` must be one number")
  get_error(draw_histogram_svg(c(1, 2)), "`counts` must have a name")
  get_error(sparse_pauli_op(c(1, 2)), "`terms` must have a name")
  get_error(get_counts_of_shots(make_bell_pair(), list(c(0, 1))), "`measured` must have the name of a bit")
})

test("A pair that is none is refused", {
  get_error(target(3, list(c(0, 1, 2)), "cz"), "`coupling_map` must be a list of pairs")
  get_error(target(2, c(0, 1), "cz"), "`coupling_map` must be a list of pairs")
})
