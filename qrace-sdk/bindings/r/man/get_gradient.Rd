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

\name{get_gradient}
\alias{get_gradient}
\title{Gradient of an expectation value}
\description{
Says how fast the expectation value of an observable grows with each parameter of a circuit.
}
\usage{
get_gradient(circuit, values, observable)
}
\arguments{
  \item{circuit}{A circuit, as \code{\link{quantum_circuit}} makes.}
  \item{values}{A number for each parameter, by its name.}
  \item{observable}{An observable, as \code{\link{sparse_pauli_op}} makes.}
}
\value{
A number for each parameter, by its name, in the order of \code{circuit$parameters}.
}
\examples{
ansatz <- real_amplitudes(2, "linear", 1)
angles <- setNames(rep(0.1, 4), ansatz$parameters)
get_gradient(ansatz, angles, sparse_pauli_op(c(ZZ = 1)))
}
