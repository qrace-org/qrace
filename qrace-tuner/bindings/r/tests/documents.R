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

library(qrace.tuner)
source(file.path(Sys.getenv("TESTS_DIR"), "utils/checks.R"))

recorded <- "../../data/resonator_spectroscopy/20240904-151511-375"

test("Each configuration reads its file, and what it writes", {
  device <- to_json(read_device_config("device_config.toml"))
  node <- to_json(read_node_config("node_config.toml"))
  hardware <- to_json(read_hardware_config("hardware.json"))
  spi <- to_json(read_spi_config("spi_config.toml"))
  limits <- to_json(read_limits("limits.toml"))

  stopifnot(
    identical(to_json(parse_device_config(device)), device),
    identical(to_json(parse_node_config(node)), node),
    identical(to_json(parse_hardware_config(hardware)), hardware),
    identical(to_json(parse_spi_config(spi)), spi),
    identical(to_json(parse_limits(limits)), limits),
    grepl("q06_q07", spi, fixed = TRUE)
  )
})

test("A configuration with a mistake is refused, saying what it is", {
  error <- get_error(parse_device_config("[device]\nnme = 'chip'", "toml"))

  stopifnot(is_tuner_error(error, "invalid_input"), grepl("nme", conditionMessage(error), fixed = TRUE))
})

test("A file that is missing, or says no format, is refused", {
  stopifnot(
    grepl("there is no file", conditionMessage(get_error(read_device_config("missing.toml")))),
    grepl("ends in none of", conditionMessage(get_error(read_device_config("chip.txt"))))
  )
})

test("A recorded dataset is read and analysed", {
  dataset <- read_dataset(recorded)
  fits <- analyse("resonator_spectroscopy", recorded, "q06")

  for (variable in dataset$variables) {
    lengths <- vapply(variable$axes, function(name) length(dataset$axes[[name]]$values), integer(1))
    stopifnot(length(variable$values) == prod(lengths))
  }
  stopifnot(length(dataset$variables) > 0, fits$frequency$value > 6e9)
})

test("A dataset that is not there is refused", {
  stopifnot(is_tuner_error(get_error(read_dataset("missing")), "io"))
})
