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

\name{get_counts_of_shots}
\alias{get_counts_of_shots}
\title{Count the shots of a cluster}
\description{
Counts what was measured shot by shot, under the names that a simulation gives.
}
\usage{
get_counts_of_shots(circuit, measured)
}
\arguments{
  \item{circuit}{The circuit that ran, as \code{\link{transpile}} gives.}
  \item{measured}{A list with a 0 or a 1 for each shot, by the name of the bit, such as \code{c[0]}.}
}
\value{
A vector of numbers, whose names are the values of the bits.
}
\examples{
circuit <- quantum_circuit(2, 2)$measure(c(0, 1), c(0, 1))
get_counts_of_shots(circuit, list("c[0]" = c(0, 1, 1), "c[1]" = c(0, 0, 1)))
}
