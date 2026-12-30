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

# Makes an object around a handle of the library. After `$` it has fields, each a function of the object that gives
# the value, and methods, each a function whose first argument is the object. It is not copied when it is assigned.
new_object <- function(type, handle, fields, methods) {
  object <- new.env(parent = emptyenv())
  object$type <- type
  object$handle <- handle
  object$fields <- fields
  object$methods <- methods
  structure(object, class = c(paste0("qrace_", type), "qrace_object"))
}

`$.qrace_object` <- function(x, name) {
  field <- x[["fields"]][[name]]
  if (!is.null(field)) {
    return(field(x))
  }
  method <- x[["methods"]][[name]]
  if (is.null(method)) {
    stop("a ", get_type_name(x[["type"]]), " has no `", name, "`", call. = FALSE)
  }
  function(...) method(x, ...)
}

`$<-.qrace_object` <- function(x, name, value) {
  stop("`", name, "` of a ", get_type_name(x[["type"]]), " cannot be set", call. = FALSE)
}

names.qrace_object <- function(x) {
  c(names(x[["fields"]]), names(x[["methods"]]))
}

# What an editor offers after `$`.
.DollarNames.qrace_object <- function(x, pattern = "") {
  grep(pattern, names(x), value = TRUE)
}

print.qrace_object <- function(x, ...) {
  cat("<qrace ", get_type_name(x[["type"]]), ">\n", sep = "")
  invisible(x)
}

# Frees what an object holds, which R would do some time after nothing uses it.
close.qrace_object <- function(con, ...) {
  if (con[["type"]] == "measurement") {
    stop("a measurement is closed with the data of its job", call. = FALSE)
  }
  free <- switch(
    con[["type"]],
    backend = qrace_backend_free,
    job = qrace_job_free,
    job_data = qrace_job_data_free,
    job_result = qrace_job_result_free,
    noise_model = qrace_noise_model_free,
    provider = qrace_provider_free,
    quantum_circuit = qrace_quantum_circuit_free,
    sparse_pauli_op = qrace_sparse_pauli_op_free,
    statevector = qrace_statevector_free,
    target = qrace_target_free
  )
  invisible(free(con[["handle"]]))
}

# The handle of an object, if it is of the type that a function takes.
get_handle <- function(object, type, argument) {
  if (!inherits(object, paste0("qrace_", type))) {
    stop("`", argument, "` must be a ", get_type_name(type), " of qrace, not ", class(object)[[1]], call. = FALSE)
  }
  object[["handle"]]
}

get_type_name <- function(type) {
  gsub("_", " ", type, fixed = TRUE)
}
