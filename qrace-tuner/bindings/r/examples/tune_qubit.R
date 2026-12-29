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

# Tunes a qubit of a chip on qrace-control's twin, and prints what each node found. It is run in the folder of a test chip,
# crates/tuner/tests/chips/two_transmons.

library(qrace.tuner)

# Prints what a node found of the qubit, or why it is not calibrated, once it has run.
print_progress <- function(progress) {
  run <- progress$run
  for (fits in run$fits) {
    for (name in names(fits)) {
      cat(run$node, ": ", name, " = ", fits[[name]]$value, "\n", sep = "")
    }
  }
  for (qubit in names(run$failures)) {
    cat(run$node, " failed for ", qubit, ": ", conditionMessage(run$failures[[qubit]]), "\n", sep = "")
  }
}

chip <- qrace.control::read_chip("chip.toml")
wiring <- qrace.control::read_wiring("wiring.toml")
twin <- qrace.control::twin_start(chip, wiring, cluster = "cluster0")

session <- session_open(
  qubits = "q06",
  device_config = read_device_config("device_config.toml"),
  hardware_config = read_hardware_config("hardware.json"),
  clusters = c(cluster0 = twin$cluster_address),
  node_config = read_node_config("node_config.toml")
)
runs <- session_tune(session, "rabi_oscillations", on_progress = print_progress)
cat(session_device_file(session))
close(session)
close(twin)
