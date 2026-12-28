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

require 'alqontrol'

circuit = Alqontrol::QuantumCircuit.new(2, 2)
circuit.h(0)
circuit.cx(0, 1)
circuit.measure([0, 1], [0, 1])

puts circuit.draw, ''

result = Alqontrol.simulate(circuit, shots: 1000, seed: 7)
result.get_counts.each { |bits, count| puts "#{bits}: #{count}" }

puts circuit.to_qasm
