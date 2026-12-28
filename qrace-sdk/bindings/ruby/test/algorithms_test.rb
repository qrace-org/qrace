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

require_relative 'utils/circuits'

class AlgorithmsTest < Minitest::Test
  def test_a_phase_is_estimated
    turn = Alqontrol::QuantumCircuit.new(1).p(3.0 / 8 * 2 * Math::PI, 0)
    start = Alqontrol::QuantumCircuit.new(4).x(3)

    estimation = start.compose(Alqontrol.phase_estimation(3, turn))

    assert_equal({ '1011' => 1 }, Circuits.get_probabilities(estimation))
  end

  def test_a_search_finds_the_value_that_is_marked_from_either_start
    start = Alqontrol::QuantumCircuit.new(2).h(0).h(1)
    oracle = Alqontrol.grover_oracle(['10'])

    assert_equal 1, Alqontrol.optimal_num_iterations(1, 2)
    [Alqontrol.grover_operator(oracle), Alqontrol.grover_operator(oracle, start)].each do |step|
      assert_equal({ '10' => 1 }, Circuits.get_probabilities(start.compose(step)))
    end
  end

  def test_an_ansatz_is_as_in_qiskit_unless_told_otherwise
    cost = Alqontrol::SparsePauliOp.from_list([['IZZ', 1], ['ZZI', 1]])

    %i[real_amplitudes efficient_su2].each do |name|
      assert_equal Alqontrol.public_send(name, 3, :reverse_linear, 3).to_qasm, Alqontrol.public_send(name, 3).to_qasm
    end
    assert_equal %w[beta_0 gamma_0], Alqontrol.qaoa_ansatz(cost).parameters
  end

  def test_numbers_are_added_and_multiplied
    # a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
    numbers = Alqontrol::QuantumCircuit.new(4).x(0).x(1).x(3)

    sum = Alqontrol::QuantumCircuit.new(6).compose(numbers).compose(Alqontrol.adder(2))
    product = Alqontrol::QuantumCircuit.new(9).compose(numbers).compose(Alqontrol.multiplier(2))

    assert_equal({ '010111' => 1 }, Circuits.get_probabilities(sum))
    assert_equal({ '001101011' => 1 }, Circuits.get_probabilities(product))
  end

  def test_a_state_that_a_circuit_left_is_prepared_again
    state = Alqontrol.get_statevector(Alqontrol.prepare_state([0.6, 0.8i]))

    amplitudes = Alqontrol.get_statevector(Alqontrol.prepare_state(state.amplitudes)).amplitudes

    assert_in_delta 0, (amplitudes[0] - 0.6).abs, 1e-9
    assert_in_delta 0, (amplitudes[1] - 0.8i).abs, 1e-9
  end
end
