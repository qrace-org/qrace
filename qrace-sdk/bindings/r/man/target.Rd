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

\name{target}
\alias{target}
\alias{target_from_device_config}
\title{A device}
\description{
Says which qubits and gates a device has, for a circuit to be fitted to it.
}
\usage{
target(num_qubits, coupling_map, basis_gates)
target_from_device_config(text)
}
\arguments{
  \item{num_qubits}{How many qubits it has.}
  \item{coupling_map}{A list of the pairs of qubits that a gate can be on.}
  \item{basis_gates}{The names of its gates.}
  \item{text}{A device configuration of qrace-control, in JSON or YAML.}
}
\value{
A target, with its \code{qubits} and its \code{coupling_map}.
}
\examples{
row <- target(3, list(c(0, 1), c(1, 2)), c("rx", "ry", "rz", "cz"))
row$qubits
}
