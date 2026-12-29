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

# The results of a run, by label.
read_results <- function(results) {
  read <- list()
  for (index in seq_len(qrace_control_results_get_count(results))) {
    result <- qrace_control_results_get(results, index - 1)
    read[[result$label]] <- read_result(result)
  }
  read
}

# What one acquisition measured, from the struct the library has for it.
acquisition_result <- function(protocol, bin_mode, repetitions, kind, values) {
  result <- list(
    protocol = protocol,
    bin_mode = bin_mode,
    repetitions = repetitions,
    kind = kind,
    values = values
  )
  structure(result, class = "qrace_control_result")
}

read_result <- function(result) {
  acquisition_result(
    result$protocol,
    result$bin_mode,
    result$repetitions,
    result$kind,
    read_values(result)
  )
}

read_values <- function(result) {
  switch(
    result$kind,
    iq = complex(real = result$values, imaginary = result$imaginary),
    distribution = data.frame(count = result$counts, occurrences = result$occurrences),
    time_traces = cut_traces(result$values, result$trace_ends),
    result$values
  )
}

# Cuts the times of all windows, which are one after the other, where each window ends.
cut_traces <- function(times, ends) {
  starts <- c(0, ends)[seq_along(ends)]
  Map(function(start, end) times[seq_len(end - start) + start], starts, ends)
}

print.qrace_control_result <- function(x, ...) {
  cat("<qrace-control result: ", x$kind, ", ", x$repetitions, " repetitions>\n", sep = "")
  print(x$values, ...)
  invisible(x)
}
