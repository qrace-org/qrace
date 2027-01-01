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

library(qrace.control)
source("utils/checks.R")
source("utils/two_qubits.R")

# A pulse that is read as a point of the IQ plane.
read_point <- '
  OPENQASM 3;
  defcalgrammar "openpulse";
  bit point;
  cal {
    port q0_res;
    frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
    @qrace.clock q0.ro
    frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
    play(q0_ro, constant(0.05, 1200ns));
    delay[100ns] q0_acquire;
    point = capture_v1(q0_acquire, 1us);
  }
'

test("A cluster says what it is and has", {
  twin <- start_two_qubits()
  cluster <- cluster_connect(twin$cluster_address)

  modules <- cluster_modules(cluster)

  stopifnot(
    cluster_identity(cluster)$manufacturer == "Qblox",
    identical(modules$slot, c(2, 4, 6)),
    modules$model[modules$slot == 4] == "cluster_qrm",
    modules$is_rf[modules$slot == 4]
  )
  close(cluster)
  close(twin)
})

test("A program runs from its start to its bits", {
  results <- run_on_twin(one, 50)

  stopifnot(
    identical(names(results), "c"),
    results$c$protocol == "thresholded_iq_integration",
    results$c$bin_mode == "append",
    results$c$repetitions == 50,
    results$c$kind == "thresholded",
    identical(results$c$values, rep(1, 50))
  )
})

test("A run is stopped while it is waited for", {
  instructions <- compile_two_qubits(one)
  twin <- start_two_qubits()
  cluster <- cluster_connect(twin$cluster_address)
  cluster_prepare(cluster, instructions)
  cluster_arm(cluster, instructions)
  # It runs until the sequencer that it synchronizes with, which is not started.
  cluster_start_sequencer(cluster, 2, 0)
  interrupt_soon()

  waited <- tryCatch(cluster_wait(cluster, instructions), interrupt = function(interrupt) "interrupted")

  stopifnot(identical(waited, "interrupted"), cluster_sequencer_status(cluster, 2, 0)$state == "stopped")
  stopifnot(identical(names(cluster_run(cluster, instructions)), "c"))
  close(cluster)
  close(twin)
})

test("Two entangled qubits measure the same nearly always", {
  program <- paste(readLines(get_path("bell.qasm")), collapse = "\n")

  results <- run_on_twin(program, 200)

  first <- results[["c[0]"]]$values
  second <- results[["c[1]"]]$values
  stopifnot(sum(first) >= 60, sum(first) <= 140, sum(first == second) >= 170)
})

test("Points of the IQ plane are the same on twins of one seed", {
  first <- run_on_twin(read_point, 4)
  second <- run_on_twin(read_point, 4)

  points <- first$point$values
  stopifnot(is.complex(points), length(points) == 4, all(points != 0), identical(first, second))
})

test("A slot has the module it is told to", {
  twin <- start_two_qubits(modules = list("8" = "qtm"))
  cluster <- cluster_connect(twin$cluster_address)

  modules <- cluster_modules(cluster)

  stopifnot(modules$model[modules$slot == 8] == "cluster_qtm")
  close(cluster)
  close(twin)
  get_error(start_two_qubits(modules = list("-1" = "qtm")))
  get_error(start_two_qubits(modules = list("8" = "qzz")))
})

test("A chip and its wiring are read and written", {
  chip <- read_chip(get_path("chip.toml"))
  wiring <- read_wiring(get_path("wiring.toml"))

  stopifnot(
    grepl('"transmons"', to_json(chip), fixed = TRUE),
    grepl('"drives"', to_json(wiring), fixed = TRUE),
    is_control_error(get_error(parse_chip("transmons = 3")), "invalid_input")
  )
})

test("A cluster that is closed or not there is refused", {
  twin <- start_two_qubits()
  cluster <- cluster_connect(twin$cluster_address)
  close(cluster)
  close(cluster)
  stopifnot(grepl("closed", conditionMessage(get_error(cluster_identity(cluster)))))

  close(twin)
  close(twin)
  error <- get_error(cluster_connect(twin$cluster_address, timeout = 1))
  stopifnot(is_control_error(error, "connection"))
})

test("A run with a wrong timeout does not touch the cluster", {
  instructions <- compile_two_qubits(one)
  twin <- start_two_qubits()
  cluster <- cluster_connect(twin$cluster_address)

  for (timeout in list(0, -1, 5e6, NA, "1", c(1, 2))) {
    get_error(cluster_run(cluster, instructions, timeout = timeout))
  }

  error <- get_error(cluster_results(cluster, instructions))
  stopifnot(grepl("were the instructions prepared?", conditionMessage(error), fixed = TRUE))
  close(cluster)
  close(twin)
})
