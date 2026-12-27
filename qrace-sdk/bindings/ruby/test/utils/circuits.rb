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

require 'minitest/autorun'
require 'alqontrol'

# Circuits that several tests start from, and what tests ask of one.
module Circuits
  # Makes a circuit that measures two entangled qubits.
  def self.make_bell_pair = Alqontrol::QuantumCircuit.new(2, 2).h(0).cx(0, 1).measure([0, 1], [0, 1])

  # Gives the values that the qubits of a circuit may have, each with how likely it is.
  def self.get_probabilities(circuit)
    likely = Alqontrol.get_statevector(circuit).probabilities_dict
    likely.select { |_, probability| probability > 1e-9 }.transform_values { |probability| probability.round(9) }
  end
end
