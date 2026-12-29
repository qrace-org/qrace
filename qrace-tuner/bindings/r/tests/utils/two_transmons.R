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

# A chip of two qubits and a coupler, whose folder the tests run in.

# Starts a twin of the chip.
start_two_transmons <- function() {
  qrace.control::twin_start(
    qrace.control::read_chip("chip.toml"),
    qrace.control::read_wiring("wiring.toml"),
    cluster = "cluster0"
  )
}

# Opens a session on a cluster at an address, with what else `session_open` takes.
open_session <- function(address, qubits = "q06", ...) {
  session_open(
    qubits,
    read_device_config("device_config.toml"),
    read_hardware_config("hardware.json"),
    clusters = c(cluster0 = address),
    node_config = read_node_config("node_config.toml"),
    ...
  )
}

# Runs a test with a session on a twin of its own.
with_session <- function(run) {
  twin <- start_two_transmons()
  on.exit(close(twin))
  session <- open_session(twin$cluster_address)
  on.exit(close(session), add = TRUE, after = FALSE)
  run(session)
}
