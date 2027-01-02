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
source(file.path(Sys.getenv("TESTS_DIR"), "utils/two_transmons.R"))

resonator <- "resonator_spectroscopy"
rabi_nodes <- c(resonator, "qubit_01_spectroscopy", "rabi_oscillations")

test("A qubit is tuned, and each node is told as it starts and ends", with_session(function(session) {
  told <- character()

  runs <- session_tune(session, "rabi_oscillations", on_progress = function(progress) {
    stopifnot(identical(progress$elements, "q06"))
    told <<- c(told, paste(if (is.null(progress$run)) "start" else "end", progress$node))
  })

  stopifnot(
    identical(names(runs), rabi_nodes),
    identical(told, as.vector(rbind(paste("start", rabi_nodes), paste("end", rabi_nodes)))),
    abs(runs$qubit_01_spectroscopy$fits$q06$frequency$value - 4.8e9) < 1e6,
    grepl("rabi_oscillations", to_json(session_device_state(session)), fixed = TRUE),
    grepl("defcal", session_device_file(session), fixed = TRUE)
  )
  printed <- capture.output(print(runs$rabi_oscillations))
  stopifnot(any(grepl("q06: amp180 = ", printed, fixed = TRUE)))
}))

test("What a node measured has a point of I and Q for each value of its axes", with_session(function(session) {
  dataset <- session_run_node(session, resonator)$dataset

  variable <- dataset$variables$yq06
  lengths <- vapply(variable$axes, function(name) length(dataset$axes[[name]]$values), integer(1))
  stopifnot(is.complex(variable$values), length(variable$values) == prod(lengths))
}))

test("The values of a variable are in the order of its axes", {
  variable <- list(axes = list("row", "column"), real = c(1, 2, 3, 4, 5, 6), imaginary = numeric(), attributes = "{}")
  axes <- list(row = list(values = c(0, 1)), column = list(values = c(0, 1, 2)))

  values <- qrace.tuner:::copy_variable(variable, axes)$values

  stopifnot(identical(values, rbind(c(1, 2, 3), c(4, 5, 6))))
})

test("What a session records is analysed to the same fits", {
  twin <- start_two_transmons()
  output <- tempfile("tuner")
  session <- open_session(twin$cluster_address, output = output)

  run <- session_run_node(session, resonator)

  folder <- dirname(list.files(output, "^dataset[.]json$", recursive = TRUE, full.names = TRUE))
  stopifnot(
    identical(read_dataset(folder)$variables$yq06$values, run$dataset$variables$yq06$values),
    identical(analyse(resonator, folder, "q06"), run$fits$q06)
  )
  close(session)
  close(twin)
  unlink(output, recursive = TRUE)
})

test("A session starts from what an earlier one found", {
  twin <- start_two_transmons()
  earlier <- open_session(twin$cluster_address)
  session_tune(earlier, resonator)
  state <- session_device_state(earlier)
  close(earlier)

  session <- open_session(twin$cluster_address, start = state)
  runs <- session_tune(session, "qubit_01_spectroscopy")

  stopifnot(identical(names(runs), "qubit_01_spectroscopy"))
  close(session)
  close(twin)
})

test("Nodes run in the order given", with_session(function(session) {
  nodes <- c(resonator, "qubit_01_spectroscopy", resonator)

  runs <- session_run_nodes(session, nodes)

  stopifnot(identical(names(runs), nodes))
}))

test("A stopped tune is an error, and the session goes on", with_session(function(session) {
  stop_once_run <- function(progress) {
    if (!is.null(progress$run)) {
      session_stop(session)
    }
  }

  error <- get_error(session_tune(session, "rabi_oscillations", on_progress = stop_once_run))

  stopifnot(is_tuner_error(error, "stopped"), !is.null(session_run_node(session, resonator)$fits$q06))
}))

test("An error in the callback ends the tune, and the session goes on", with_session(function(session) {
  error <- get_error(session_tune(session, "rabi_oscillations", on_progress = function(progress) stop("enough")))

  stopifnot(
    conditionMessage(error) == "enough",
    !is.null(session_run_node(session, resonator)$fits$q06)
  )
}))

test("Closing the session stops its tune", with_session(function(session) {
  error <- get_error(session_tune(session, "rabi_oscillations", on_progress = function(progress) close(session)))

  stopifnot(is_tuner_error(error, "stopped"))
}))

test("Another call while a tune runs is refused", with_session(function(session) {
  error <- get_error(session_tune(session, resonator, on_progress = function(progress) {
    session_run_node(session, resonator)
  }))

  stopifnot(is_tuner_error(error, "invalid_input"), grepl("in a tune", conditionMessage(error), fixed = TRUE))
}))

test("A node that is not known is refused", with_session(function(session) {
  error <- get_error(session_tune(session, "rabi"))

  stopifnot(is_tuner_error(error, "invalid_input"), grepl("rabi", conditionMessage(error), fixed = TRUE))
}))

test("A cluster that is not there is a connection error", {
  stopifnot(is_tuner_error(get_error(open_session("127.0.0.1:1")), "connection"))
})

test("A closed session is refused", with_session(function(session) {
  close(session)
  close(session)

  stopifnot(grepl("closed", conditionMessage(get_error(session_run_node(session, resonator)))))
}))

test("Wrong arguments are refused", {
  spi_config <- read_spi_config("spi_config.toml")

  stopifnot(
    grepl("`spi_port`", conditionMessage(get_error(open_session("127.0.0.1:1", spi_config = spi_config)))),
    grepl("must be a device config", conditionMessage(get_error(session_open("q06", 1, 2, c(cluster0 = "127.0.0.1")))))
  )
  for (timeout in list(0, -1, NA, Inf, "1", c(1, 2))) {
    error <- get_error(open_session("127.0.0.1:1", timeout = timeout))
    stopifnot(grepl("`timeout`", conditionMessage(error)))
  }
})

test("A program and a current beyond a limit fail before they are played or set", {
  twin <- start_two_transmons()
  run_limited <- function(limit, lower, node) {
    text <- sub(limit, lower, paste(readLines("limits.toml"), collapse = "\n"), fixed = TRUE)
    session <- open_session(
      twin$cluster_address,
      qubits = c("q06", "q07"),
      couplers = "q06_q07",
      spi_config = read_spi_config("spi_config.toml"),
      spi_port = twin$rack_addresses[["spi"]],
      limits = parse_limits(text, "toml")
    )
    on.exit(close(session))
    session_run_node(session, node)
  }

  within <- run_limited("readout = 1.0", "readout = 1.0", resonator)
  program <- get_error(run_limited("readout = 1.0", "readout = 0.01", resonator))
  current <- get_error(
    run_limited("max_current = 3e-3", "max_current = 1e-6", "resonator_spectroscopy_vs_current")
  )

  stopifnot(
    length(within$failures) == 0,
    is_tuner_error(program, "invalid_input"),
    grepl("max_amplitude", conditionMessage(program), fixed = TRUE),
    is_tuner_error(current, "invalid_input"),
    grepl("max_current", conditionMessage(current), fixed = TRUE)
  )
  close(twin)
})

test("A CZ is tuned, and the seed file of the backend holds it", {
  twin <- start_two_transmons()

  session <- open_session(
    twin$cluster_address,
    qubits = c("q06", "q07"),
    couplers = "q06_q07",
    spi_config = read_spi_config("spi_config.toml"),
    spi_port = twin$rack_addresses[["spi"]]
  )

  runs <- session_tune(session, "cz_local_phases")

  seed <- to_calibration_seed(session_device_state(session))
  stopifnot(
    identical(tail(names(runs), 1), "cz_local_phases"),
    length(runs$cz_local_phases$failures) == 0,
    grepl("defcal cz", session_device_file(session), fixed = TRUE),
    grepl("full_name = \"q06_q07\"[^[]*cz_pulse_duration_constant = ", seed)
  )
  close(session)
  close(twin)
})
