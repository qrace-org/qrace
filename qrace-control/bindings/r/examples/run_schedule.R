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

# Compiles a schedule for a cluster, runs it and prints what each acquisition measured.
#
#   Rscript examples/run_schedule.R ADDRESS SCHEDULE HARDWARE [DEVICE]
#
# The schedule is a timed schedule. With a device configuration as a last argument it is a schedule of gates. The files
# of crates/interface/rust/examples/data are such: schedule.json or gates.json, hardware_config.json and
# device_config.yaml.

library(qrace.control)

arguments <- commandArgs(TRUE)
if (!length(arguments) %in% c(3, 4)) {
  stop("usage: run_schedule.R ADDRESS SCHEDULE HARDWARE [DEVICE]")
}
timed <- if (length(arguments) == 4) {
  compile_to_device(read_schedule(arguments[[2]]), read_device_config(arguments[[4]]))
} else {
  read_timed_schedule(arguments[[2]])
}
compiled <- compile_timed_schedule(timed, read_hardware_config(arguments[[3]]))
if (length(compiled$clusters) != 1) {
  stop("this example runs a schedule that uses exactly one cluster")
}

cluster <- cluster_connect(arguments[[1]])
results <- cluster_run(cluster, compiled$clusters[[1]])
for (label in names(results)) {
  cat(label, ": ", paste(results[[label]]$values, collapse = " "), "\n", sep = "")
}
close(cluster)
