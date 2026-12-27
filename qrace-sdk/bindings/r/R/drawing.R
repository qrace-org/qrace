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

draw_histogram_svg <- function(counts, scale = 1, theme = "light") {
  options <- alq_histogram_options_new()
  alq_histogram_options_set_scale(options, scale)
  alq_histogram_options_set_theme(options, theme)
  alq_draw_histogram_svg(write_counts(counts), options)
}

# Draws a circuit as the text of a terminal, of an SVG file or of a LaTeX file.
draw_circuit <- function(circuit, output, fold, scale, theme) {
  if (!identical(output, "svg") && !(is.null(scale) && is.null(theme))) {
    stop("`scale` and `theme` are for `output` \"svg\"", call. = FALSE)
  }
  if (identical(output, "text")) {
    draw_text(circuit, fold)
  } else if (identical(output, "svg")) {
    draw_svg(circuit, fold, scale, theme)
  } else if (identical(output, "latex")) {
    draw_latex(circuit, fold)
  } else {
    stop("`output` must be \"text\", \"svg\" or \"latex\"", call. = FALSE)
  }
}

draw_text <- function(circuit, fold) {
  options <- alq_draw_options_new()
  if (!is.null(fold)) {
    alq_draw_options_set_fold(options, fold)
  }
  alq_draw(circuit, options)
}

draw_svg <- function(circuit, fold, scale, theme) {
  options <- alq_svg_options_new()
  if (!is.null(fold)) {
    alq_svg_options_set_fold(options, fold)
  }
  if (!is.null(scale)) {
    alq_svg_options_set_scale(options, scale)
  }
  if (!is.null(theme)) {
    alq_svg_options_set_theme(options, theme)
  }
  alq_draw_svg(circuit, options)
}

draw_latex <- function(circuit, fold) {
  options <- alq_latex_options_new()
  if (!is.null(fold)) {
    alq_latex_options_set_fold(options, fold)
  }
  alq_draw_latex(circuit, options)
}
