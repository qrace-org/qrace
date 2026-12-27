% This code is part of rfqontrol.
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

\name{rfqontrol_error}
\alias{rfqontrol_error}
\title{What the library refuses}
\description{
  What the library refuses, and what fails on an instrument, is an error of the class \code{rfqontrol_error}, for
  \code{\link{tryCatch}}. Beside its \code{message} it has:
  \describe{
    \item{\code{kind}}{\code{"connection"}, \code{"timeout"}, \code{"protocol"}, \code{"instrument"},
      \code{"unsupported"}, \code{"invalid_input"}, \code{"stopped"} or \code{"internal"}.}
    \item{\code{line}, \code{column}}{Where a mistake is in a program, from 1, or 0 if it is at none.}
    \item{\code{detail}}{What the program is refused for, as the text of JSON, or \code{NULL}.}
  }
  An argument that is no value of its parameter, a file that is not there and a cluster that is closed are plain errors
  of R.
}
