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

observable_fields <- list(
  num_qubits = function(self) qrace_sparse_pauli_op_num_qubits(self[["handle"]])
)

observable_methods <- list(
  to_list = function(self) {
    handle <- self[["handle"]]
    count <- qrace_sparse_pauli_op_get_term_count(handle)
    terms <- read_each(count, function(index) qrace_sparse_pauli_op_get_term(handle, index))
    coefficients <- vapply(terms, function(term) term$coefficient, numeric(1))
    names(coefficients) <- vapply(terms, function(term) term$label, character(1))
    coefficients
  }
)

sparse_pauli_op <- function(terms) {
  terms <- split_values(terms, "terms", is_unique = FALSE)
  handle <- qrace_sparse_pauli_op_from_list(terms$names, terms$values)
  new_object("sparse_pauli_op", handle, observable_fields, observable_methods)
}
