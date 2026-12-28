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

# Starts the server that stands in for one with quantum computers, which crates/remote/stand-in describes, for a test
# in bindings/r/tests. Gives its URL and the connection to its input: closing that stops it, as the end of R does.
start_stand_in <- function() {
  output <- tempfile("stand-in")
  command <- "cargo run --quiet --release --locked --package alqontrol-stand-in"
  input <- pipe(paste("cd ../../.. && exec", command, ">", shQuote(output)), open = "w")
  deadline <- Sys.time() + 600
  repeat {
    text <- if (file.exists(output)) readChar(output, 1000) else character()
    if (length(text) > 0 && grepl("\n", text, fixed = TRUE)) {
      return(list(url = trimws(text), input = input))
    }
    if (Sys.time() > deadline) {
      stop("the stand-in did not start")
    }
    Sys.sleep(0.1)
  }
}
