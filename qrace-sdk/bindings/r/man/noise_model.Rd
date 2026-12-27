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

\name{noise_model}
\alias{noise_model}
\title{Noise of a simulation}
\description{
Says how likely each error is in a simulation. What is left out is no error.
}
\usage{
noise_model(bit_flip = 0, phase_flip = 0, depolarizing = 0, depolarizing_two_qubit = 0, readout_0_as_1 = 0,
  readout_1_as_0 = 0, relaxation = NULL)
}
\arguments{
  \item{bit_flip, phase_flip, depolarizing}{How likely a gate is to be followed by the error, from 0 to 1.}
  \item{depolarizing_two_qubit}{The same for a gate on two qubits.}
  \item{readout_0_as_1, readout_1_as_0}{How likely a measurement is to give the other value.}
  \item{relaxation}{\code{NULL}, or a vector or a list with the times \code{t1},
    \code{t2} and \code{gate_seconds}, in seconds.}
}
\value{
A noise model, for \code{\link[=simulate.alqontrol_quantum_circuit]{simulate}}.
}
\examples{
circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()
noise <- noise_model(depolarizing = 0.01, relaxation = c(t1 = 50e-6, t2 = 70e-6, gate_seconds = 20e-9))
simulate(circuit, shots = 1000, seed = 7, noise = noise)$counts
}
