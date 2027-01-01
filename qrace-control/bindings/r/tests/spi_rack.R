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

# A rack of the emulator, as tests/test_spirack.py of the Python package.

library(qrace.control)
source("utils/checks.R")
source("utils/emulator.R")

S4G <- 2
D5A <- 4

# One coupler, on the S4g, with a quick ramp.
SPI_CONFIG <- '
[q0_q1]
spi_module_number = 2
dac_name = "dac1"
ramp_rate = 1.0
ramp_max_step = 1e-3
'

# A rack with an S4g and a D5a, on the serial port that the emulator makes.
with_rack <- function(code) {
  emulator <- start_emulator("spirack")
  on.exit(emulator$stop())
  rack <- spi_rack_connect(emulator$address, timeout = 5)
  on.exit(close(rack), add = TRUE, after = FALSE)
  spi_rack_add_module(rack, S4G, "s4g")
  spi_rack_add_module(rack, D5A, "d5a")
  code(rack)
}

test("a current and a voltage are set and read back", with_rack(function(rack) {
  spi_rack_set_current(rack, S4G, 1, 12.5e-3)
  spi_rack_set_voltage(rack, D5A, 9, -1)

  stopifnot(abs(spi_rack_current(rack, S4G, 1) - 12.5e-3) < 1e-12)
  stopifnot(spi_rack_voltage(rack, D5A, 9) == -1)
  modules <- spi_rack_modules(rack)
  stopifnot(all(modules$address == c(S4G, D5A)), identical(modules$module_type, c("s4g", "d5a")))
}))

test("a coupler's current is set by its name", with_rack(function(rack) {
  spi_rack_add_couplers(rack, SPI_CONFIG)

  spi_rack_set_coupler_current(rack, "q0_q1", 1.5e-3)

  stopifnot(abs(spi_rack_coupler_current(rack, "q0_q1") - 1.5e-3) < 1e-6)
  stopifnot(spi_rack_coupler_current(rack, "q0_q1") == spi_rack_current(rack, S4G, 1))
  error <- get_error(spi_rack_set_coupler_current(rack, "q0_q1", 4e-3))
  stopifnot(is_control_error(error, "invalid_input"))
}))

test("the controller reports its version, temperature and batteries", with_rack(function(rack) {
  voltages <- spi_rack_battery_voltages(rack)

  stopifnot(spi_rack_firmware_version(rack) == "v1.0", spi_rack_temperature(rack) == 25)
  stopifnot(abs(voltages$positive - 6) < 2e-3, abs(voltages$negative + 6) < 2e-3)
}))

test("a span changes and keeps the value", with_rack(function(rack) {
  spi_rack_set_voltage(rack, D5A, 0, 1.5)
  spi_rack_set_span(rack, D5A, 0, "range_2v_bi")

  stopifnot(spi_rack_span(rack, D5A, 0) == "range_2v_bi", spi_rack_voltage(rack, D5A, 0) == 1.5)
  stopifnot(spi_rack_stepsize(rack, D5A, 0) == 4 / 2^18, spi_rack_span(rack, S4G, 0) == "range_max_bi")
  get_error(spi_rack_set_span(rack, D5A, 0, "span_2v_bi"))
}))

test("a ramp takes its time", with_rack(function(rack) {
  spi_rack_set_ramp(rack, D5A, 2, rate = 10, max_step = 0.1)

  elapsed <- system.time(spi_rack_set_voltage(rack, D5A, 2, 3))[["elapsed"]]

  stopifnot(elapsed >= 0.3, elapsed < 3)
  stopifnot(identical(spi_rack_ramp(rack, D5A, 2), list(rate = 10, max_step = 0.1)))
  stopifnot(is.null(spi_rack_ramp(rack, D5A, 3)))
  spi_rack_clear_ramp(rack, D5A, 2)
  stopifnot(is.null(spi_rack_ramp(rack, D5A, 2)))
}))

test("an interrupt stops a ramp where it is", with_rack(function(rack) {
  spi_rack_set_ramp(rack, D5A, 2, rate = 1, max_step = 0.01)
  interrupt_soon()

  set <- tryCatch(spi_rack_set_voltage(rack, D5A, 2, 3.5), interrupt = function(interrupt) "interrupted")

  reached <- spi_rack_voltage(rack, D5A, 2)
  stopifnot(identical(set, "interrupted"), reached > 0, reached < 3)
  spi_rack_clear_ramp(rack, D5A, 2)
  spi_rack_set_voltage(rack, D5A, 2, 0)
  stopifnot(spi_rack_voltage(rack, D5A, 2) == 0)
}))

test("every DAC goes to zero", with_rack(function(rack) {
  spi_rack_set_current(rack, S4G, 3, -20e-3)
  spi_rack_set_voltage(rack, D5A, 15, 3.5)
  spi_rack_set_dacs_zero(rack)

  stopifnot(spi_rack_current(rack, S4G, 3) == 0, spi_rack_voltage(rack, D5A, 15) == 0)
}))

test("what cannot be done is refused", with_rack(function(rack) {
  error <- get_error(spi_rack_set_voltage(rack, S4G, 0, 0))
  stopifnot(is_control_error(error, "invalid_input"))
  stopifnot(conditionMessage(error) == "invalid input: module 2 is an S4g, which outputs currents, not voltages")
  get_error(spi_rack_set_current(rack, -1, 0, 0))
  get_error(spi_rack_set_current(rack, S4G, 0, "much"))
  get_error(spi_rack_add_module(rack, 5, "s5g"))
  close(rack)
  get_error(spi_rack_temperature(rack))
  stopifnot(is_control_error(get_error(spi_rack_connect("/dev/qrace-control-no-such-port")), "connection"))
}))
