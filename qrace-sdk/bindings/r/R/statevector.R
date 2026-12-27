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

# The most qubits a state may have to be given as a name for each value: about a million.
MAX_LISTED_QUBITS <- 20

statevector_fields <- list(
  num_qubits = function(self) alq_statevector_num_qubits(self[["handle"]])
)

statevector_methods <- list(
  # The generated layer would make a list of each amplitude.
  amplitudes = function(self) .Call(C_copy_amplitudes, self[["handle"]]),
  amplitude = function(self, index) {
    amplitude <- alq_statevector_get_amplitude(self[["handle"]], index)
    complex(real = amplitude$re, imaginary = amplitude$im)
  },
  probabilities = function(self) alq_statevector_get_probabilities(self[["handle"]]),
  probabilities_dict = function(self) {
    num_qubits <- self$num_qubits
    if (num_qubits > MAX_LISTED_QUBITS) {
      message <- paste0(
        "unsupported: probabilities_dict() is for ", MAX_LISTED_QUBITS, " qubits at most, and the state has ",
        num_qubits, ": use probabilities()"
      )
      stop(alqontrol_error("unsupported", message))
    }
    probabilities <- self$probabilities()
    is_likely <- probabilities > 0
    likely <- probabilities[is_likely]
    names(likely) <- write_keys(which(is_likely) - 1, num_qubits)
    likely
  },
  expectation_value = function(self, observable) {
    observable <- get_handle(observable, "sparse_pauli_op", "observable")
    alq_statevector_expectation_value(self[["handle"]], observable)
  }
)

get_statevector <- function(circuit) {
  handle <- alq_get_statevector(get_handle(circuit, "quantum_circuit", "circuit"))
  new_object("statevector", handle, statevector_fields, statevector_methods)
}

# Writes values of the qubits as keys of counts, qubit 0 last. That of no qubits is `0`.
write_keys <- function(values, num_qubits) {
  places <- seq(max(num_qubits, 1) - 1, 0)
  digits <- lapply(places, function(place) values %/% 2^place %% 2)
  do.call(paste0, digits)
}
