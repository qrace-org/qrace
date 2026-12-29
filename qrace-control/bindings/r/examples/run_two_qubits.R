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

# Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster and counts what each
# bit measured.
#
#   Rscript examples/run_two_qubits.R ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...
#
# The arguments are the address of the cluster, the serial port of the rack, the address of its S4g module, the three
# files, such as the two_qubits ones of crates/interface/rust/examples/data, and a current in amperes for each DAC of
# the module from 0 up: the bias of the flux line of each qubit.

library(qrace.control)

SHOTS <- 1024
# A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
RAMP_RATE <- 10e-3
RAMP_STEP <- 0.1e-3

# Ramps each DAC of an S4g to its current. If one cannot be set, those before it are ramped back to what they were.
set_biases <- function(port, address, currents) {
  rack <- spi_rack_connect(port)
  on.exit(close(rack))
  spi_rack_add_module(rack, address, "s4g")
  previous <- numeric()
  tryCatch(
    for (dac in seq_along(currents) - 1) {
      spi_rack_set_ramp(rack, address, dac, RAMP_RATE, RAMP_STEP)
      previous <- c(previous, spi_rack_current(rack, address, dac))
      spi_rack_set_current(rack, address, dac, currents[[dac + 1]])
    },
    control_error = function(error) {
      for (dac in seq_along(previous) - 1) {
        spi_rack_set_current(rack, address, dac, previous[[dac + 1]])
      }
      stop(error)
    }
  )
  for (dac in seq_along(currents) - 1) {
    cat("flux bias ", dac, ": ", spi_rack_current(rack, address, dac), " A\n", sep = "")
  }
}

arguments <- commandArgs(TRUE)
if (!length(arguments) %in% 7:10) {
  stop("usage: run_two_qubits.R ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...")
}
currents <- as.numeric(arguments[-(1:6)])
if (anyNA(currents)) {
  stop("each CURRENT must be a number of amperes")
}

# Compile first: a program that cannot run changes no bias.
compiled <- compile_program(
  paste(readLines(arguments[[4]]), collapse = "\n"),
  read_device_config(arguments[[5]]),
  read_hardware_config(arguments[[6]]),
  repetitions = SHOTS
)
if (length(compiled$clusters) != 1) {
  stop("this example runs a program that uses exactly one cluster")
}

# Reach the cluster next: one that is not there changes no bias either.
cluster <- cluster_connect(arguments[[1]])
set_biases(arguments[[2]], as.numeric(arguments[[3]]), currents)
cat(SHOTS, "shots on", names(compiled$clusters), "\n")
results <- cluster_run(cluster, compiled$clusters[[1]])
for (label in names(results)) {
  result <- results[[label]]
  if (result$protocol != "thresholded_iq_integration") {
    cat(label, ": not a bit\n", sep = "")
    next
  }
  zeros <- sum(result$values == 0, na.rm = TRUE)
  ones <- sum(result$values == 1, na.rm = TRUE)
  cat(label, ": ", zeros, " zeros, ", ones, " ones, ", length(result$values) - zeros - ones, " not measured\n", sep = "")
}
close(cluster)
