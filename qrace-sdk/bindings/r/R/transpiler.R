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

target_fields <- list(
  qubits = function(self) qrace_target_get_qubits(self[["handle"]]),
  coupling_map = function(self) {
    handle <- self[["handle"]]
    couplings <- read_each(
      qrace_target_get_coupling_count(handle),
      function(index) qrace_target_get_coupling(handle, index)
    )
    lapply(couplings, function(coupling) c(coupling$qubit1, coupling$qubit2))
  }
)

target <- function(num_qubits, coupling_map, basis_gates) {
  if (!is.list(coupling_map) || any(lengths(coupling_map) != 2)) {
    stop("`coupling_map` must be a list of pairs of qubits, as list(c(0, 1), c(1, 2))", call. = FALSE)
  }
  couplings <- lapply(coupling_map, function(pair) {
    refuse_class(pair, "coupling_map")
    QraceCoupling(pair[[1]], pair[[2]])
  })
  new_target(qrace_target_new(num_qubits, couplings, basis_gates))
}

target_from_device_config <- function(text) {
  new_target(qrace_target_from_device_config(text))
}

transpile <- function(circuit, target, optimization_level = 2, initial_layout = NULL, should_reset_qubits = TRUE) {
  circuit <- get_handle(circuit, "quantum_circuit", "circuit")
  target <- get_handle(target, "target", "target")
  options <- qrace_transpile_options_new()
  qrace_transpile_options_set_optimization_level(options, optimization_level)
  if (!is.null(initial_layout)) {
    qrace_transpile_options_set_initial_layout(options, initial_layout)
  }
  qrace_transpile_options_set_should_reset_qubits(options, should_reset_qubits)
  fitted <- qrace_transpile(circuit, target, options)
  list(
    circuit = new_circuit(qrace_fitted_circuit_get_circuit(fitted)),
    initial_layout = qrace_fitted_circuit_get_initial_layout(fitted),
    final_layout = qrace_fitted_circuit_get_final_layout(fitted)
  )
}

new_target <- function(handle) {
  new_object("target", handle, target_fields, list())
}
