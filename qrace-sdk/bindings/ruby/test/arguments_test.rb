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

# An argument that cannot be right is refused by its name, before the library is called.
class ArgumentsTest < Minitest::Test
  def test_a_number_below_0_is_refused
    circuit = Alqontrol::QuantumCircuit.new(2, 2)

    assert_refused(RangeError, 'num_qubits') { Alqontrol::QuantumCircuit.new(-1) }
    assert_refused(RangeError, 'qubits') { circuit.h(-1) }
    assert_refused(RangeError, 'clbit') { circuit.measure(0, -1) }
    assert_refused(RangeError, 'qubits') { circuit.barrier(0, -1) }
    assert_refused(RangeError, 'num_ctrl_qubits') { circuit.control(-1) }
    assert_refused(RangeError, 'shots') { Alqontrol.simulate(circuit, shots: -1) }
    assert_refused(RangeError, 'num_state_qubits') { Alqontrol.adder(-1) }
    assert_equal 0, circuit.size
  end

  def test_what_is_no_whole_number_is_no_qubit
    circuit = Alqontrol::QuantumCircuit.new(2, 2)

    [nil, 0.5, '1'].each do |qubit|
      assert_refused(TypeError, 'qubits') { circuit.h(qubit) }
      assert_refused(TypeError, 'qubit') { circuit.measure(qubit, 0) }
    end
    assert_refused(TypeError, 'qubits') { circuit.rz(0, 0.5) }
    assert_equal 0, circuit.size
  end

  def test_a_text_is_no_number
    circuit = Alqontrol::QuantumCircuit.new(1)

    assert_refused(TypeError, 'params') { circuit.rx(nil, 0) }
    assert_refused(TypeError, 'params') { circuit.u('theta', nil, 0, 0) }
    assert_refused(TypeError, 'scale') { circuit.draw(:svg, scale: '2') }
  end

  def test_a_name_that_is_not_known_is_refused_with_those_that_are
    circuit = Circuits.make_bell_pair

    assert_refused(ArgumentError, ':light, :dark') { circuit.draw(:svg, theme: :blue) }
    assert_refused(ArgumentError, ':linear') { Alqontrol.real_amplitudes(2, :ring) }
    assert_refused(ArgumentError, ':text, :svg or :latex') { circuit.draw(:png) }
    assert_refused(ArgumentError, 'scale') { circuit.draw(:text, scale: 2) }
    assert_refused(ArgumentError, 'bitflip') { Alqontrol.simulate(circuit, noise: { bitflip: 0.1 }) }
    relaxation = { t1: 1, t2: 1 }
    assert_refused(ArgumentError, 'gate_seconds') { Alqontrol.simulate(circuit, noise: { relaxation: relaxation }) }
  end

  def test_a_pair_that_is_none_is_refused
    [[[1]], [[nil, 1]], [[0, 1, 2]], [0, 1]].each do |coupling_map|
      assert_refused(ArgumentError, 'a pair of qubits') { Alqontrol::Target.new(3, coupling_map, ['rz']) }
    end
    [[['ZZ', 1, 5]], [['ZZ']], ['ZZ']].each do |list|
      assert_refused(ArgumentError, 'a Pauli string and its number') { Alqontrol::SparsePauliOp.from_list(list) }
    end
  end

  def test_a_text_with_a_zero_character_is_refused
    assert_refused(ArgumentError, 'zero byte') { Alqontrol.format_qasm("qubit q;\0 h q;") }
  end

  private

  def assert_refused(error_class, words, &)
    assert_includes assert_raises(error_class, &).message, words
  end
end
