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

read_dataset <- function(folder) {
  copy_dataset(qrace_tuner_dataset_read(folder))
}

print.tuner_dataset <- function(x, ...) {
  cat("<qrace.tuner dataset of ", paste(names(x$variables), collapse = ", "), ">\n", sep = "")
  invisible(x)
}

# Copies a dataset out of the library.
copy_dataset <- function(handle) {
  axes <- copy_all(qrace_tuner_dataset_get_axis_count(handle), function(index) {
    qrace_tuner_dataset_get_axis(handle, index)
  })
  axes <- lapply(axes, function(axis) list(values = axis$values, attributes = axis$attributes))
  variables <- copy_all(qrace_tuner_dataset_get_variable_count(handle), function(index) {
    qrace_tuner_dataset_get_variable(handle, index)
  })
  dataset <- list(
    axes = axes,
    variables = lapply(variables, copy_variable, axes = axes),
    attributes = qrace_tuner_dataset_get_attributes(handle)
  )
  structure(dataset, class = "tuner_dataset")
}

copy_variable <- function(variable, axes) {
  names <- as.character(unlist(variable$axes))
  values <- variable$real
  if (length(variable$imaginary) > 0) {
    values <- complex(real = variable$real, imaginary = variable$imaginary)
  }
  shape <- vapply(names, function(name) length(axes[[name]]$values), integer(1), USE.NAMES = FALSE)
  if (length(shape) > 1) {
    # The library has the last axis vary fastest, and R the first.
    values <- aperm(array(values, rev(shape)))
  }
  list(axes = names, values = values, attributes = variable$attributes)
}

# What `get` gives for each index from 0, by its name.
copy_all <- function(count, get) {
  items <- lapply(seq_len(count) - 1, get)
  names(items) <- vapply(items, function(item) item$name, character(1))
  items
}
