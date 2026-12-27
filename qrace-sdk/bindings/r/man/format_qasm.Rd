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

\name{format_qasm}
\alias{format_qasm}
\alias{convert_qasm2}
\title{Format or convert a program}
\description{
Formats an OpenQASM 3 program, or writes an OpenQASM 2 program as OpenQASM 3.
}
\usage{
format_qasm(qasm)
convert_qasm2(qasm)
}
\arguments{
  \item{qasm}{The program.}
}
\value{
A program of OpenQASM 3.
}
\examples{
cat(format_qasm("qubit   q;h    q;"))
}
