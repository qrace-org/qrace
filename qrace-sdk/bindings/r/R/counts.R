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

get_counts_of_shots <- function(circuit, measured) {
  circuit <- get_handle(circuit, "quantum_circuit", "circuit")
  names <- names(measured)
  if (length(measured) > 0 && (is.null(names) || anyDuplicated(names) > 0)) {
    stop("each of `measured` must have the name of a bit of its own", call. = FALSE)
  }
  # A list may have a class, as a data frame has, but the numbers in it may not.
  for (values in if (is.list(measured)) measured else list(measured)) {
    refuse_class(values, "measured")
  }
  bits <- qrace_measured_bits_new()
  for (name in names) {
    qrace_measured_bits_set(bits, name, measured[[name]])
  }
  read_counts(qrace_get_counts_of_shots(circuit, bits))
}

get_expectation_value_of_counts <- function(counts, observable) {
  observable <- get_handle(observable, "sparse_pauli_op", "observable")
  qrace_get_expectation_value_of_counts(write_counts(counts), observable)
}

# Copies counts out of the library, as a vector of numbers with their keys as names.
read_counts <- function(handle) {
  entries <- read_each(qrace_counts_get_count(handle), function(index) qrace_counts_get(handle, index))
  counts <- vapply(entries, function(entry) entry$count, numeric(1))
  names(counts) <- vapply(entries, function(entry) entry$key, character(1))
  counts
}

# Copies counts into the library.
write_counts <- function(counts) {
  counts <- split_values(counts, "counts")
  qrace_counts_from_list(counts$names, counts$values)
}
