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

# The emulators of the repository, which the tests of sequencers and SPI racks talk to. The scripts that run the
# tests build it first.

# Starts `qrace-instruments-emulator` and gives where it listens, and a function that stops it.
start_emulator <- function(...) {
  target <- Sys.getenv("CARGO_TARGET_DIR", "../../../target")
  emulator <- file.path(target, "release", "qrace-instruments-emulator")
  output <- tempfile()
  # The shell says which process becomes the emulator, so that it can be stopped.
  command <- paste("echo $$; exec", shQuote(emulator), paste(shQuote(c(...)), collapse = " "))
  system2("sh", c("-c", shQuote(command)), stdout = output, wait = FALSE)
  for (attempt in seq_len(500)) {
    # A line that is not ended yet may be half an address.
    bytes <- if (file.exists(output)) readBin(output, "raw", 4096) else raw()
    if (sum(bytes == charToRaw("\n")) >= 2) {
      lines <- readLines(output, n = 2)
      stop_emulator <- function() tools::pskill(as.integer(lines[[1]]), tools::SIGKILL)
      return(list(address = sub(".* ", "", lines[[2]]), stop = stop_emulator))
    }
    Sys.sleep(0.01)
  }
  stop("the emulator said nothing")
}

# Calls `code` with a cluster of an emulator of its own, which is stopped also when the test fails.
with_cluster <- function(code, ...) {
  emulator <- start_emulator("qblox", "--port", "0", ...)
  on.exit(emulator$stop())
  cluster <- cluster_connect(emulator$address)
  on.exit(close(cluster), add = TRUE, after = FALSE)
  code(cluster)
}
