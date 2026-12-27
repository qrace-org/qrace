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

\name{simulate}
\alias{simulate.alqontrol_quantum_circuit}
\alias{print.alqontrol_simulation_result}
\title{Simulate a circuit}
\description{
Runs a circuit a number of times, and counts what its bits were measured as. It is a method of
\code{\link[stats]{simulate}}.
}
\usage{
\method{simulate}{alqontrol_quantum_circuit}(object, nsim = 1024, seed = NULL, ..., shots = nsim, max_qubits = NULL,
  noise = NULL)

\method{print}{alqontrol_simulation_result}(x, ...)
}
\arguments{
  \item{object}{A circuit, as \code{\link{quantum_circuit}} makes.}
  \item{nsim, shots}{How many times the circuit is run. The first is the name of R,
    the second that of Qiskit. Give one
    of them.}
  \item{seed}{What the random numbers start from, a whole number up to 2^53: the same seed gives the same counts.
    If it is \code{NULL}, one is drawn from the random numbers of R, which \code{\link{set.seed}} settles.}
  \item{max_qubits}{The most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if \code{NULL}.}
  \item{noise}{A \code{\link{noise_model}}, or \code{NULL} for none.}
  \item{x}{What a simulation gave.}
  \item{...}{For \code{print}, what \code{print} takes.
    A simulation takes nothing more.}
}
\details{
A simulation cannot be interrupted once it runs.
}
\value{
A list with the \code{counts}, a vector of numbers whose names are the values of the bits, the last bit first, and
the \code{shots} and the \code{seed} of the run.
}
\examples{
circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()
simulate(circuit, shots = 1000, seed = 7)$counts
}
