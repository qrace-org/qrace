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

# A chip of two transmons, with what goes with it.

# Puts a qubit in 1 and reads it.
one <- '
  OPENQASM 3;
  include "stdgates.inc";
  qubit q;
  bit c;
  reset q;
  x q;
  c = measure q;
'

get_path <- function(file) {
  file.path("../../../crates/twin/twin/examples/data", file)
}

# Compiles a program into the instructions of its only cluster.
compile_two_qubits <- function(program, ...) {
  device <- read_device_config(get_path("device.json"))
  hardware <- read_hardware_config(get_path("hardware.json"))
  compile_program(program, device, hardware, ...)$clusters$cluster
}

start_two_qubits <- function(...) {
  twin_start(read_chip(get_path("chip.toml")), read_wiring(get_path("wiring.toml")), ...)
}

# Runs a program on a twin of its own.
run_on_twin <- function(program, repetitions) {
  instructions <- compile_two_qubits(program, repetitions = repetitions)
  twin <- start_two_qubits(seed = 7)
  on.exit(close(twin))
  cluster <- cluster_connect(twin$cluster_address)
  on.exit(close(cluster), add = TRUE, after = FALSE)
  cluster_run(cluster, instructions)
}
