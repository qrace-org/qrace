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

TOKEN <- '"([^"\\\\]|\\\\.)*"|-?[0-9][-+.0-9eE]*|true|false|null|[][{}:,]'

# Reads a file of JSON. An object is a list with names, an array a list without, and null is NULL.
read_json <- function(file) {
  text <- paste(readLines(file, encoding = "UTF-8"), collapse = "\n")
  tokens <- regmatches(text, gregexpr(TOKEN, text))[[1]]
  is_text <- startsWith(tokens, "\"")
  # The escapes of these files are those of R too.
  texts <- vapply(parse(text = tokens[is_text], keep.source = FALSE), identity, character(1))
  contents <- as.list(tokens)
  contents[is_text] <- texts

  place <- 1
  read_value <- function() {
    token <- tokens[[place]]
    content <- contents[[place]]
    place <<- place + 1
    if (startsWith(token, "\"")) {
      return(content)
    }
    switch(token, "{" = read_object(), "[" = read_array(), true = TRUE, false = FALSE, null = NULL, as.numeric(token))
  }
  read_object <- function() {
    object <- structure(list(), names = character())
    while (tokens[[place]] != "}") {
      name <- contents[[place]]
      place <<- place + 2
      object[name] <- list(read_value())
      skip_comma()
    }
    place <<- place + 1
    object
  }
  read_array <- function() {
    array <- list()
    while (tokens[[place]] != "]") {
      array[length(array) + 1] <- list(read_value())
      skip_comma()
    }
    place <<- place + 1
    array
  }
  skip_comma <- function() {
    if (tokens[[place]] == ",") {
      place <<- place + 1
    }
  }
  read_value()
}

# Says where a value differs from what was expected, or gives NULL if it does not. The last digits of a number may
# differ, as they do between processors.
find_difference <- function(expected, actual, place = "it") {
  if (is.list(expected) && is.list(actual)) {
    if (!setequal(names(expected), names(actual)) || length(expected) != length(actual)) {
      return(paste(place, "has", length(actual), toString(names(actual)), "and not", length(expected),
                   toString(names(expected))))
    }
    keys <- if (is.null(names(expected))) seq_along(expected) else names(expected)
    for (key in keys) {
      difference <- find_difference(expected[[key]], actual[[key]], paste0(place, "$", key))
      if (!is.null(difference)) {
        return(difference)
      }
    }
    return(NULL)
  }
  is_same <- if (is.numeric(expected) && is.numeric(actual)) is_near(actual, expected) else identical(expected, actual)
  if (!is_same) paste(place, "is", format(actual), "and not", format(expected))
}
