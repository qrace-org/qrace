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

# The results of a run, by label.
read_results <- function(results) {
  read <- list()
  for (index in seq_len(rfq_results_get_count(results))) {
    result <- rfq_results_get(results, index - 1)
    read[[result$label]] <- read_result(result)
  }
  read
}

# What one acquisition measured, from the struct the library has for it.
read_result <- function(result) {
  read <- list(
    protocol = result$protocol,
    bin_mode = result$bin_mode,
    repetitions = result$repetitions,
    kind = result$kind,
    values = read_values(result)
  )
  structure(read, class = "rfqontrol_result")
}

# The values of a result, as its kind has them.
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

print.rfqontrol_result <- function(x, ...) {
  cat("<rfqontrol result: ", x$kind, ", ", x$repetitions, " repetitions>\n", sep = "")
  print(x$values, ...)
  invisible(x)
}
