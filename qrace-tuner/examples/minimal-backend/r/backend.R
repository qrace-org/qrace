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

# A minimal quantum backend: calibrates a chip, and runs OpenQASM 3 programs sent to it over HTTP.
#
#     Rscript backend.R CHIP_FOLDER [PORT] [CLUSTER_ADDRESS SPI_PORT]
#
# Without the address of a cluster and the port of the SPI rack that biases the coupler, it starts a twin of the chip.
# R does one thing at a time, so a job is done before the request for it is answered. Its server can be reached from the
# network, as R cannot listen on this computer alone.

library(qrace.tuner)

QUBITS <- c("q06", "q07")
COUPLERS <- "q06_q07"
CLUSTER <- "cluster0"
LAST_NODE <- "cz_local_phases"
READOUT_SHOTS <- 200
UNMEASURED <- "a program must measure each bit of c"
MONTH <- 30 * 24 * 3600
REQUEST_TIMEOUT <- 10
EMPTY_DEVICE <- '{"name": "chip", "elements": {}, "edges": {}}'
HEADER <- 'OPENQASM 3;\ndefcalgrammar "openpulse";\ninclude "device.inc";\n'
READ_ZEROS <- "bit[2] c; reset $0; reset $1; c[0] = measure $0; c[1] = measure $1;"
READ_ONES <- "bit[2] c; reset $0; reset $1; x $0; x $1; c[0] = measure $0; c[1] = measure $1;"
REASONS <- c("200" = "OK", "201" = "Created", "202" = "Accepted", "400" = "Bad Request", "404" = "Not Found")

# Reads what is known of the chip before it is calibrated.
new_device <- function(folder, address, spi_port) {
  list(
    address = address,
    spi_port = spi_port,
    device_config = read_device_config(file.path(folder, "device_config.toml")),
    node_config = read_node_config(file.path(folder, "node_config.toml")),
    spi_config = read_spi_config(file.path(folder, "spi_config.toml")),
    tuner_hardware = read_hardware_config(file.path(folder, "hardware.json")),
    hardware = qrace.control::read_hardware_config(file.path(folder, "hardware.json")),
    properties = "{}",
    calibrations = ""
  )
}

# Tunes the qubits and their CZ, then the readout that tells a 0 from a 1, and gives the device with what was found.
calibrate <- function(device) {
  session <- session_open(
    qubits = QUBITS,
    couplers = COUPLERS,
    device_config = device$device_config,
    hardware_config = device$tuner_hardware,
    clusters = setNames(device$address, CLUSTER),
    node_config = device$node_config,
    spi_config = device$spi_config,
    spi_port = device$spi_port
  )
  on.exit(close(session))
  session_tune(session, LAST_NODE)
  device$properties <- to_json(session_device_state(session))
  device$calibrations <- session_device_file(session)
  calibrate_readout(device)
}

# Gives the device calibrated, or as it was if that fails.
try_calibrate <- function(device) {
  tryCatch(calibrate(device), error = function(error) {
    message("a calibration failed: ", conditionMessage(error))
    device
  })
}

# Has each `measure` give a bit, by the line halfway between the points of 0 and of 1.
calibrate_readout <- function(device) {
  zeros <- run_program(device, paste0(HEADER, READ_ZEROS), READOUT_SHOTS)
  ones <- run_program(device, paste0(HEADER, READ_ONES), READOUT_SHOTS)
  for (index in seq_along(QUBITS)) {
    zero <- mean(zeros[[index]])
    one <- mean(ones[[index]])
    rotation <- -Arg(one - zero)
    threshold <- Re((zero + one) / 2 * exp(1i * rotation))
    device$calibrations <- set_threshold(device$calibrations, index - 1, rotation, threshold)
  }
  device
}

# Runs a program, and gives what it measured into each bit of its register `c`.
run_program <- function(device, program, shots) {
  compiled <- qrace.control::compile_program(
    program,
    qrace.control::parse_device_config(EMPTY_DEVICE),
    device$hardware,
    repetitions = shots,
    includes = list(device.inc = device$calibrations)
  )
  cluster <- qrace.control::cluster_connect(device$address)
  on.exit(close(cluster))
  results <- qrace.control::cluster_run(cluster, compiled$clusters[[CLUSTER]])
  labels <- sprintf("c[%d]", seq_along(results) - 1)
  if (length(results) == 0 || !all(labels %in% names(results))) {
    stop(UNMEASURED)
  }
  lapply(labels, function(label) results[[label]]$values)
}

# Serves the chip that the command line names.
main <- function(folder, port = "8000", address = NULL, spi_port = NULL) {
  if (is.null(address)) {
    chip <- qrace.control::read_chip(file.path(folder, "chip.toml"))
    wiring <- qrace.control::read_wiring(file.path(folder, "wiring.toml"))
    twin <- qrace.control::twin_start(chip, wiring, cluster = CLUSTER)
    on.exit(close(twin))
    address <- twin$cluster_address
    spi_port <- twin$rack_addresses[["spi"]]
  }
  serve(try_calibrate(new_device(folder, address, spi_port)), as.integer(port))
}

# Answers requests until the program is stopped.
serve <- function(device, port) {
  backend <- new.env()
  backend$device <- device
  backend$jobs <- character()
  server <- serverSocket(port)
  cat("listening on http://localhost:", port, "\n", sep = "")
  repeat {
    client <- socketAccept(server, blocking = TRUE, open = "r+b", timeout = MONTH)
    socketTimeout(client, REQUEST_TIMEOUT)
    tryCatch(handle(backend, client), error = function(error) message("a request failed: ", conditionMessage(error)))
    close(client)
  }
}

# Reads a request, and sends the answer to it, as JSON.
handle <- function(backend, client) {
  request <- strsplit(readLines(client, 1), " ")[[1]]
  length <- 0
  while (nzchar(header <- readLines(client, 1))) {
    if (grepl("^content-length:", header, ignore.case = TRUE)) {
      length <- as.integer(sub("^[^:]*:", "", header))
    }
  }
  body <- if (length > 0) readChar(client, length, useBytes = TRUE) else ""
  Encoding(body) <- "UTF-8"
  reply <- answer(backend, request[1], request[2], body)
  head <- c(
    paste("HTTP/1.1", reply$status, REASONS[[as.character(reply$status)]]),
    "Content-Type: application/json",
    paste("Content-Length:", nchar(reply$json, "bytes")),
    "Connection: close"
  )
  writeChar(paste0(paste0(head, "\r\n", collapse = ""), "\r\n", reply$json), client, eos = NULL, useBytes = TRUE)
}

# Gives the status of the answer to a request, and its JSON.
answer <- function(backend, method, target, body) {
  path <- sub("[?].*", "", target)
  route <- paste(method, path)
  id <- if (grepl("^GET /jobs/[0-9]+$", route)) as.numeric(basename(path)) else Inf
  if (route == "POST /jobs") {
    shots <- if (grepl("[?&]shots=", target)) sub(".*[?&]shots=([^&]*).*", "\\1", target) else "1000"
    if (!grepl("^[0-9]+$", shots)) {
      return(list(status = 400, json = to_error(paste("shots is no number:", shots))))
    }
    return(list(status = 201, json = run_job(backend, body, as.integer(shots))))
  }
  if (route == "POST /recalibration/init") {
    backend$device <- try_calibrate(backend$device)
    return(list(status = 202, json = '{"status": "pending"}'))
  }
  if (route == "GET /health") {
    return(list(status = 200, json = '{"status": "ok"}'))
  }
  if (route == "GET /dynamic-properties") {
    return(list(status = 200, json = backend$device$properties))
  }
  if (id < length(backend$jobs)) {
    return(list(status = 200, json = backend$jobs[[id + 1]]))
  }
  list(status = 404, json = to_error(paste("there is no", path)))
}

# Runs a program, and keeps its counts, or why it has none. Gives the job, as JSON.
run_job <- function(backend, program, shots) {
  id <- length(backend$jobs)
  job <- tryCatch(
    {
      counts <- count_bits(run_program(backend$device, program, shots))
      pairs <- sprintf('"%s": %d', names(counts), counts)
      sprintf('{"job_id": %d, "status": "successful", "counts": {%s}}', id, paste(pairs, collapse = ", "))
    },
    error = function(error) {
      sprintf('{"job_id": %d, "status": "failed", "error": %s}', id, to_text(conditionMessage(error)))
    }
  )
  backend$jobs <- c(backend$jobs, job)
  job
}

# Has a qubit's readout turned, and compared with a threshold, by the cluster itself.
set_threshold <- function(calibrations, qubit, rotation, threshold) {
  capture <- sprintf("capture_v1\\((q%d_acquire, \\w+)\\)", as.integer(qubit))
  sub(capture, sprintf("capture_v2(\\1, %.17g, %.17g)", rotation, threshold), calibrations)
}

# Counts the shots of each outcome. Bit 0 is the last character, as in Qiskit.
count_bits <- function(bits) {
  table(do.call(paste0, rev(bits)))
}

# Gives an error as JSON.
to_error <- function(text) {
  sprintf('{"error": %s}', to_text(text))
}

# Gives a text as JSON has it.
to_text <- function(text) {
  text <- gsub("\\", "\\\\", text, fixed = TRUE)
  text <- gsub('"', '\\"', text, fixed = TRUE)
  paste0('"', gsub("[[:cntrl:]]", " ", text), '"')
}

do.call(main, as.list(commandArgs(trailingOnly = TRUE)))
