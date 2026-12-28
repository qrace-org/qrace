% This code is part of alqontrol.
%
% (C) Copyright Chalmers Next Labs 2026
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
\title{Draw counts}
\description{
Draws counts as a chart.
}
\usage{
draw_histogram_svg(counts, scale = 1, theme = "light")
}
\arguments{
  \item{counts}{How often each value was counted, by its name: those of a simulation, or a \code{\link{table}}.}
  \item{scale}{How large the chart is.}
  \item{theme}{\code{"light"} or \code{"dark"}, as the page it is for.}
}
\value{
The text of an SVG file.
}
\examples{
svg <- draw_histogram_svg(c("00" = 60, "11" = 40))
writeLines(svg, tempfile(fileext = ".svg"))
}
