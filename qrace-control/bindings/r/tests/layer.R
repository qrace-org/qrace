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

# What the generated layer does that the package does not show.

library(qrace.control)
source("utils/checks.R")
source("utils/two_qubits.R")

layer <- asNamespace("qrace.control")

test("The library that is loaded says the version of its source", {
  stopifnot(identical(layer$qrace_control_get_version(), layer$QRACE_CONTROL_VERSION))
  stopifnot(identical(layer$qrace_twin_get_version(), layer$QRACE_TWIN_VERSION))
})

test("A handle that is freed is refused, and may be freed again", {
  options <- layer$qrace_control_conversion_options_new()
  layer$qrace_control_conversion_options_free(options)
  layer$qrace_control_conversion_options_free(options)

  error <- get_error(layer$qrace_control_conversion_options_set_time_step(options, 1e-9))

  stopifnot(grepl("closed", conditionMessage(error)))
})

test("A handle of another kind is refused", {
  options <- layer$qrace_control_conversion_options_new()

  get_error(layer$qrace_control_device_config_to_json(options))
  get_error(layer$qrace_control_device_config_to_json("device"))
  get_error(layer$qrace_control_device_config_to_json(NULL))
})

test("A date, a factor or a number of a class is no number", {
  options <- layer$qrace_control_conversion_options_new()
  long_integer <- structure(1, class = "integer64")

  for (value in list(as.Date("2026-01-01"), factor("1"), long_integer, Sys.time())) {
    error <- get_error(layer$qrace_control_conversion_options_set_time_step(options, value))

    stopifnot(grepl("must be a number", conditionMessage(error)))
  }
})

test("A handle that a session saved is refused in the next", {
  file <- tempfile()
  saveRDS(layer$qrace_control_conversion_options_new(), file)

  options <- readRDS(file)

  get_error(layer$qrace_control_conversion_options_set_time_step(options, 1e-9))
})

test("Results are given back to the library, without the arrays they do not have", {
  results <- list(
    layer$QraceControlAcquisitionResult(
      label = "c",
      protocol = "thresholded_iq_integration",
      bin_mode = "append",
      repetitions = 2,
      kind = "thresholded",
      values = c(0, 1)
    )
  )
  program <- "output bit c; qubit q; c = measure q;"

  outputs <- layer$qrace_control_compute_outputs(program, NULL, results, 2)

  output <- layer$qrace_control_outputs_get(outputs, 0)
  stopifnot(output$name == "c", identical(output$bools, c(FALSE, TRUE)))
  results[[1]]$imaginary <- c(1, 2, 3)
  error <- get_error(layer$qrace_control_compute_outputs(program, NULL, results, 2))
  stopifnot(grepl("differ in length: 2 and 3", conditionMessage(error)))
})

test("Memory does not grow with what is made and let go of", {
  get_memory <- function() {
    status <- readLines("/proc/self/status")
    as.numeric(gsub("[^0-9]", "", grep("^VmRSS", status, value = TRUE)))
  }
  make_many <- function() {
    for (index in 1:300) {
      compile_two_qubits(one)
      get_error(compile_two_qubits("qubit q;\n\n  !"))
    }
    invisible(gc())
  }
  make_many()
  before <- get_memory()

  make_many()

  stopifnot(get_memory() - before < 20000)
})
