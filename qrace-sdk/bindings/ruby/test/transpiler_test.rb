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

class TranspilerTest < Minitest::Test
  LINE = Alqontrol::Target.new(3, [[0, 1], [1, 2]], %w[rx ry rz cz])

  def test_a_target_says_what_it_is
    assert_equal [0, 1, 2], LINE.qubits
    assert_equal [[0, 1], [1, 2]], LINE.coupling_map
  end

  def test_a_circuit_is_fitted_and_measures_what_it_did
    circuit = Alqontrol::QuantumCircuit.new(3).h(0).cx(0, 1).cx(0, 2).measure_all

    fitted = Alqontrol.transpile(circuit, LINE)

    assert_equal %w[000 111], Alqontrol.simulate(fitted.circuit).get_counts.keys
    assert_empty fitted.circuit.count_ops.keys - %w[rx ry rz cz measure reset barrier]
    assert_equal [0, 1, 2], fitted.final_layout.sort
  end

  def test_a_circuit_starts_on_the_qubits_it_is_told_to_and_without_a_reset
    circuit = Alqontrol::QuantumCircuit.new(2).cz(0, 1)

    fitted = Alqontrol.transpile(circuit, LINE, initial_layout: [2, 1], should_reset_qubits: false)

    assert_equal [2, 1], fitted.initial_layout
    assert_equal({ 'cz' => 1 }, fitted.circuit.count_ops)
  end

  def test_a_layout_may_be_a_range
    fitted = Alqontrol.transpile(Alqontrol::QuantumCircuit.new(2).cz(0, 1), LINE, initial_layout: 1..2)

    assert_equal [1, 2], fitted.initial_layout
  end

  def test_a_level_there_is_not_is_refused
    assert_raises(Alqontrol::Error) { Alqontrol.transpile(Circuits.make_bell_pair, LINE, optimization_level: 4) }
    assert_raises(RangeError) { Alqontrol.transpile(Circuits.make_bell_pair, LINE, optimization_level: 256) }
  end
end
