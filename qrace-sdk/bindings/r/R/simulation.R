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

noise_model <- function(
  bit_flip = 0,
  phase_flip = 0,
  depolarizing = 0,
  depolarizing_two_qubit = 0,
  depolarizing_pair = 0,
  readout_0_as_1 = 0,
  readout_1_as_0 = 0,
  relaxation = NULL,
  local = list()
) {
  handle <- qrace_noise_model_new()
  qrace_noise_model_set_bit_flip(handle, bit_flip)
  qrace_noise_model_set_phase_flip(handle, phase_flip)
  qrace_noise_model_set_depolarizing(handle, depolarizing)
  qrace_noise_model_set_depolarizing_two_qubit(handle, depolarizing_two_qubit)
  qrace_noise_model_set_depolarizing_pair(handle, depolarizing_pair)
  qrace_noise_model_set_readout_0_as_1(handle, readout_0_as_1)
  qrace_noise_model_set_readout_1_as_0(handle, readout_1_as_0)
  if (!is.null(relaxation)) {
    set_relaxation(handle, relaxation)
  }
  for (part in local) {
    if (!inherits(part, "qrace_local_noise")) {
      stop("`local` must be a list of what `local_noise` gives", call. = FALSE)
    }
    qrace_noise_model_add_local(handle, part$gate, part$qubits, part$noise)
  }
  new_object("noise_model", handle, list(), list())
}

local_noise <- function(noise, gate = NULL, qubits = integer()) {
  part <- list(noise = get_handle(noise, "noise_model", "noise"), gate = gate, qubits = qubits)
  structure(part, class = "qrace_local_noise")
}

simulate.qrace_quantum_circuit <- function(
  object,
  nsim = 1024,
  seed = NULL,
  ...,
  shots = nsim,
  max_qubits = NULL,
  noise = NULL
) {
  refuse_more(...)
  if (!missing(nsim) && !missing(shots)) {
    stop("`nsim` and `shots` are names of the same number: give one of them", call. = FALSE)
  }
  options <- write_simulation_options(shots, seed, max_qubits, noise)
  result <- qrace_simulate(object[["handle"]], options)
  read <- list(
    counts = read_counts(qrace_simulation_result_get_counts(result)),
    shots = qrace_simulation_result_get_shots(result),
    seed = qrace_simulation_result_get_seed(result)
  )
  structure(read, class = "qrace_simulation_result")
}

print.qrace_simulation_result <- function(x, ...) {
  cat("<qrace simulation result: ", x$shots, " shots, seed ", format(x$seed, digits = 16), ">\n", sep = "")
  print(x$counts, ...)
  invisible(x)
}

get_expectation_value <- function(circuit, observable) {
  circuit <- get_handle(circuit, "quantum_circuit", "circuit")
  qrace_get_expectation_value(circuit, get_handle(observable, "sparse_pauli_op", "observable"))
}

estimate_expectation_value <- function(
  circuit,
  observable,
  shots = 1024,
  seed = NULL,
  max_qubits = NULL,
  noise = NULL
) {
  circuit <- get_handle(circuit, "quantum_circuit", "circuit")
  observable <- get_handle(observable, "sparse_pauli_op", "observable")
  qrace_estimate_expectation_value(
    circuit,
    observable,
    write_simulation_options(shots, seed, max_qubits, noise)
  )
}

get_gradient <- function(circuit, values, observable) {
  handle <- get_handle(circuit, "quantum_circuit", "circuit")
  observable <- get_handle(observable, "sparse_pauli_op", "observable")
  values <- split_values(values, "values")
  gradient <- qrace_gradient_get_values(qrace_get_gradient(handle, values$names, values$values, observable))
  names(gradient) <- circuit$parameters
  gradient
}

# Copies what is asked of a simulation into the library.
write_simulation_options <- function(shots, seed, max_qubits, noise) {
  options <- qrace_simulation_options_new()
  qrace_simulation_options_set_shots(options, shots)
  qrace_simulation_options_set_seed(options, if (is.null(seed)) draw_seed() else seed)
  if (!is.null(max_qubits)) {
    qrace_simulation_options_set_max_qubits(options, max_qubits)
  }
  if (!is.null(noise)) {
    qrace_simulation_options_set_noise(options, get_handle(noise, "noise_model", "noise"))
  }
  options
}

# Tells a noise model how a qubit loses its state as time passes.
set_relaxation <- function(noise, relaxation) {
  times <- split_values(relaxation, "relaxation")
  if (!setequal(times$names, c("t1", "t2", "gate_seconds"))) {
    stop("`relaxation` must have a `t1`, a `t2` and a `gate_seconds`, and nothing else", call. = FALSE)
  }
  relaxation <- as.list(relaxation)
  qrace_noise_model_set_relaxation(noise, relaxation$t1, relaxation$t2, relaxation$gate_seconds)
}

# Draws a seed from R's own random numbers, so that `set.seed` settles it. One of the library's own may be too large
# for a number of R to be exact.
draw_seed <- function() {
  floor(runif(1) * 2^32)
}
