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

\name{outputs}
\alias{outputs}
\alias{compute_outputs}
\alias{join_bits}
\alias{acquisition_result}
\title{The outputs of a program and the bits of a register}
\description{
  Works out the \code{output} variables of a program from what its shots measured, and joins the bits of a register
  into one number a shot.
}
\usage{
compute_outputs(
  program,
  results,
  repetitions,
  inputs = list(),
  includes = list(),
  time_step = NULL,
  device = NULL,
  loop_strategy = NULL
)
join_bits(results, register)
acquisition_result(protocol, bin_mode, repetitions, kind, values)
}
\arguments{
  \item{program}{The text of the program that was run.}
  \item{results}{The results of the run.}
  \item{repetitions}{How many times it was run.}
  \item{inputs}{As for \code{\link{compile_program}}.}
  \item{includes}{As for \code{\link{compile_program}}.}
  \item{time_step}{As for \code{\link{compile_program}}.}
  \item{loop_strategy}{As for \code{\link{compile_program}}.}
  \item{device}{The device configuration it was compiled with.}
  \item{register}{The name of the register, as \code{"c"}.}
  \item{protocol}{The protocol it was acquired with.}
  \item{bin_mode}{The bin mode.}
  \item{kind}{The kind of the values.}
  \item{values}{The values.}
}
\value{
  \code{compute_outputs} gives a list by name of the \code{kind}, \code{width}, \code{shape} and \code{values} of
  each output, \code{join_bits} a number for each shot and \code{acquisition_result} a result.
}
