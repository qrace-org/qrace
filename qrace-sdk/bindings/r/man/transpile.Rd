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

\name{transpile}
\alias{transpile}
\title{Fit a circuit to a device}
\description{
Rewrites a circuit with the gates of a device, on qubits that it couples.
}
\usage{
transpile(circuit, target, optimization_level = 2, initial_layout = NULL, should_reset_qubits = TRUE)
}
\arguments{
  \item{circuit}{A circuit, as \code{\link{quantum_circuit}} makes.}
  \item{target}{A device, as \code{\link{target}} makes.}
  \item{optimization_level}{How much is done to make the circuit short, from 0 to 3.}
  \item{initial_layout}{The qubit of the device that each qubit of the circuit starts on,
    or \code{NULL} to have them chosen.}
  \item{should_reset_qubits}{Whether the circuit starts with a reset of its qubits, which a cluster
    does not do by itself.}
}
\value{
A list with the \code{circuit}, on qubits of the device, its \code{initial_layout} and its \code{final_layout}: the
qubit of the device that each qubit of the circuit starts and ends on.
}
\examples{
row <- target(3, list(c(0, 1), c(1, 2)), c("rx", "ry", "rz", "cz"))
fitted <- transpile(quantum_circuit(3)$h(0)$cx(0, 2)$measure_all(), row)
fitted$circuit
}
