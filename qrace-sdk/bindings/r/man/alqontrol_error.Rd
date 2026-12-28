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

\name{alqontrol_error}
\alias{alqontrol_error}
\title{What alqontrol refuses}
\description{
What the library refuses stops with a condition of the class \code{alqontrol_error}, which is an \code{error} too. An
argument that cannot be right, such as a qubit below 0, stops with a plain error that names it.
}
\value{
A condition with
\describe{
  \item{\code{message}}{What is wrong.}
  \item{\code{kind}}{\code{"invalid_input"}, \code{"unsupported"}, \code{"connection_error"} for a connection that failed,
    \code{"timeout"} for a server that did not answer in time, \code{"backend_error"} for a failure that the server or
    the backend reports, or \code{"internal_error"} for a fault of alqontrol's own.}
  \item{\code{line}, \code{column}}{Where in a program the mistake is, from 1, or \code{NULL} if it is in none.}
}
}
\examples{
tryCatch(
  quantum_circuit_from_qasm("qubit q;\\nh q"),
  alqontrol_error = function(error) cat(error$line, ":", error$column, ": ", conditionMessage(error), "\\n", sep = "")
)
}
