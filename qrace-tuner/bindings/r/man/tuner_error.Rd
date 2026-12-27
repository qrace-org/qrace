% This code is part of rfqontrol-tuner.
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

\name{tuner_error}
\alias{tuner_error}
\title{What the library refuses}
\description{
  What the library refuses, and what fails on an instrument, is an error of the class \code{tuner_error}, for
  \code{\link{tryCatch}}. Its \code{message} says why, and its \code{kind} is \code{"connection"}, \code{"timeout"},
  \code{"protocol"}, \code{"instrument"}, \code{"unsupported"}, \code{"invalid_input"}, \code{"stopped"}, \code{"io"},
  \code{"analysis_failed"} or \code{"internal"}.

  An argument that is no value of its parameter, a file that is not there and a session that is closed are plain errors
  of R.
}
