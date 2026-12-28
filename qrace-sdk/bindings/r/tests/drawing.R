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

library(alqontrol)
source("utils/checks.R")
source("utils/circuits.R")

get_width <- function(svg) {
  as.numeric(sub(".*?width=\"([0-9.]+)\".*", "\\1", strsplit(svg, "\n")[[1]][[1]], perl = TRUE))
}

test("A circuit is printed as it is drawn", {
  circuit <- make_bell_pair()

  printed <- paste(capture.output(print(circuit)), collapse = "\n")

  stopifnot(identical(trimws(printed), trimws(circuit$draw())))
  stopifnot(grepl("q_0: \u2524 H \u251c", circuit$draw(), fixed = TRUE))
})

test("A long circuit is folded or not", {
  circuit <- quantum_circuit(1)
  for (index in 1:40) {
    circuit$h(0)
  }

  stopifnot(grepl("\u00bb", circuit$draw(fold = 40), fixed = TRUE))
  stopifnot(length(strsplit(circuit$draw(fold = -1), "\n")[[1]]) == 3)
})

test("A circuit is drawn as SVG in a size and for a page", {
  circuit <- make_bell_pair()
  svg <- circuit$draw("svg")

  stopifnot(startsWith(svg, "<svg "), circuit$draw("svg", theme = "dark") != svg)
  stopifnot(get_width(circuit$draw("svg", scale = 2)) == 2 * get_width(svg))
})

test("A circuit is drawn as LaTeX in rows of as many columns as asked for", {
  circuit <- make_bell_pair()
  count_rows <- function(latex) lengths(regmatches(latex, gregexpr("\\begin{quantikz}", latex, fixed = TRUE)))

  stopifnot(count_rows(circuit$draw("latex")) == 1, count_rows(circuit$draw("latex", fold = 2)) == 2)
})

test("Counts are drawn as SVG, those of a table too", {
  counts <- c("00" = 60, "11" = 40)
  svg <- draw_histogram_svg(counts)

  stopifnot(startsWith(svg, "<svg "), draw_histogram_svg(counts, theme = "dark") != svg)
  stopifnot(get_width(draw_histogram_svg(counts, scale = 2)) == 2 * get_width(svg))
  stopifnot(identical(draw_histogram_svg(table(rep(c("00", "11"), c(60, 40)))), svg))
})
