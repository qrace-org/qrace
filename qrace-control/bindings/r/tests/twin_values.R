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

# A chip and a wiring made of values, and a twin of several clusters, as tests/test_twin.py of the Python package.

library(qrace.control)
source("utils/checks.R")
source("utils/two_qubits.R")

make_chip <- function() {
  make_transmon <- function(frequency) transmon(frequency, -230e6, 25e6, 60e-6, 50e-6)
  make_resonator <- function(frequency) resonator(frequency, -1e6, frequency + 2e6, 0.5, 1e6, 2e4)
  chip(
    transmons = list(q0 = make_transmon(4.8e9), q1 = make_transmon(4.5e9)),
    resonators = list(q0 = make_resonator(6.5e9), q1 = make_resonator(6.7e9)),
    couplers = list(c01 = coupler(
      c("q0", "q1"), 7e9, -100e6, c(80e6, 80e6), 0.25,
      t1 = 20e-6, t2 = 20e-6, flux_offset = 0.2, flux_per_current = 20
    )),
    noise_seed = 7
  )
}

make_wiring <- function() {
  wiring(
    drives = list(q0 = connector("cluster", 2, 0), q1 = connector("cluster", 2, 1)),
    feedlines = list(feedline(
      c("q0", "q1"),
      source = connector("cluster", 4, 0, gain = -20),
      sink = connector("cluster", 4, 0),
      noise = 1e-3,
      delay = 100
    )),
    fluxes = list(c01 = flux_line(connector("cluster", 6, 0))),
    biases = list(c01 = bias_line("spi", 4, 1))
  )
}

test("a chip and a wiring are made of values", {
  made_chip <- to_json(make_chip())
  made_wiring <- to_json(make_wiring())

  stopifnot(grepl('"q1"', made_chip), grepl('"c01"', made_chip), grepl('"component": *"spi"', made_wiring))
  stopifnot(identical(to_json(parse_wiring(made_wiring, "json")), made_wiring))
  error <- get_error(wiring(drives = list(), feedlines = list(), synq = "a"))
  stopifnot(is_control_error(error, "invalid_input"))
  get_error(chip(transmons = list()))
})

test("a program runs on a twin of values", {
  instructions <- compile_two_qubits(one, repetitions = 5)
  twin <- twin_start(make_chip(), make_wiring(), seed = 7)
  cluster <- cluster_connect(twin$cluster_address)

  results <- cluster_run(cluster, instructions)

  close(cluster)
  close(twin)
  stopifnot(identical(names(twin$rack_addresses), "spi"), results$c$repetitions == 5)
})

test("a twin of two clusters listens on each", {
  plain <- to_json(read_wiring(get_path("wiring.toml")))
  # Its feed lines go to another cluster, which a cable keeps in step.
  moved <- gsub(
    '("(source|sink)": *\\{[^}]*"component": *)"cluster"', '\\1"readout"', plain
  )
  moved <- sub('"synq": *\\[[^]]*\\]', '"synq": ["cluster", "readout"]', moved)
  if (!grepl('"synq"', moved)) {
    moved <- sub("\\}\\s*$", ', "synq": ["cluster", "readout"]}', moved)
  }

  twin <- twin_start(
    read_chip(get_path("chip.toml")),
    parse_wiring(moved, "json"),
    other_clusters = list(readout = other_cluster())
  )

  has_readout_module <- function(address) {
    cluster <- cluster_connect(address)
    on.exit(close(cluster))
    4 %in% cluster_modules(cluster)$slot
  }
  stopifnot(identical(names(twin$other_cluster_addresses), "readout"))
  stopifnot(!has_readout_module(twin$cluster_address))
  stopifnot(has_readout_module(twin$other_cluster_addresses[["readout"]]))
  close(twin)
})
