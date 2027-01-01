% This code is part of qrace.
%
% (C) Copyright Chalmers Next Labs AB 2026
%
% This code is licensed under the Apache License, Version 2.0. You may
% obtain a copy of this license in the LICENSE file in the root directory
% of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
%
% Any modifications or derivative works of this code must retain this
% copyright notice, and modified files need to carry a notice indicating
% that they have been altered from the originals.

\name{draw_histogram_svg}
\alias{draw_histogram_svg}
\alias{draw_histogram_of_runs_svg}
\title{Draw counts}
\description{
Draws counts as a chart: those of one run, or those of 1 to 4 runs side by side, to compare them.
}
\usage{
draw_histogram_svg(counts, scale = 1, theme = "light", should_show_probabilities = FALSE)

draw_histogram_of_runs_svg(runs, scale = 1, theme = "light", should_show_probabilities = FALSE)
}
\arguments{
  \item{counts}{How often each value was counted, by its name: those of a simulation, or a \code{\link{table}}.}
  \item{runs}{A list of the counts of each run, by the name the run has in the chart.}
  \item{scale}{How large the chart is.}
  \item{theme}{\code{"light"} or \code{"dark"}, as the page it is for.}
  \item{should_show_probabilities}{Whether a bar is as high as the part of the shots that had its value, and not as
  their count.}
}
\value{
The text of an SVG file.
}
\examples{
svg <- draw_histogram_svg(c("00" = 60, "11" = 40))
writeLines(svg, tempfile(fileext = ".svg"))

runs <- list(ideal = c("00" = 60, "11" = 40), noisy = c("00" = 50, "01" = 20, "11" = 30))
draw_histogram_of_runs_svg(runs, should_show_probabilities = TRUE)
}
