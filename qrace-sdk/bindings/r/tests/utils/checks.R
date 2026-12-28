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

# Runs a test, and says its name once it has passed.
test <- function(name, code) {
  force(code)
  cat("  ok:", name, "\n")
}

# Gives the error that a call stops with, whose message has a text in it.
get_error <- function(call, text = "") {
  error <- tryCatch({
    call
    NULL
  }, error = identity)
  if (is.null(error)) {
    stop("it did not stop with an error")
  }
  if (!grepl(text, conditionMessage(error), fixed = TRUE)) {
    stop("the message has no \"", text, "\": ", conditionMessage(error))
  }
  error
}

# Whether an error is one of the library's, of a kind.
is_alqontrol_error <- function(error, kind) {
  inherits(error, "alqontrol_error") && error$kind == kind
}

is_near <- function(numbers, expected) {
  length(numbers) == length(expected) && all(Mod(numbers - expected) <= 1e-9)
}
