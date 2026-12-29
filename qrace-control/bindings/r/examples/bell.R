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

# Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it reads are in
# crates/twin/twin/examples/data, and are looked for where it is run.

library(qrace.control)

program <- '
  include "stdgates.inc";
  qubit[2] q;
  bit[2] c;
  reset q;
  h q[0];
  cx q[0], q[1];
  c = measure q;
'
device <- read_device_config("device.json")
hardware <- read_hardware_config("hardware.json")
compiled <- compile_program(program, device, hardware, repetitions = 200)

twin <- twin_start(read_chip("chip.toml"), read_wiring("wiring.toml"), seed = 7)
cluster <- cluster_connect(twin$cluster_address)
results <- cluster_run(cluster, compiled$clusters$cluster)
for (bit in names(results)) {
  result <- results[[bit]]
  cat(bit, "was 1 in", sum(result$values), "of", result$repetitions, "runs\n")
}
close(cluster)
close(twin)
