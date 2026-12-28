# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

library(rfqontrol)
source("utils/checks.R")
source("utils/two_qubits.R")

# Writes a file for a test, and removes it once the test is done with it.
with_file <- function(text, extension, use) {
  file <- tempfile(fileext = extension)
  on.exit(unlink(file))
  writeBin(text, file)
  use(file)
}

# Compiles a program that declares one input and waits for as long as it says.
compile_with_input <- function(declaration, delay, value) {
  program <- paste0("input ", declaration, "; qubit q; delay[", delay, "] q; bit c = measure q;")
  to_json(compile_two_qubits(program, inputs = list(value = value)))
}

test("A program is compiled for each cluster it runs on", {
  device <- read_device_config(get_path("device.json"))
  hardware <- read_hardware_config(get_path("hardware.json"))

  compiled <- compile_program(one, device, hardware)

  stopifnot(identical(names(compiled$clusters), "cluster"), length(compiled$generic) == 0)
})

test("A document is read the same from a file and from a text", {
  device <- read_device_config(get_path("device.json"))
  hardware <- read_hardware_config(get_path("hardware.json"))

  stopifnot(
    identical(to_json(parse_device_config(to_json(device))), to_json(device)),
    identical(to_json(parse_hardware_config(to_json(hardware), "yaml")), to_json(hardware)),
    grepl("ends in none of", conditionMessage(get_error(read_device_config("device.txt")))),
    grepl("there is no file", conditionMessage(get_error(read_device_config("missing.json"))))
  )
})

test("A file with a zero byte is refused, and not read up to it", {
  chip <- charToRaw(to_json(read_chip(get_path("chip.toml"))))

  with_file(c(chip, as.raw(0), charToRaw("garbage")), ".json", function(file) get_error(read_chip(file)))
})

test("A file with a byte order mark is read without it", {
  device <- to_json(read_device_config(get_path("device.json")))
  marked <- c(as.raw(c(0xEF, 0xBB, 0xBF)), charToRaw(device))

  read <- with_file(marked, ".JSON", function(file) to_json(read_device_config(file)))

  stopifnot(identical(read, device))
})

test("Instructions are read back from the JSON they are written as", {
  json <- to_json(compile_two_qubits(one))

  stopifnot(identical(to_json(parse_cluster_instructions(json)), json))
})

test("An input is a number, a truth value or an array", {
  expected <- compile_with_input("int value", "value * 100ns", 3L)
  table <- rbind(c(7, 1), c(2, 7))

  stopifnot(
    identical(compile_with_input("int value", "value * 100ns", 3), expected),
    identical(compile_with_input("float value", "value * 100ns", 3), expected),
    identical(compile_with_input("float value", "value * 200ns", 1.5), expected),
    identical(compile_with_input("duration value", "value", 3e-7), expected),
    identical(compile_with_input("bool value", "(1 + 2 * int(value)) * 100ns", TRUE), expected),
    identical(
      compile_with_input("array[int, 2] value", "(value[0] + value[1]) * 100ns", c(1, 2)),
      expected
    ),
    identical(
      compile_with_input("array[float, 2, 2] value", "(value[0, 1] + value[1, 0]) * 100ns", table),
      expected
    )
  )
})

test("An array of several dimensions is given row by row", {
  table <- rbind(c(1, 2), c(4, 8))

  first <- compile_with_input("array[int, 2, 2] value", "value[0, 1] * 100ns", table)

  stopifnot(identical(first, compile_with_input("int value", "value * 100ns", 2)))
})

test("A number too large to be whole for sure is a float", {
  large <- compile_with_input("float value", "value / 1e300 * 100ns", 1e300)

  stopifnot(identical(large, compile_with_input("float value", "value * 100ns", 1)))
})

test("An included file is given as its text", {
  program <- 'include "mine.inc"; qubit q; flip q; bit c = measure q;'
  file <- 'include "stdgates.inc"; gate flip a { x a; }'

  included <- compile_two_qubits(program, includes = list(mine.inc = file))

  written <- compile_two_qubits('include "stdgates.inc"; qubit q; x q; bit c = measure q;')
  stopifnot(identical(to_json(included), to_json(written)))
})

test("dt is as long as it is told to be", {
  in_steps <- compile_two_qubits("qubit q; delay[100dt] q; bit c = measure q;", time_step = 4e-9)

  in_time <- compile_two_qubits("qubit q; delay[400ns] q; bit c = measure q;")
  stopifnot(identical(to_json(in_steps), to_json(in_time)))
})

test("A mistake in a program is an error with where it is", {
  error <- get_error(compile_two_qubits("qubit q;\n\n  \u00a4"))

  stopifnot(is_rfqontrol_error(error, "invalid_input"), error$line == 3, error$column == 3)
})

test("A text in another encoding reaches the library as UTF-8", {
  latin <- iconv("qubit q; // \u00e5\n\u00a4", "UTF-8", "latin1")

  error <- get_error(compile_two_qubits(latin))

  stopifnot(is_rfqontrol_error(error, "invalid_input"), error$line == 2, error$column == 1)
})

test("A date, or another value with a class, is no input", {
  program <- "input int value; qubit q; if (value == 3) x q;"
  long_integer <- structure(3, class = "integer64")

  for (value in list(as.Date("1970-01-04"), as.difftime(3, units = "hours"), factor("3"), long_integer)) {
    error <- get_error(compile_two_qubits(program, inputs = list(value = value)))

    stopifnot(grepl("the input `value` must be of numbers", conditionMessage(error)))
  }
})

test("What cannot be used is refused", {
  stopifnot(is_rfqontrol_error(get_error(compile_two_qubits(one, max_operations = 1)), "unsupported"))
  get_error(compile_two_qubits(one, repetitions = -1))
  get_error(compile_two_qubits(one, repetitions = 1.5))
  get_error(compile_two_qubits(one, repetitions = NA))
  get_error(compile_two_qubits(one, max_operations = -1))
  for (inputs in list(list(3), setNames(list(3), NA), list(a = 1, a = 2))) {
    error <- get_error(compile_two_qubits(one, inputs = inputs))
    stopifnot(grepl("must have a name of its own", conditionMessage(error)))
  }
  get_error(compile_two_qubits(NULL))
  get_error(compile_program(one, "device.json", "hardware.json"))
})
