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

test("A circuit has as many qubits and bits as it is given, and none if it is given no number", {
  circuit <- quantum_circuit(3, 2)
  empty <- quantum_circuit()

  stopifnot(
    identical(circuit$qregs, c(q = 3)),
    identical(circuit$cregs, c(c = 2)),
    circuit$num_qubits == 3,
    circuit$num_clbits == 2,
    empty$num_qubits + empty$num_clbits == 0,
    length(empty$qregs) == 0
  )
})

test("A circuit is read from a file, and one that is none is refused", {
  circuit <- quantum_circuit_from_qasm_file("../../../examples/bell.qasm")

  stopifnot(identical(circuit$count_ops(), make_bell_pair()$count_ops()))
  stopifnot(is_alqontrol_error(get_error(quantum_circuit_from_qasm_file("none.qasm")), "invalid_input"))
})

test("A mistake in a program is an error with where it is", {
  error <- get_error(quantum_circuit_from_qasm("qubit q;\n\n  \u00a4"), "unexpected character '\u00a4'")

  stopifnot(is_alqontrol_error(error, "invalid_input"), error$line == 3, error$column == 3)
})

test("What adds to a circuit gives it back, and shows nothing", {
  circuit <- quantum_circuit(2, 2)

  stopifnot(identical(circuit$h(0), circuit), !withVisible(circuit$h(0)$cx(0, 1))$visible)
  stopifnot(circuit$size() == 3)
})

test("Qubits are measured into as many bits, or not at all", {
  circuit <- quantum_circuit(3, 3)$measure(0:1, c(1, 0))$measure(2, 2)
  program <- circuit$to_qasm()

  get_error(circuit$measure(0:1, 0), "2 qubits cannot be measured into 1 bits")
  get_error(circuit$measure(c(0, 7), 0:1))

  stopifnot(identical(circuit$to_qasm(), program))
  stopifnot(endsWith(program, "c[1] = measure q[0];\nc[0] = measure q[1];\nc[2] = measure q[2];\n"))
})

test("No qubits are every qubit to a barrier and to a delay", {
  circuit <- quantum_circuit(2)$barrier()$barrier(NULL)$barrier(numeric())$barrier(0, 1)$barrier(0:1)
  circuit$delay(1, numeric(), "ns")$delay(2, 1, "us")$delay(3, NULL, "ms")

  barriers <- "q;\nbarrier;\nbarrier;\nbarrier;\nbarrier q[0], q[1];\nbarrier q[0], q[1];\n"
  expected <- paste0(barriers, "delay[1ns];\ndelay[2us] q[1];\ndelay[3ms];\n")
  stopifnot(endsWith(circuit$to_qasm(), expected))
})

test("A circuit lists what it does", {
  circuit <- quantum_circuit_from_qasm(paste(
    'include "stdgates.inc"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];',
    "c = measure q; d = measure q[0];",
    "if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }"
  ))

  instructions <- circuit$instructions()

  names <- vapply(instructions, function(instruction) instruction$name, "")
  stopifnot(identical(names, c("crx_o0", "measure", "measure", "measure", "if_else")))
  crx <- instructions[[1]]
  stopifnot(crx$params == 0.5, crx$qubits == c(1, 0), length(crx$clbits) == 0, is.null(crx$condition))
  stopifnot(instructions[[3]]$qubits == 1, instructions[[3]]$clbits == 1)
  branch <- instructions[[5]]
  stopifnot(branch$condition$clbits == c(0, 1), branch$condition$values == 2)
  stopifnot(branch$if_block[[1]]$name == "x", branch$else_block[[1]]$name == "h")
  inner <- branch$if_block[[2]]
  stopifnot(inner$condition$clbits == 2, inner$condition$values == 1, inner$if_block[[1]]$params == 2)
})

test("A circuit with a parameter lists nothing, and says so once", {
  circuit <- quantum_circuit_from_qasm("input float a; qubit q; U(a, 0, 0) q;")

  warned <- FALSE
  refusal <- withCallingHandlers(
    tryCatch(circuit$instructions(), alqontrol_error = identity),
    warning = function(warning) warned <<- TRUE
  )

  stopifnot(inherits(refusal, "alqontrol_error"), !warned)
})

test("A name in an angle is a new parameter of the circuit", {
  circuit <- quantum_circuit(1)$rx("2 * theta", 0)$u("theta", 0.5, "phi", 0)

  stopifnot(identical(circuit$parameters, c("theta", "phi")))
  stopifnot(grepl("rx(2 * theta) q[0];\nU(theta, 0.5, phi) q[0];", circuit$to_qasm(), fixed = TRUE))
  get_error(circuit$u("theta", Inf, 0, 0), "'Inf' is no angle")
})

test("A parameter is given a value in a new circuit, by a vector or by a list", {
  circuit <- quantum_circuit_from_qasm("input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;")

  assigned <- circuit$assign_parameters(c(phi = 0.5))

  stopifnot(identical(assigned$parameters, "theta"), identical(circuit$parameters, c("theta", "phi")))
  stopifnot(identical(circuit$assign_parameters(list(phi = 0.5))$to_qasm(), assigned$to_qasm()))
  get_error(circuit$assign_parameters(c(lam = 1)), "no input named 'lam'")
})

test("A copy is apart from its circuit, and another name for it is not", {
  circuit <- make_bell_pair()
  same <- circuit
  copy <- circuit$copy()
  program <- circuit$to_qasm()

  circuit$x(0)

  stopifnot(identical(copy$to_qasm(), program), identical(same$to_qasm(), paste0(program, "x q[0];\n")))
})

test("A circuit made of others leaves them as they are", {
  circuit <- quantum_circuit(3)$h(0)
  flip <- quantum_circuit(1)$x(0)

  composed <- circuit$compose(flip$control(), c(2, 0))$compose(flip, 1)

  stopifnot(endsWith(composed$to_qasm(), "h q[0];\ncx q[2], q[0];\nx q[1];\n"))
  stopifnot(circuit$compose(circuit)$size() == 2, circuit$size() == 1, flip$num_qubits == 1)
  stopifnot(flip$power(-2)$size() == 2, flip$inverse()$size() == 1)
})

test("A program is formatted, and one of OpenQASM 2 converted", {
  stopifnot(format_qasm("qubit   q;h    q;") == "qubit q;\nh q;\n")
  converted <- convert_qasm2("OPENQASM 2.0;\ninclude \"qelib1.inc\";")
  stopifnot(converted == "OPENQASM 3.0;\ninclude \"stdgates.inc\";")
})

test("A circuit that a session saved is refused in the next", {
  file <- tempfile()
  saveRDS(make_bell_pair(), file)

  circuit <- readRDS(file)

  get_error(circuit$size(), "is closed")
})
