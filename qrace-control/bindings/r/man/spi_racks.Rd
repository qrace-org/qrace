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

\name{spi_racks}
\alias{spi_racks}
\alias{spi_rack_connect}
\alias{spi_rack_firmware_version}
\alias{spi_rack_temperature}
\alias{spi_rack_battery_voltages}
\alias{spi_rack_add_module}
\alias{spi_rack_modules}
\alias{spi_rack_set_current}
\alias{spi_rack_current}
\alias{spi_rack_add_couplers}
\alias{spi_rack_set_coupler_current}
\alias{spi_rack_coupler_current}
\alias{spi_rack_set_voltage}
\alias{spi_rack_voltage}
\alias{spi_rack_set_span}
\alias{spi_rack_span}
\alias{spi_rack_stepsize}
\alias{spi_rack_set_ramp}
\alias{spi_rack_clear_ramp}
\alias{spi_rack_ramp}
\alias{spi_rack_set_dacs_zero}
\title{Set the currents and voltages of an SPI rack}
\description{
  Connects to an SPI rack of QuTech over its serial port and sets its S4g and D5a modules. R waits while a ramp
  goes. An interrupt, such as Ctrl+C, stops it, and the DAC stays at the step it is on.
}
\usage{
spi_rack_connect(port, timeout = 1)
spi_rack_firmware_version(rack)
spi_rack_temperature(rack)
spi_rack_battery_voltages(rack)
spi_rack_add_module(rack, address, module_type)
spi_rack_modules(rack)
spi_rack_set_current(rack, module, dac, current)
spi_rack_current(rack, module, dac)
spi_rack_add_couplers(rack, spi_config)
spi_rack_set_coupler_current(rack, coupler, current)
spi_rack_coupler_current(rack, coupler)
spi_rack_set_voltage(rack, module, dac, voltage)
spi_rack_voltage(rack, module, dac)
spi_rack_set_span(rack, module, dac, span)
spi_rack_span(rack, module, dac)
spi_rack_stepsize(rack, module, dac)
spi_rack_set_ramp(rack, module, dac, rate, max_step)
spi_rack_clear_ramp(rack, module, dac)
spi_rack_ramp(rack, module, dac)
spi_rack_set_dacs_zero(rack)
}
\arguments{
  \item{port}{The serial port of the rack, or where a twin has one.}
  \item{timeout}{In seconds.}
  \item{rack}{What \code{spi_rack_connect} gave.}
  \item{address}{The address of the module, from 1.}
  \item{module_type}{\code{"s4g"} or \code{"d5a"}.}
  \item{module}{The address of the module.}
  \item{dac}{The number of the DAC, from 0.}
  \item{current}{In amperes. A coupler's is within its \code{max_current}.}
  \item{spi_config}{The text of an \code{spi_config.toml}, which says the module, the DAC and the ramp of each
    coupler.}
  \item{coupler}{The name of a coupler in the SPI configuration.}
  \item{voltage}{In volts.}
  \item{span}{The range of the DAC, as \code{"range_max_bi"}.}
  \item{rate}{How fast it ramps, in amperes or volts a second.}
  \item{max_step}{The largest step of a ramp.}
}
\value{
  A connection, what was read, or the rack, invisibly.
}
