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
source("utils/memory.R")

test("A Bell pair is measured alike, and a seed gives the same counts again", {
  circuit <- make_bell_pair()

  result <- simulate(circuit, shots = 1000)
  again <- simulate(circuit, shots = 1000, seed = result$seed)

  stopifnot(identical(names(result$counts), c("00", "11")), sum(result$counts) == 1000, result$shots == 1000)
  stopifnot(identical(again, result))
})

test("Without a seed, each run has one of its own, which R's own settles", {
  circuit <- make_bell_pair()

  set.seed(1)
  seeds <- c(simulate(circuit)$seed, simulate(circuit)$seed)
  set.seed(1)

  stopifnot(seeds[[1]] != seeds[[2]], simulate(circuit)$seed == seeds[[1]])
})

test("There are 1024 shots unless told otherwise, by the name of Qiskit or that of R", {
  circuit <- make_bell_pair()

  stopifnot(simulate(circuit)$shots == 1024, simulate(circuit, 10)$shots == 10, simulate(circuit, nsim = 5)$shots == 5)
})

test("The two names of the number of shots are not given together", {
  circuit <- make_bell_pair()

  get_error(simulate(circuit, nsim = 5, shots = 7), "give one of them")
  get_error(simulate(circuit, 5, shots = 5), "give one of them")
})

test("The largest seed a number of R holds is taken as it is", {
  stopifnot(simulate(make_bell_pair(), seed = 2^53)$seed == 2^53)
})

test("Noise is in what is counted", {
  circuit <- quantum_circuit(1, 1)$measure(0, 0)
  relaxation <- c(gate_seconds = 1, t1 = 1e-3, t2 = 1e-3)

  stopifnot(identical(simulate(circuit, 100, noise = noise_model(readout_0_as_1 = 1))$counts, c("1" = 100)))
  excited <- quantum_circuit(1, 1)$x(0)$measure(0, 0)
  relaxed <- simulate(excited, 100, noise = noise_model(relaxation = relaxation))
  stopifnot(identical(relaxed$counts, c("0" = 100)))
})

test("What a simulation refuses is an error that says why", {
  circuit <- quantum_circuit(2, 2)$t(0)$t(1)$measure(0:1, 0:1)

  get_error(simulate(circuit, shots = 0), "needs 1 shot or more")
  get_error(simulate(circuit, noise = noise_model(bit_flip = 2)), "from 0 to 1, and not 2")
  stopifnot(is_alqontrol_error(get_error(simulate(circuit, max_qubits = 1)), "unsupported"))
})

test("A state gives its amplitudes and probabilities", {
  state <- get_statevector(quantum_circuit(2)$x(0))

  stopifnot(
    state$num_qubits == 2,
    identical(state$amplitudes(), c(0i, 1 + 0i, 0i, 0i)),
    identical(state$amplitude(1), 1 + 0i),
    identical(state$probabilities(), c(0, 1, 0, 0)),
    identical(state$probabilities_dict(), c("01" = 1))
  )
  get_error(state$amplitude(4), "there is no amplitude 4: the state has 4")
})

test("A state goes on from a label and is measured", {
  bell <- statevector_from_label("+0")$evolve(quantum_circuit(2)$cx(1, 0))

  counts <- bell$sample_counts(1000, seed = 7)
  measured <- bell$measure(1, seed = 3)

  both <- strrep(measured$value, 2)
  stopifnot(
    identical(names(counts), c("00", "11")),
    sum(counts) == 1000,
    identical(bell$sample_counts(1000, seed = 7), counts),
    identical(names(measured$state$probabilities_dict()), both),
    identical(measured$state$measure()$value, both),
    length(bell$probabilities_dict()) == 2
  )
  get_error(statevector_from_label("0x"), "'0x' has 'x'")
})

test("A state of many qubits gives numbers, and refuses a name for each value", {
  state <- get_statevector(quantum_circuit(21)$x(20))

  stopifnot(length(state$probabilities()) == 2^21, state$amplitudes()[[2^20 + 1]] == 1)
  error <- get_error(state$probabilities_dict(), "for 20 qubits at most, and the state has 21: use probabilities()")
  stopifnot(is_alqontrol_error(error, "unsupported"))
})

test("What is closed is refused, and may be closed again", {
  circuit <- quantum_circuit(1)
  state <- get_statevector(circuit)
  observable <- sparse_pauli_op(c(Z = 1))
  noise <- noise_model()
  device <- make_row()

  for (object in list(circuit, state, observable, noise, device, state)) {
    close(object)
  }

  get_error(circuit$size(), "is closed")
  get_error(state$probabilities(), "is closed")
  get_error(state$amplitudes(), "is closed")
  get_error(observable$to_list(), "is closed")
  get_error(simulate(quantum_circuit(1), noise = noise), "is closed")
  get_error(device$qubits, "is closed")
})

test("An observable is asked of a state and of counts", {
  circuit <- quantum_circuit(2)$h(0)$cx(0, 1)
  observable <- sparse_pauli_op(c(ZZ = 1, XX = 0.5))

  stopifnot(observable$num_qubits == 2, identical(observable$to_list(), c(ZZ = 1, XX = 0.5)))
  stopifnot(is_near(get_statevector(circuit)$expectation_value(observable), 1.5))
  mean <- get_expectation_value_of_counts(c("00" = 60, "01" = 10, "11" = 30), sparse_pauli_op(c(ZZ = 1)))
  stopifnot(is_near(mean, 0.8))
})

test("A circuit of 500 qubits has an expectation value though no state", {
  circuit <- quantum_circuit(500)$h(0)
  for (qubit in 0:498) {
    circuit$cx(qubit, qubit + 1)
  }
  observable <- sparse_pauli_op(setNames(1, strrep("X", 500)))

  stopifnot(is_near(get_expectation_value(circuit, observable), 1))
  get_error(get_statevector(circuit))
})

test("Some gates and qubits have noise of their own", {
  circuit <- quantum_circuit(2)$x(0)$x(1)$cx(0, 1)$measure_all()
  flip <- local_noise(noise_model(bit_flip = 1), gate = "x", qubits = 0)
  pair <- local_noise(noise_model(depolarizing_pair = 1), qubits = c(1, 0))

  flipped <- simulate(circuit, 100, seed = 7, noise = noise_model(local = list(flip)))
  mixed <- simulate(circuit, 100, seed = 7, noise = noise_model(local = list(flip, pair)))

  stopifnot(identical(flipped$counts, c("10" = 100)), length(mixed$counts) == 4)
  get_error(noise_model(local = flip), "a list of what `local_noise` gives")
})

test("An observable is estimated on noisy qubits", {
  noise <- noise_model(phase_flip = 1)

  value <- estimate_expectation_value(quantum_circuit(1)$h(0), sparse_pauli_op(c(X = 1)), shots = 10, noise = noise)

  stopifnot(is_near(value, -1))
})

test("A gradient has a number a parameter, by its name", {
  # Its state is expected to measure cos(a) * cos(b) of ZZ.
  circuit <- quantum_circuit_from_qasm("input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];")
  energy <- sparse_pauli_op(c(ZZ = 2))

  gradient <- get_gradient(circuit, c(b = 0.3, a = 0.7), energy)

  stopifnot(identical(names(gradient), c("a", "b")))
  stopifnot(is_near(gradient, c(-2 * sin(0.7) * cos(0.3), -2 * cos(0.7) * sin(0.3))))
  get_error(get_gradient(circuit, c(a = 0.7), energy))
})

test("Processes that R forks simulate circuits at the same time", {
  # A state of 20 qubits is worked out by threads of the library's own, in this process first.
  circuit <- quantum_circuit(20)$h(0)
  for (qubit in 0:18) {
    circuit$cx(qubit, qubit + 1)$t(qubit)
  }
  circuit$measure_all()
  expected <- simulate(circuit, shots = 10, seed = 3)

  results <- parallel::mclapply(1:3, function(index) simulate(circuit, shots = 10, seed = 3), mc.cores = 3)

  for (result in results) {
    stopifnot(identical(result, expected))
  }
})

test("Memory does not grow with what is made and let go of", {
  make_many <- function() {
    for (index in 1:300) {
      circuit <- quantum_circuit(12)$h(0)$measure_all()
      simulate(circuit, shots = 1)
      circuit$copy()
      get_error(circuit$h(12))
    }
    invisible(gc())
  }
  make_many()
  before <- get_memory()

  make_many()

  stopifnot(get_memory() - before < 20000)
})

test("Qubits measured one by one, or in pairs, take no memory that waits for R", {
  num_qubits <- 1000
  circuit <- quantum_circuit(num_qubits, num_qubits)
  for (qubit in seq_len(num_qubits) - 1) {
    circuit$h(qubit)
  }
  before <- get_memory()

  for (qubit in seq_len(num_qubits) - 1) {
    circuit$measure(qubit, qubit)
  }
  for (qubit in seq(0, num_qubits - 2, by = 2)) {
    circuit$measure(c(qubit, qubit + 1), c(qubit, qubit + 1))
  }

  stopifnot(circuit$size() == 3 * num_qubits, get_memory() - before < 50000)
})
