# This code is part of alqontrol.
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

# Builds a Bell pair, draws it, runs it and writes it as OpenQASM 3.

library(alqontrol)

circuit <- quantum_circuit(2, 2)
circuit$h(0)
circuit$cx(0, 1)
circuit$measure(c(0, 1), c(0, 1))

print(circuit)

result <- simulate(circuit, shots = 1000, seed = 7)
for (bits in names(result$counts)) {
  cat(bits, ": ", result$counts[[bits]], "\n", sep = "")
}

cat(circuit$to_qasm())
