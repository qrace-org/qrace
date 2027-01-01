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

spi_rack_connect <- function(port, timeout = 1) {
  handle <- qrace_control_spi_rack_connect(port, get_milliseconds(timeout))
  new_object("spi_rack", handle, ramp_control = qrace_control_spi_rack_get_ramp_control(handle))
}

close.qrace_control_spi_rack <- function(con, ...) {
  qrace_control_spi_rack_close(con$handle)
}

spi_rack_firmware_version <- function(rack) {
  qrace_control_spi_rack_get_firmware_version(get_rack_handle(rack))
}

spi_rack_temperature <- function(rack) {
  qrace_control_spi_rack_get_temperature(get_rack_handle(rack))
}

spi_rack_battery_voltages <- function(rack) {
  qrace_control_spi_rack_get_battery_voltages(get_rack_handle(rack))
}

spi_rack_add_module <- function(rack, address, module_type) {
  qrace_control_spi_rack_add_spi_module(get_rack_handle(rack), address, module_type)
  invisible(rack)
}

spi_rack_modules <- function(rack) {
  modules <- qrace_control_spi_rack_get_modules(get_rack_handle(rack))$modules
  data.frame(
    address = vapply(modules, function(module) module$address, numeric(1)),
    module_type = vapply(modules, function(module) module$module_type, character(1))
  )
}

spi_rack_set_current <- function(rack, module, dac, current) {
  handle <- get_rack_handle(rack)
  wait_for_ramp(rack, qrace_control_spi_rack_set_current(handle, module, dac, current))
  invisible(rack)
}

spi_rack_current <- function(rack, module, dac) {
  qrace_control_spi_rack_get_current(get_rack_handle(rack), module, dac)
}

spi_rack_add_couplers <- function(rack, spi_config) {
  qrace_control_spi_rack_add_couplers(get_rack_handle(rack), spi_config)
  invisible(rack)
}

spi_rack_set_coupler_current <- function(rack, coupler, current) {
  handle <- get_rack_handle(rack)
  wait_for_ramp(rack, qrace_control_spi_rack_set_coupler_current(handle, coupler, current))
  invisible(rack)
}

spi_rack_coupler_current <- function(rack, coupler) {
  qrace_control_spi_rack_get_coupler_current(get_rack_handle(rack), coupler)
}

spi_rack_set_voltage <- function(rack, module, dac, voltage) {
  handle <- get_rack_handle(rack)
  wait_for_ramp(rack, qrace_control_spi_rack_set_voltage(handle, module, dac, voltage))
  invisible(rack)
}

spi_rack_voltage <- function(rack, module, dac) {
  qrace_control_spi_rack_get_voltage(get_rack_handle(rack), module, dac)
}

# The library calls the range of a DAC its span.
spi_rack_set_span <- function(rack, module, dac, span) {
  if (!is.character(span) || length(span) != 1 || !startsWith(span, "range_")) {
    stop("`span` must be one of the ranges, as \"range_max_bi\"", call. = FALSE)
  }
  qrace_control_spi_rack_set_span(get_rack_handle(rack), module, dac, sub("range", "span", span, fixed = TRUE))
  invisible(rack)
}

spi_rack_span <- function(rack, module, dac) {
  sub("span", "range", qrace_control_spi_rack_get_span(get_rack_handle(rack), module, dac), fixed = TRUE)
}

spi_rack_stepsize <- function(rack, module, dac) {
  qrace_control_spi_rack_get_stepsize(get_rack_handle(rack), module, dac)
}

spi_rack_set_ramp <- function(rack, module, dac, rate, max_step) {
  qrace_control_spi_rack_set_ramp(get_rack_handle(rack), module, dac, rate, max_step)
  invisible(rack)
}

spi_rack_clear_ramp <- function(rack, module, dac) {
  qrace_control_spi_rack_clear_ramp(get_rack_handle(rack), module, dac)
  invisible(rack)
}

spi_rack_ramp <- function(rack, module, dac) {
  ramp <- qrace_control_spi_rack_get_ramp(get_rack_handle(rack), module, dac)
  if (ramp$rate == 0) NULL else ramp
}

spi_rack_set_dacs_zero <- function(rack) {
  handle <- get_rack_handle(rack)
  wait_for_ramp(rack, qrace_control_spi_rack_set_dacs_zero(handle))
  invisible(rack)
}

# Gives what `call` gives, which may ramp. An interrupt stops the ramp, and the DAC stays at the step it is on.
wait_for_ramp <- function(rack, call) {
  call_until_interrupted(C_watch_ramp, rack$ramp_control, call)
}

get_rack_handle <- function(rack) {
  check_object(rack, "spi_rack")$handle
}
