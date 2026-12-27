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

# Ready-made circuits: the parts that quantum algorithms are put together from.
module Alqontrol
  # Makes the quantum Fourier transform. Its `inverse` undoes it.
  def self.qft(num_qubits) = QuantumCircuit.wrap(AlqontrolLayer.qft(num_qubits))

  # Makes the circuit that finds how far `unitary` turns the phase of a state. The first `num_evaluation_qubits` qubits
  # are measured afterwards: the number they make, of 2 to the power of how many they are, is the part of a whole turn.
  # The qubits of the unitary follow them.
  def self.phase_estimation(num_evaluation_qubits, unitary)
    QuantumCircuit.wrap(AlqontrolLayer.phase_estimation(num_evaluation_qubits, unitary.handle))
  end

  # Makes what marks the values a search looks for, each written as a key of counts is, qubit 0 last:
  # `grover_oracle(['011'])`.
  def self.grover_oracle(marked_states) = QuantumCircuit.wrap(AlqontrolLayer.grover_oracle(marked_states.to_a))

  # Makes one step of Grover's search. The search starts from what `state_preparation` makes of qubits at 0, or from
  # every value alike if there is none.
  def self.grover_operator(oracle, state_preparation = nil)
    QuantumCircuit.wrap(AlqontrolLayer.grover_operator(oracle.handle, state_preparation&.handle))
  end

  # Works out how many steps of a search make a marked value most likely, where `num_solutions` of the values of
  # `num_qubits` qubits are marked and the search starts from every value alike.
  def self.optimal_num_iterations(num_solutions, num_qubits)
    AlqontrolLayer.optimal_num_iterations(num_solutions, num_qubits)
  end

  # Makes an ansatz for VQE, of real amplitudes: `ry` on each qubit, `reps` times followed by a layer of `cx` and `ry`
  # again. Its parameters are `theta_0` and on.
  #
  # `entanglement` says which qubits a layer ties together: `:linear`, each with the next; `:reverse_linear`, the same
  # with the last pair first, which does what `:full` does with fewer gates; `:circular`, the last with the first, and
  # then as `:linear`; or `:full`, each with every one after it.
  def self.real_amplitudes(num_qubits, entanglement = :reverse_linear, reps = 3)
    QuantumCircuit.wrap(AlqontrolLayer.real_amplitudes(num_qubits, entanglement, reps))
  end

  # Makes an ansatz as `real_amplitudes` does, with an `rz` on each qubit after each layer of `ry`.
  def self.efficient_su2(num_qubits, entanglement = :reverse_linear, reps = 3)
    QuantumCircuit.wrap(AlqontrolLayer.efficient_su2(num_qubits, entanglement, reps))
  end

  # Makes the ansatz of QAOA for a cost to make the least. Its parameters are `beta_0` and on, and then `gamma_0` and
  # on, `reps` of each.
  def self.qaoa_ansatz(cost_operator, reps = 1)
    QuantumCircuit.wrap(AlqontrolLayer.qaoa_ansatz(cost_operator.handle, reps))
  end

  # Makes the sum of two numbers: `b` becomes `a + b`. The registers are `a` and `b`, of `num_state_qubits` each,
  # `carry` and `helper`, of one each.
  def self.adder(num_state_qubits) = QuantumCircuit.wrap(AlqontrolLayer.adder(num_state_qubits))

  # Makes the product of two numbers: `product` becomes `a * b`. The registers are `a` and `b`, of `num_state_qubits`
  # each, `product`, twice as long, and `helper`, of one.
  def self.multiplier(num_state_qubits) = QuantumCircuit.wrap(AlqontrolLayer.multiplier(num_state_qubits))

  # Makes a given state of qubits at 0: `prepare_state([0.6, 0.8i])`. It has an amplitude for each value of the qubits,
  # as `Statevector#amplitudes` gives them.
  def self.prepare_state(amplitudes)
    state = amplitudes.map { |amplitude| AlqontrolLayer::Complex.new(re: amplitude.real, im: amplitude.imaginary) }
    QuantumCircuit.wrap(AlqontrolLayer.prepare_state(state))
  end
end
