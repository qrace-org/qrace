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

# The condition that the package stops with where the library refused what it was asked.
alqontrol_error <- function(kind, message, line = NULL, column = NULL) {
  condition <- list(message = message, call = NULL, kind = kind, line = line, column = column)
  structure(condition, class = c("alqontrol_error", "error", "condition"))
}

# Makes the condition of a call to the library that failed. The C ABI of alqontrol gives no detail.
library_failure <- function(status, message, line, column, detail) {
  # A mistake that is in no program is at line 0.
  is_located <- line > 0
  alqontrol_error(status, message, if (is_located) line, if (is_located) column)
}
