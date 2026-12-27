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

\name{sparse_pauli_op}
\alias{sparse_pauli_op}
\alias{get_expectation_value}
\alias{get_expectation_value_of_counts}
\title{Observables}
\description{
Makes an observable of Pauli strings, and says what it is expected to measure of a circuit or of counts.
}
\usage{
sparse_pauli_op(terms)
get_expectation_value(circuit, observable)
get_expectation_value_of_counts(counts, observable)
}
\arguments{
  \item{terms}{The coefficient of each Pauli string, by its name: \code{c(ZZ = 1, XX = 0.5)}.
    Qubit 0 is the last letter.}
  \item{circuit}{A circuit, as \code{\link{quantum_circuit}} makes, that measures nothing.}
  \item{observable}{An observable, as \code{\link{sparse_pauli_op}} makes.}
  \item{counts}{How often each value was counted, by its name.}
}
\value{
\code{sparse_pauli_op} gives an observable, with \code{num_qubits} and \code{to_list()}, which gives its terms. The
others give a number.
}
\examples{
observable <- sparse_pauli_op(c(ZZ = 1, XX = 0.5))
get_expectation_value(quantum_circuit(2)$h(0)$cx(0, 1), observable)
get_expectation_value_of_counts(c("00" = 60, "01" = 10, "11" = 30), sparse_pauli_op(c(ZZ = 1)))
}
