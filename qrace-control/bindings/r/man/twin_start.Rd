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

\name{twin_start}
\alias{twin_start}
\title{Start a digital twin}
\description{
  Starts a digital twin of the instruments, the wiring and the chip. A program connects to it as to real
  instruments. Stop it with \code{close}, once its instruments are used no more.
}
\usage{
twin_start(chip, wiring, cluster = NULL, port = NULL, seed = NULL, modules = NULL,
  idn = NULL, other_clusters = list())
}
\arguments{
  \item{chip}{The chip, from \code{\link{read_chip}}.}
  \item{wiring}{How it is wired, from \code{\link{read_wiring}}.}
  \item{cluster}{The name the wiring gives the cluster: \code{"cluster"} if left out.}
  \item{port}{The port the cluster listens on: a free one if left out.}
  \item{seed}{What its noise starts from: the seed of the chip if left out.}
  \item{modules}{A list by slot of the module it has where the wiring would have another, as \code{list("8" = "qtm")}:
    \code{"qcm"}, \code{"qcm_rf"}, \code{"qrm"}, \code{"qrm_rf"} or \code{"qtm"}.}
  \item{idn}{What the cluster says it is: as a Qblox cluster does if left out.}
  \item{other_clusters}{A list by the name the wiring gives it of each further cluster, from
    \code{\link{other_cluster}}.}
}
\value{
  A twin, with a \code{cluster_address} for \code{\link{cluster_connect}} and the \code{rack_addresses}, where each
  SPI rack listens, by its name, and the \code{other_cluster_addresses}.
}
