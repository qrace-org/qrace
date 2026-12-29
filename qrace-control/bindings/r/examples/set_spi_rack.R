# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

# Sets a current or a voltage on an SPI rack and reads it back.
#
#   Rscript examples/set_spi_rack.R PORT ADDRESS S4g|D5a DAC VALUE
#
# The arguments are the serial port, the address of the module, its type, the DAC and the value: amperes for an S4g,
# volts for a D5a.

library(qrace.control)

arguments <- commandArgs(TRUE)
if (length(arguments) != 5 || !arguments[[3]] %in% c("S4g", "D5a")) {
  stop("usage: set_spi_rack.R PORT ADDRESS S4g|D5a DAC VALUE")
}
address <- as.numeric(arguments[[2]])
module_type <- tolower(arguments[[3]])
dac <- as.numeric(arguments[[4]])
value <- as.numeric(arguments[[5]])
is_current <- module_type == "s4g"
unit <- if (is_current) "A" else "V"
get_value <- if (is_current) spi_rack_current else spi_rack_voltage
set_value <- if (is_current) spi_rack_set_current else spi_rack_set_voltage

rack <- spi_rack_connect(arguments[[1]])
cat("firmware ", spi_rack_firmware_version(rack), ", ", spi_rack_temperature(rack), " C\n", sep = "")
spi_rack_add_module(rack, address, module_type)
cat("span ", spi_rack_span(rack, address, dac), ", in steps of ", spi_rack_stepsize(rack, address, dac), " ", unit,
    "\n", sep = "")
before <- get_value(rack, address, dac)
set_value(rack, address, dac, value)
cat("dac ", dac, " of module ", address, ": ", before, " ", unit, " -> ", get_value(rack, address, dac), " ", unit,
    "\n", sep = "")
close(rack)
