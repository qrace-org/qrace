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

# Whether a value is a vector of numbers, and not a factor, a date or another object that R keeps as numbers.
is_plain <- function(value) {
  is.numeric(value) && !is.object(value)
}

# Stops if a vector has a class, as dates have. R may drop it where a value is taken out, and the layer not see it.
refuse_class <- function(values, argument) {
  if (is.object(values)) {
    stop("`", argument, "` must be numbers with no class", call. = FALSE)
  }
}

# Joins arguments that are one number each into a vector. `c` would take a vector for two of them, and `TRUE` for 1.
join <- function(...) {
  values <- list(...)
  for (place in seq_along(values)) {
    if (!is_plain(values[[place]]) || length(values[[place]]) != 1) {
      stop("`", deparse(substitute(list(...))[[place + 1]]), "` must be one number", call. = FALSE)
    }
  }
  as.numeric(unlist(values))
}

# The names and the numbers of a named vector, a table, or a list of numbers. No two may have one name, unless told so.
split_values <- function(values, argument, is_unique = TRUE) {
  names <- names(values)
  is_right <- if (is.list(values)) {
    all(lengths(values) == 1) && all(vapply(values, is_plain, logical(1)))
  } else {
    is.null(values) || is.table(values) || is_plain(values)
  }
  if (!is_right) {
    stop("each of `", argument, "` must be one number", call. = FALSE)
  }
  if (length(values) > 0 && (is.null(names) || anyNA(names))) {
    stop("each of `", argument, "` must have a name", call. = FALSE)
  }
  if (is_unique && anyDuplicated(names) > 0) {
    stop("two of `", argument, "` have the name \"", names[[anyDuplicated(names)]], "\"", call. = FALSE)
  }
  list(names = as.character(names), values = as.numeric(unlist(values)))
}

# Gives each value of `count` that `get` has at its index, from 0, and makes a list of them.
read_each <- function(count, get) {
  lapply(seq_len(count) - 1, get)
}

# Stops if a method of S3 was given an argument it has none of, which `...` would hide.
refuse_more <- function(...) {
  if (...length() > 0) {
    names <- ...names()
    stop("there is no argument ", if (length(names) > 0) paste0("`", names[[1]], "`") else "for ..1", call. = FALSE)
  }
}
