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

# A circuit gives the same counts simulated and on qrace-control's twin of a chip.

library(qrace)
library(qrace.control)
source("../tests/utils/checks.R")

SHOTS <- 500
# The most shots that may differ: the gates and the readout are as good as a chip's.
MAX_DIFFERENCE <- SHOTS / 10
FOLDER <- "../../../examples/twin"
PROGRAMS <- c(
  "bell pair" = "h q[0]; cx q[0], q[1]; c = measure q;",
  "bell pair on the x axis" = "h q[0]; cx q[0], q[1]; h q; c = measure q;",
  "search" = "h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;",
  "gate on a measured bit" = "h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];"
)

# Fits a circuit to the chip, runs it there, and counts what it measured.
run_on_twin <- function(circuit) {
  device_file <- file.path(FOLDER, "device.json")
  device_config <- paste(readLines(device_file), collapse = "\n")
  fitted <- transpile(circuit, target_from_device_config(device_config))$circuit

  device <- read_device_config(device_file)
  hardware <- read_hardware_config(file.path(FOLDER, "hardware.json"))
  compiled <- compile_program(fitted$to_qasm(), device, hardware, repetitions = SHOTS)

  twin <- twin_start(read_chip(file.path(FOLDER, "chip.toml")), read_wiring(file.path(FOLDER, "wiring.toml")), seed = 7)
  on.exit(close(twin))
  cluster <- cluster_connect(twin$cluster_address)
  on.exit(close(cluster), add = TRUE, after = FALSE)
  results <- cluster_run(cluster, compiled$clusters$cluster)
  get_counts_of_shots(fitted, lapply(results, function(result) result$values))
}

# How many shots would have to be another value for the counts to be the same.
count_differing_shots <- function(counts, others) {
  values <- union(names(counts), names(others))
  get_count <- function(counts, value) if (value %in% names(counts)) counts[[value]] else 0
  differences <- vapply(values, function(value) abs(get_count(counts, value) - get_count(others, value)), numeric(1))
  sum(differences) / 2
}

for (name in names(PROGRAMS)) {
  test(paste("A", name, "is counted as it is simulated"), {
    program <- paste("include \"stdgates.inc\"; qubit[2] q; bit[2] c;", PROGRAMS[[name]])
    circuit <- quantum_circuit_from_qasm(program)

    simulated <- simulate(circuit, shots = SHOTS, seed = 1)$counts
    measured <- run_on_twin(circuit)

    stopifnot(sum(measured) == SHOTS, count_differing_shots(simulated, measured) <= MAX_DIFFERENCE)
  })
}
