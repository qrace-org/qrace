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

\name{read_dataset}
\alias{read_dataset}
\alias{analyse}
\title{Read and analyse a recorded dataset}
\description{
  \code{read_dataset} reads a dataset that a session with an \code{output} recorded, and \code{analyse} finds in it what
  the node would. Neither needs an instrument.
}
\usage{
read_dataset(folder)
analyse(node, folder, element)
}
\arguments{
  \item{folder}{The folder of the dataset.}
  \item{node}{The name of the node.}
  \item{element}{The qubit or coupler to analyse it for.}
}
\value{
  \code{read_dataset} gives a list of the \code{axes} and the \code{variables}, by name, and the \code{attributes}, what
  the node was run with. An axis is a list of its \code{values} and \code{attributes}. A variable is a list of the names
  of its \code{axes}, its \code{values} and its \code{attributes}. The values are complex if they are points of I and Q,
  and an array with a dimension for each axis if there are several. All \code{attributes} are the text of JSON.

  \code{analyse} gives a list of what was found, by name: each a list of its \code{value} and its standard \code{error},
  or \code{NULL} if the fit gives none.
}
