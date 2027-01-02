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

\name{documents}
\alias{documents}
\alias{read_device_config}
\alias{parse_device_config}
\alias{read_node_config}
\alias{parse_node_config}
\alias{read_hardware_config}
\alias{parse_hardware_config}
\alias{read_spi_config}
\alias{parse_spi_config}
\alias{read_limits}
\alias{parse_limits}
\alias{read_device_state}
\alias{parse_device_state}
\alias{to_calibration_seed}
\alias{to_json}
\title{Read and write what a session is opened with}
\description{
  Reads what is known of the chip before it is tuned, how nodes are run, how the qubits are wired to the clusters, how
  the couplers are wired to the SPI rack, how far the session may go, and what an earlier session found.
}
\usage{
read_device_config(file)
parse_device_config(text, format = "json")

read_node_config(file)
parse_node_config(text, format = "json")

read_hardware_config(file)
parse_hardware_config(text, format = "json")

read_spi_config(file)
parse_spi_config(text, format = "json")

read_limits(file)
parse_limits(text, format = "json")

read_device_state(file)
parse_device_state(text, format = "json")

to_json(x)
to_calibration_seed(state)
}
\arguments{
  \item{file}{The path of a file whose name ends in \code{.json}, \code{.toml}, \code{.yaml} or \code{.yml}.}
  \item{text}{The text of such a file.}
  \item{format}{What the text is in: \code{"json"}; for a hardware configuration also \code{"yaml"}, and for the others
    \code{"toml"}.}
  \item{x}{What one of these functions gave, or \code{\link{session_device_state}}.}
  \item{state}{A device state, as \code{\link{session_device_state}} gives.}
}
\value{
  An object to pass to \code{\link{session_open}}. \code{to_json} gives the text of JSON, and
  \code{to_calibration_seed} that of a calibration seed file, \code{calibration.seed.toml}, which qrace-runner starts from.
}
