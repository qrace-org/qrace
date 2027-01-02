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

\name{session}
\alias{session}
\alias{session_open}
\alias{session_tune}
\alias{session_run_nodes}
\alias{session_run_node}
\alias{session_stop}
\alias{session_device_state}
\alias{session_device_file}
\title{Tune a chip}
\description{
  Connects to the clusters, runs calibration nodes on them, and gives what was found. Close the connections with
  \code{close}.
}
\usage{
session_open(
  qubits, device_config, hardware_config, clusters,
  node_config = NULL, couplers = character(), spi_config = NULL, spi_port = NULL,
  start = NULL, output = NULL, timeout = 60, depends_on = list(), limits = NULL
)

session_tune(session, target, on_progress = NULL)
session_run_nodes(session, nodes, on_progress = NULL)
session_run_node(session, node)
session_stop(session)

session_device_state(session)
session_device_file(session)
}
\arguments{
  \item{qubits}{The qubits to tune. The device file numbers them from 0 in this order.}
  \item{device_config, hardware_config, node_config, spi_config}{What \code{\link{read_device_config}} and its like gave.
    \code{node_config} says how nodes are run where their defaults do not do.}
  \item{clusters}{The address of each cluster, by its name in the hardware configuration:
    \code{c(cluster0 = "192.168.0.2")}.}
  \item{couplers}{The couplers to tune, each of two of the qubits. They need \code{spi_config} and \code{spi_port}.}
  \item{spi_port}{The port of the SPI rack: a serial port, or \code{"socket://HOST:PORT"}.}
  \item{start}{What \code{session_device_state} gave in an earlier session, to start from.}
  \item{output}{The folder to write what is measured and found to.}
  \item{timeout}{How long a cluster may take to answer, and to run a program beyond how long it plays, in seconds.}
  \item{depends_on}{The nodes that a node runs after, by its name, in place of its own.}
  \item{limits}{How far the session may go, as \code{\link{read_limits}} gives. What is beyond a limit fails its node
    before it is played or set.}
  \item{session}{What \code{session_open} gave.}
  \item{target}{The node to run, after those it depends on.}
  \item{on_progress}{A function called as each node starts and as it ends, with a list of the \code{node}, its
    \code{elements} and its \code{run}, which is \code{NULL} as it starts. An error in it stops the
    tune, once the node that was told of last has run.}
  \item{nodes}{The nodes to run, in order.}
  \item{node}{The node to run.}
}
\details{
  \code{session_tune} runs a node and those it depends on, for each qubit or coupler that is not calibrated for them yet.
  \code{session_run_nodes} runs nodes in the order given, whatever they depend on, and \code{session_run_node} one node,
  calibrated or not.

  \code{session_stop}, which \code{on_progress} may call, asks a tune to stop before its next node. The tune then stops
  with an error of the kind \code{"stopped"}. \code{close} stops it too, and any other call on the session
  while it is in a tune is an error.

  R waits while a node runs, and can be interrupted between two nodes.
}
\value{
  \code{session_run_node} gives the run of the node: a list of the \code{node}, its \code{dataset}, as
  \code{\link{read_dataset}} gives, the \code{fits} of each element it calibrated, as \code{\link{analyse}} gives, and in
  \code{failures} the \code{\link{tuner_error}} of each it did not. \code{session_tune} and \code{session_run_nodes} give
  a list of the runs of the nodes that ran, in order and by the name of the node.

  \code{session_device_state} gives what was found so far, for \code{\link{to_json}} or the \code{start} of a later
  session. \code{session_device_file} gives the calibrated gates as OpenPulse, for a program of \code{qrace.control} to
  include as \code{device.inc}.
}
