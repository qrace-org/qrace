# This code is part of rfqontrol.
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

# The condition that the package stops with: the library refused what it was asked, or an instrument failed.
rfqontrol_error <- function(kind, message, line, column, detail) {
  condition <- list(
    message = message,
    call = NULL,
    kind = kind,
    line = line,
    column = column,
    detail = detail
  )
  structure(condition, class = c("rfqontrol_error", "error", "condition"))
}

# Makes the condition of a call to the library that failed.
library_failure <- function(status, message, line, column, detail) {
  kind <- switch(
    status,
    connection_error = "connection",
    protocol_error = "protocol",
    instrument_error = "instrument",
    internal_error = "internal",
    status
  )
  rfqontrol_error(kind, message, line, column, detail)
}

# Makes the condition of a call to the library of the twin that failed.
twin_library_failure <- function(status, message, line, column, detail) {
  kind <- switch(status, listen_error = "connection", internal_error = "internal", status)
  rfqontrol_error(kind, message, line, column, detail)
}
