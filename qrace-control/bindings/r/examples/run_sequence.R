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

# Runs a sequence file on one sequencer of a cluster and prints what it acquired.
#
#   Rscript examples/run_sequence.R ADDRESS SLOT SEQUENCER SEQUENCE
#
# The sequence is such a file as crates/interface/rust/examples/data/sequence.json.

library(qrace.control)

arguments <- commandArgs(TRUE)
if (length(arguments) != 4) {
  stop("usage: run_sequence.R ADDRESS SLOT SEQUENCER SEQUENCE")
}
slot <- as.integer(arguments[[2]])
sequencer <- as.integer(arguments[[3]])
sequence <- read_sequence(arguments[[4]])

cluster <- cluster_connect(arguments[[1]])
identity <- cluster_identity(cluster)
cat("Connected to ", identity$manufacturer, " ", identity$model, " (firmware ", identity$firmware_version, ")\n", sep = "")
modules <- cluster_modules(cluster)
for (row in seq_len(nrow(modules))) {
  cat("  slot ", modules$slot[[row]], ": ", modules$model[[row]], "\n", sep = "")
}

cluster_upload_sequence(cluster, slot, sequencer, sequence)
cluster_arm_sequencer(cluster, slot, sequencer)
cluster_start_sequencer(cluster, slot, sequencer)
status <- cluster_wait_for_sequencer(cluster, slot, sequencer)
flags <- c(status$info_flags, status$warn_flags, status$err_flags)
cat("Sequencer ", sequencer, " in slot ", slot, ": ", status$state, " (", status$status, "), flags: ",
  paste(flags, collapse = ", "), "\n", sep = "")

if (modules$model[modules$slot == slot] == "cluster_qrm") {
  acquisitions <- cluster_acquisitions(cluster, slot, sequencer)
  for (name in names(acquisitions)) {
    bins <- acquisitions[[name]]$bins
    cat(name, ": path 0 ", paste(bins$path0, collapse = " "), ", path 1 ", paste(bins$path1, collapse = " "), "\n", sep = "")
  }
}
close(cluster)
