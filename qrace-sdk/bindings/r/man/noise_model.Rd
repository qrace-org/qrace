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
\alias{local_noise}
\title{Noise of a simulation}
\description{
Says how likely each error is in a simulation. What is left out is no error.
}
\usage{
noise_model(bit_flip = 0, phase_flip = 0, depolarizing = 0, depolarizing_two_qubit = 0, depolarizing_pair = 0,
  readout_0_as_1 = 0, readout_1_as_0 = 0, relaxation = NULL, local = list())

local_noise(noise, gate = NULL, qubits = integer())
}
\arguments{
  \item{bit_flip, phase_flip, depolarizing}{How likely a gate is to be followed by the error, from 0 to 1.}
  \item{depolarizing_two_qubit}{The same for a gate on two qubits.}
  \item{depolarizing_pair}{How likely a gate on two qubits is to be followed by an error on the pair, each of the 15 as
    likely.}
  \item{readout_0_as_1, readout_1_as_0}{How likely a measurement is to give the other value.}
  \item{relaxation}{\code{NULL}, or a vector or a list with the times \code{t1},
    \code{t2} and \code{gate_seconds}, in seconds.}
  \item{local}{A list of what \code{local_noise} gives: the gates and qubits with noise of their own. Of several that
    fit, the last counts.}
  \item{noise}{The noise model they have in place of the other, with no \code{local} of its own.}
  \item{gate}{The name of the gates it is for, such as \code{"cx"}, or \code{NULL} for every gate and for qubits that
    wait or are read.}
  \item{qubits}{None for every qubit, one for that qubit, and several for the gates on exactly those.}
}
\value{
A noise model, for \code{\link[=simulate.alqontrol_quantum_circuit]{simulate}}, or a part of one for \code{local}.
}
\examples{
circuit <- quantum_circuit(2)$h(0)$cx(0, 1)$measure_all()
noise <- noise_model(depolarizing = 0.01, relaxation = c(t1 = 50e-6, t2 = 70e-6, gate_seconds = 20e-9))
simulate(circuit, shots = 1000, seed = 7, noise = noise)$counts

bad_pair <- local_noise(noise_model(depolarizing_pair = 0.05), gate = "cx", qubits = c(0, 1))
simulate(circuit, shots = 1000, seed = 7, noise = noise_model(local = list(bad_pair)))$counts
}
