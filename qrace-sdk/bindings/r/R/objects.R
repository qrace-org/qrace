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

# Makes an object around a handle of the library. After `$` it has fields, each a function of the object that gives
# the value, and methods, each a function whose first argument is the object. It is not copied when it is assigned.
new_object <- function(type, handle, fields, methods) {
  object <- new.env(parent = emptyenv())
  object$type <- type
  object$handle <- handle
  object$fields <- fields
  object$methods <- methods
  structure(object, class = c(paste0("alqontrol_", type), "alqontrol_object"))
}

`$.alqontrol_object` <- function(x, name) {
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

`$<-.alqontrol_object` <- function(x, name, value) {
  stop("`", name, "` of a ", get_type_name(x[["type"]]), " cannot be set", call. = FALSE)
}

names.alqontrol_object <- function(x) {
  c(names(x[["fields"]]), names(x[["methods"]]))
}

# What an editor offers after `$`.
.DollarNames.alqontrol_object <- function(x, pattern = "") {
  grep(pattern, names(x), value = TRUE)
}

print.alqontrol_object <- function(x, ...) {
  cat("<alqontrol ", get_type_name(x[["type"]]), ">\n", sep = "")
  invisible(x)
}

# Frees what an object holds, which R would do some time after nothing uses it.
close.alqontrol_object <- function(con, ...) {
  free <- switch(
    con[["type"]],
    backend = alq_backend_free,
    job = alq_job_free,
    noise_model = alq_noise_model_free,
    provider = alq_provider_free,
    quantum_circuit = alq_quantum_circuit_free,
    sparse_pauli_op = alq_sparse_pauli_op_free,
    statevector = alq_statevector_free,
    target = alq_target_free
  )
  invisible(free(con[["handle"]]))
}

# The handle of an object, if it is of the type that a function takes.
get_handle <- function(object, type, argument) {
  if (!inherits(object, paste0("alqontrol_", type))) {
    stop("`", argument, "` must be a ", get_type_name(type), " of alqontrol, not ", class(object)[[1]], call. = FALSE)
  }
  object[["handle"]]
}

get_type_name <- function(type) {
  gsub("_", " ", type, fixed = TRUE)
}
