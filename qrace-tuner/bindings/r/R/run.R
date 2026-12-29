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

analyse <- function(node, folder, element) {
  copy_fits(qrace_tuner_analyse(node, qrace_tuner_dataset_read(folder), element))
}

print.tuner_run <- function(x, ...) {
  cat("<qrace.tuner run of ", x$node, ">\n", sep = "")
  for (element in names(x$fits)) {
    for (name in names(x$fits[[element]])) {
      cat("  ", element, ": ", name, " = ", format(x$fits[[element]][[name]]$value, digits = 7), "\n", sep = "")
    }
  }
  for (element in names(x$failures)) {
    cat("  ", element, ": ", conditionMessage(x$failures[[element]]), "\n", sep = "")
  }
  invisible(x)
}

# Copies a run out of the library.
copy_run <- function(handle) {
  fits <- list()
  failures <- list()
  for (index in seq_len(qrace_tuner_run_get_count(handle)) - 1) {
    outcome <- qrace_tuner_run_get(handle, index)
    if (outcome$status == "ok") {
      fits[[outcome$element]] <- copy_fits(qrace_tuner_run_get_fits(handle, index))
    } else {
      failures[[outcome$element]] <- tuner_error(outcome$status, outcome$message)
    }
  }
  run <- list(
    node = qrace_tuner_run_get_node(handle),
    dataset = copy_dataset(qrace_tuner_run_get_dataset(handle)),
    fits = fits,
    failures = failures
  )
  structure(run, class = "tuner_run")
}

copy_fits <- function(handle) {
  fits <- copy_all(qrace_tuner_fits_get_count(handle), function(index) qrace_tuner_fits_get(handle, index))
  lapply(fits, function(fit) list(value = fit$value, error = if (fit$has_error) fit$error))
}
