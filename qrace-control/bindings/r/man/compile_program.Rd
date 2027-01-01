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

\name{compile_program}
\alias{compile_program}
\alias{convert_to_schedule}
\alias{inspect_program}
\title{Compile an OpenQASM 3 program}
\description{
  Compiles a program for a chip and the clusters that are wired to it, or, with \code{convert_to_schedule}, converts
  it to a schedule of gates, which \code{\link{compile_to_device}} takes. \code{inspect_program} only reads what a
  program declares, such as its registers, of any size.
}
\usage{
compile_program(program, device, hardware, repetitions = 1, inputs = list(),
  includes = list(), time_step = NULL, max_operations = NULL, loop_strategy = NULL)
convert_to_schedule(program, repetitions = 1, inputs = list(), includes = list(),
  time_step = NULL, max_operations = NULL, loop_strategy = NULL, device = NULL)
inspect_program(program, includes = list())
}
\arguments{
  \item{program}{The text of the program.}
  \item{device}{The configuration of the device, from \code{\link{read_device_config}}. A conversion needs it only for
    a \code{durationof} or a \code{stretch} of gates.}
  \item{hardware}{The configuration of the hardware, from \code{\link{read_hardware_config}}.}
  \item{repetitions}{How many times the program is run.}
  \item{inputs}{A list with the value of each \code{input} of the program, by name: a number, a truth value, a vector
    or an array. A duration is in seconds.}
  \item{includes}{A list with the text of each file the program includes, by the name it is included as.}
  \item{time_step}{How long \code{1dt} is, in seconds.}
  \item{max_operations}{The most operations the program may come to. There is no limit if left out.}
  \item{loop_strategy}{\code{"unrolled"} writes every \code{for} out, pass after pass. Left out, one the instrument
    can loop over is a loop.}
}
\value{
  A list of \code{clusters}, the instructions of each cluster by its name in the hardware configuration, for
  \code{\link{cluster_run}}; and \code{generic}, what to set the local oscillators outside the clusters to, by name.
  \code{convert_to_schedule} gives a schedule, and \code{inspect_program} the text of JSON.
}
