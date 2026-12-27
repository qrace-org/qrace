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

\name{documents}
\alias{documents}
\alias{read_device_config}
\alias{parse_device_config}
\alias{read_hardware_config}
\alias{parse_hardware_config}
\alias{read_chip}
\alias{parse_chip}
\alias{read_wiring}
\alias{parse_wiring}
\alias{parse_cluster_instructions}
\alias{to_json}
\title{Read and write what programs are compiled for}
\description{
  Reads the configuration of a device and of the hardware, which a program is compiled for, and the chip and its
  wiring, which a twin plays.
}
\usage{
read_device_config(file)
parse_device_config(text, format = "json")

read_hardware_config(file)
parse_hardware_config(text, format = "json")

read_chip(file)
parse_chip(text, format = "toml")

read_wiring(file)
parse_wiring(text, format = "toml")

parse_cluster_instructions(json)

to_json(x)
}
\arguments{
  \item{file}{The path of a file whose name ends in \code{.json}, \code{.toml}, \code{.yaml} or \code{.yml}.}
  \item{text}{The text of such a file.}
  \item{format}{What the text is in: \code{"json"}, \code{"yaml"} or \code{"toml"}. A configuration is not in TOML.}
  \item{json}{What \code{to_json} gave of instructions, as in another process than compiled them.}
  \item{x}{What one of these functions gave, or the instructions of a cluster.}
}
\value{
  An object to pass to the other functions of the package. \code{to_json} gives the text of JSON.
}
