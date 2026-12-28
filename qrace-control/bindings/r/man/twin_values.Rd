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

\name{twin_values}
\alias{twin_values}
\alias{transmon}
\alias{resonator}
\alias{coupler}
\alias{connector}
\alias{feedline}
\alias{flux_line}
\alias{bias_line}
\alias{crosstalk}
\alias{other_cluster}
\alias{chip}
\alias{wiring}
\title{A chip and a wiring made of values}
\description{
  Makes a chip and its wiring in code, where \code{\link{read_chip}} and \code{\link{read_wiring}} read them from
  files. The values are those of the files of a twin.
}
\usage{
transmon(
  frequency,
  anharmonicity,
  rabi_frequency,
  t1,
  t2,
  phase_direction = "behind",
  residual_population = 0,
  frequency_drift = 0
)
resonator(
  frequency,
  dispersive_shift,
  bare_frequency,
  critical_amplitude,
  internal_quality,
  coupling_quality
)
coupler(
  transmons,
  max_frequency,
  anharmonicity,
  couplings,
  flux_per_amplitude,
  asymmetry = 0,
  direct_coupling = 0,
  t1 = NULL,
  t2 = NULL,
  flux_offset = 0,
  flux_per_current = 0
)
connector(component, slot, index, gain = 0)
feedline(transmons, source, sink, noise = 0, delay = 0)
flux_line(port, mixer_frequency = NULL)
bias_line(component, module, dac, resistance = NULL)
crosstalk(line, transmon, gain, phase = 0)
other_cluster(port = 0, modules = list())
chip(
  transmons,
  resonators,
  couplers = list(),
  static_zz = TRUE,
  noise_seed = NULL,
  flux_phase_bins = NULL
)
wiring(
  drives,
  feedlines,
  fluxes = list(),
  biases = list(),
  crosstalk = list(),
  synq = character()
)
}
\arguments{
  \item{frequency}{In hertz.}
  \item{anharmonicity}{In hertz.}
  \item{rabi_frequency}{In hertz at full amplitude.}
  \item{t1}{In seconds.}
  \item{t2}{In seconds.}
  \item{phase_direction}{Which way the phase turns.}
  \item{residual_population}{The population of the excited state at rest.}
  \item{frequency_drift}{How much the frequency drifts.}
  \item{dispersive_shift}{In hertz.}
  \item{bare_frequency}{In hertz.}
  \item{critical_amplitude}{The amplitude at which the dispersive readout gives way.}
  \item{internal_quality}{The internal quality factor.}
  \item{coupling_quality}{The coupling quality factor.}
  \item{transmons}{For \code{coupler} and \code{feedline}, the names of transmons; for \code{chip}, a list by name
    of \code{transmon}s.}
  \item{max_frequency}{In hertz.}
  \item{couplings}{The coupling to each transmon, in hertz.}
  \item{flux_per_amplitude}{In flux quanta at full amplitude.}
  \item{asymmetry}{The asymmetry of the junctions.}
  \item{direct_coupling}{The coupling between the transmons, in hertz.}
  \item{flux_offset}{In flux quanta.}
  \item{flux_per_current}{In flux quanta an ampere.}
  \item{component}{The name of the cluster or of the SPI rack.}
  \item{slot}{The slot of the module.}
  \item{index}{The number of the connector.}
  \item{gain}{In decibels, or for \code{crosstalk} the share that reaches the other transmon.}
  \item{source}{The \code{connector} that drives it.}
  \item{sink}{The \code{connector} that reads it.}
  \item{noise}{The noise of the line.}
  \item{delay}{The delay of the line.}
  \item{port}{The \code{connector} of a flux line, or the port another cluster listens on: a free one if 0.}
  \item{mixer_frequency}{The frequency of the mixer of the line, in hertz.}
  \item{module}{The address of the module of the rack.}
  \item{dac}{The number of the DAC.}
  \item{resistance}{In ohms.}
  \item{line}{The line that drives.}
  \item{transmon}{For \code{crosstalk}, the transmon it reaches.}
  \item{phase}{In degrees.}
  \item{modules}{A list by slot of the module it has where the wiring would have another, as of
    \code{\link{twin_start}}.}
  \item{resonators}{A list by name of \code{resonator}s.}
  \item{couplers}{A list by name of \code{coupler}s.}
  \item{static_zz}{Whether there is a static ZZ interaction.}
  \item{noise_seed}{What the noise starts from.}
  \item{flux_phase_bins}{How finely the phase of a flux pulse is told apart.}
  \item{drives}{A list by the name of a transmon of its \code{connector}.}
  \item{feedlines}{A list of \code{feedline}s.}
  \item{fluxes}{A list by the name of a coupler of its \code{flux_line}.}
  \item{biases}{A list by the name of a coupler of its \code{bias_line}.}
  \item{crosstalk}{A list of \code{crosstalk}.}
  \item{synq}{The names of the clusters that a cable keeps in step.}
}
\value{
  A chip, a wiring, or a part of one.
}
