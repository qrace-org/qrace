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

\name{get_statevector}
\alias{get_statevector}
\title{The state a circuit leaves}
\description{
Works out the state that a circuit which measures nothing leaves its qubits in.
}
\usage{
get_statevector(circuit)
}
\arguments{
  \item{circuit}{A circuit, as \code{\link{quantum_circuit}} makes.}
}
\value{
A state. What it has, and what its methods do:
\describe{
  \item{\code{num_qubits}}{How many qubits it is of.}
  \item{\code{amplitudes()}, \code{amplitude(index)}}{All of its amplitudes, or one of them, by the value of the qubits,
    from 0.}
  \item{\code{probabilities()}}{How likely each value is, from that of 0 on.}
  \item{\code{probabilities_dict()}}{The same for the values that can be measured, by name, for 20 qubits at most.}
  \item{\code{expectation_value(observable)}}{What an observable is expected to measure.}
}
}
\examples{
state <- get_statevector(quantum_circuit(2)$h(0)$cx(0, 1))
state$amplitudes()
state$probabilities_dict()
}
