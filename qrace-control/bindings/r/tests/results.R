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

# What the package makes of the values of the library, for those that no program here measures.

library(qrace.control)
source("utils/checks.R")

read_result <- qrace.control:::read_result

test("Times of all windows are cut where each window ends", {
  result <- read_result(list(kind = "time_traces", values = c(1, 2, 3), trace_ends = c(2, 2, 3)))

  stopifnot(identical(result$values, list(c(1, 2), numeric(), 3)))
})

test("No windows are no times", {
  result <- read_result(list(kind = "time_traces", values = numeric(), trace_ends = numeric()))

  stopifnot(identical(result$values, list()))
})

test("Counts and times are as the library gives them", {
  counts <- read_result(list(kind = "counts", values = c(3, 4)))
  times <- read_result(list(kind = "times", values = 1.5))
  distribution <- read_result(list(kind = "distribution", counts = c(0, 2), occurrences = c(7, 1)))

  stopifnot(
    identical(counts$values, c(3, 4)),
    identical(times$values, 1.5),
    identical(distribution$values, data.frame(count = c(0, 2), occurrences = c(7, 1)))
  )
})
