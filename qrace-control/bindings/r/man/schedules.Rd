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

\name{schedules}
\alias{schedules}
\alias{read_schedule}
\alias{parse_schedule}
\alias{read_timed_schedule}
\alias{parse_timed_schedule}
\alias{schedule_builder}
\alias{schedule_add}
\alias{schedule_build}
\alias{timing_constraint}
\alias{compile_to_device}
\alias{compile_timed_schedule}
\alias{schedule_with_repetitions}
\title{Schedules built in code and read from files}
\description{
  Builds a schedule, or reads one, and compiles it for a cluster: \code{compile_to_device} turns a schedule of gates
  into a timed schedule with a device configuration, and \code{compile_timed_schedule} turns that into the
  instructions of each cluster.
}
\usage{
read_schedule(file)
parse_schedule(text, format = "json")
read_timed_schedule(file)
parse_timed_schedule(text, format = "json")
schedule_builder(name = "", repetitions = 1, clocks = list(), duration = NULL)
schedule_add(
  builder,
  operation,
  label = NULL,
  rel_time = 0,
  ref_op = NULL,
  ref_pt = NULL,
  ref_pt_new = NULL,
  timing_constraints = list()
)
schedule_build(builder)
timing_constraint(rel_time = 0, ref_schedulable = NULL, ref_pt = NULL, ref_pt_new = NULL)
compile_to_device(schedule, device)
compile_timed_schedule(schedule, hardware)
schedule_with_repetitions(schedule, repetitions)
}
\arguments{
  \item{file}{The path of a file whose name ends in \code{.json}, \code{.yaml} or \code{.yml}.}
  \item{text}{The text of such a file.}
  \item{format}{What the text is in: \code{"json"} or \code{"yaml"}.}
  \item{name}{The name of the schedule.}
  \item{repetitions}{How many times it is run; \code{schedule_with_repetitions} gives a copy that is run so often.}
  \item{clocks}{A list by name of the frequency of each clock, in hertz.}
  \item{duration}{How long one repetition lasts, in seconds.}
  \item{builder}{What \code{schedule_builder} gave.}
  \item{operation}{An operation, or a schedule, which is then done as one operation.}
  \item{label}{The name others refer to the operation by.}
  \item{rel_time}{The time from the point of the reference to that of this operation, in seconds.}
  \item{ref_op}{The label of the operation it is placed against: the one before it if left out.}
  \item{ref_pt}{The point of the reference: \code{"start"}, \code{"center"} or \code{"end"}, the end if left out.}
  \item{ref_pt_new}{The point of this operation: the start if left out.}
  \item{timing_constraints}{A list of more places it may go, from \code{timing_constraint}: it starts at the latest
    of them.}
  \item{ref_schedulable}{The label of the operation it is placed against: the start of the schedule if left out.}
  \item{schedule}{The schedule, a timed one for \code{compile_timed_schedule}.}
  \item{device}{What \code{\link{read_device_config}} gave.}
  \item{hardware}{What \code{\link{read_hardware_config}} gave.}
}
\value{
  A schedule, a builder, a timing constraint or, from \code{compile_timed_schedule}, the \code{clusters} and
  \code{generic} settings as of \code{\link{compile_program}}.
}
