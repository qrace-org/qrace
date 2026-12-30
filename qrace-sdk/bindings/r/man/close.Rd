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

\name{close}
\alias{close.qrace_object}
\title{Free what an object holds}
\description{
Frees the memory of a circuit, a state, an observable, a target, a noise model, a provider, a backend, a job, or its
result or data at once. A job that is freed goes on at the server. R does so some time after
nothing uses it, but does not see how much it is: a state of 20 qubits takes 16 MiB, and one of 28 takes 4 GiB.
}
\usage{
\method{close}{qrace_object}(con, ...)
}
\arguments{
  \item{con}{What to free. It cannot be used after that.}
  \item{...}{Not used.}
}
\value{
\code{NULL}, invisibly.
}
\examples{
state <- get_statevector(quantum_circuit(20)$h(0))
state$amplitude(0)
close(state)
}
