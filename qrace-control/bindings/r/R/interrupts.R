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

# Gives what `call` gives. An interrupt meanwhile, such as Ctrl+C, stops the instrument, by what `watch` starts, and is
# then raised.
call_until_interrupted <- function(watch, control, call) {
  on.exit(.Call(C_end_watch))
  .Call(watch, control)
  result <- tryCatch(call, error = identity)
  # Before the error: it only says that the instrument was stopped.
  .Call(C_end_watch)
  if (inherits(result, "error")) {
    stop(result)
  }
  result
}
