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

\name{cluster}
\alias{cluster}
\alias{cluster_connect}
\alias{cluster_identity}
\alias{cluster_modules}
\alias{cluster_prepare}
\alias{cluster_start}
\alias{cluster_wait}
\alias{cluster_results}
\alias{cluster_run}
\title{Run instructions on a Qblox cluster}
\description{
  Connects to a cluster and runs what \code{\link{compile_program}} gave for it. \code{cluster_run} does it from the
  start to the results; \code{cluster_prepare}, \code{cluster_start}, \code{cluster_wait} and \code{cluster_results}
  are its four steps. Close the connection with \code{close}.
}
\usage{
cluster_connect(address, timeout = 10)
cluster_identity(cluster)
cluster_modules(cluster)

cluster_run(cluster, instructions, timeout = 10)

cluster_prepare(cluster, instructions)
cluster_start(cluster, instructions)
cluster_wait(cluster, instructions, timeout = 10)
cluster_results(cluster, instructions)
}
\arguments{
  \item{address}{Where the cluster is: \code{"192.168.0.2"}, or with a port, \code{"localhost:5025"}.}
  \item{timeout}{How long to wait, in seconds: to connect, and for each answer after it; or for the instructions to
    be done.}
  \item{cluster}{What \code{cluster_connect} gave.}
  \item{instructions}{What the cluster is to run, one of the \code{clusters} that \code{\link{compile_program}} gave.}
}
\details{
  R waits while a call does. An interrupt, such as Ctrl+C, while \code{cluster_wait} waits stops every sequencer of the
  cluster. Any other call ends before the interrupt is heeded.
}
\value{
  \code{cluster_connect} gives a connection. \code{cluster_identity} gives a list of the \code{manufacturer}, the
  \code{model}, and the \code{serial} and \code{firmware_version}, \code{NULL} if the cluster does not say them.
  \code{cluster_modules} gives a data frame with the \code{slot}, the \code{model} and \code{is_rf} of each module.

  \code{cluster_run} and \code{cluster_results} give a list of results by the label of the acquisition: a bit of the
  program, as \code{c[0]}. Each is a list of its \code{protocol}, its \code{bin_mode}, the \code{repetitions} its
  values hold, their \code{kind} and the \code{values}. By kind, the values are:
  \describe{
    \item{\code{"thresholded"}}{A 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged.}
    \item{\code{"iq"}}{Points of the IQ plane, as complex numbers.}
    \item{\code{"counts"}}{Counts of triggers.}
    \item{\code{"distribution"}}{A data frame: each \code{count} of triggers there was, and its \code{occurrences},
      how many repetitions had it.}
    \item{\code{"times"}}{Times, in nanoseconds.}
    \item{\code{"time_traces"}}{A list with the times of the triggers of each window, in nanoseconds.}
  }
  A value nothing was acquired for is \code{NaN}.

  \code{cluster_prepare}, \code{cluster_start} and \code{cluster_wait} give the cluster, invisibly.
}
