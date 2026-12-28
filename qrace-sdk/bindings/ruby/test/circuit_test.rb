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

require 'pathname'

require_relative 'utils/circuits'
require_relative 'utils/files'

class CircuitTest < Minitest::Test
  BRANCHING_PROGRAM = 'include "stdgates.inc"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];' \
                      ' c = measure q; d = measure q[0];' \
                      ' if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }'
  PARAMETRIC_PROGRAM = 'input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;'

  def test_registers_are_added_to_a_circuit_of_none
    circuit = Alqontrol::QuantumCircuit.new
    circuit.add_quantum_register(2, 'data').add_quantum_register(1, 'ancilla').add_classical_register(1, 'flag')

    assert_equal [make_register('data', 2), make_register('ancilla', 1)], circuit.qregs
    assert_equal [make_register('flag', 1)], circuit.cregs
    assert_equal [3, 1], [circuit.num_qubits, circuit.num_clbits]
  end

  def test_a_circuit_is_read_from_a_file
    circuit = Alqontrol::QuantumCircuit.from_qasm_file(Pathname(Files.get_path('examples/bell.qasm')))

    assert_equal Circuits.make_bell_pair.count_ops, circuit.count_ops
  end

  def test_a_mistake_in_a_program_is_raised_with_its_line_and_column
    error = assert_raises(Alqontrol::Error) { Alqontrol::QuantumCircuit.from_qasm("qubit q;\n\n  ¤") }

    assert_equal [:invalid_input, 3, 3], [error.kind, error.line, error.column]
    assert_includes error.message, "unexpected character '¤'"
  end

  def test_a_gate_on_a_qubit_the_circuit_lacks_is_refused_and_leaves_it_as_it_was
    circuit = Alqontrol::QuantumCircuit.new(2)

    error = assert_raises(Alqontrol::Error) { circuit.h(2) }

    assert_includes error.message, 'there is no qubit 2: the circuit has 2'
    assert_nil error.line
    assert_equal 0, circuit.size
  end

  def test_qubits_are_one_or_any_collection
    circuit = Alqontrol::QuantumCircuit.new(3, 3)
    circuit.measure(0, 2).measure(0..1, [1, 0]).delay(1, 0...3, :ns).barrier(0..1).barrier(0, 2)

    assert_includes circuit.to_qasm, "c[2] = measure q[0];\nc[1] = measure q[0];\nc[0] = measure q[1];"
    assert_includes circuit.to_qasm, "barrier q[0], q[1];\nbarrier q[0], q[2];"
    assert_equal 4, circuit.size
  end

  def test_lists_of_qubits_and_bits_that_differ_in_length_are_refused
    error = assert_raises(Alqontrol::Error) { Alqontrol::QuantumCircuit.new(2, 2).measure([0, 1], [0]) }

    assert_equal :invalid_input, error.kind
    assert_includes error.message, '2 qubits cannot be measured into 1 bits'
  end

  def test_a_circuit_lists_what_it_does
    crx, _, measurement, _, branch = Alqontrol::QuantumCircuit.from_qasm(BRANCHING_PROGRAM).instructions

    assert_equal ['crx_o0', [0.5], [1, 0], []], [crx.name, crx.params, crx.qubits, crx.clbits]
    assert_nil crx.condition
    assert_equal ['measure', [1], [1]], [measurement.name, measurement.qubits, measurement.clbits]
    assert_equal Alqontrol::Condition.new(clbits: [0, 1], values: [2]), branch.condition
    assert_equal %w[x if_else], branch.if_block.map(&:name)
    assert_equal ['h'], branch.else_block.map(&:name)
  end

  def test_the_blocks_of_a_branch_have_branches_of_their_own
    branch = Alqontrol::QuantumCircuit.from_qasm(BRANCHING_PROGRAM).instructions.last

    inner = branch.if_block.last

    assert_equal Alqontrol::Condition.new(clbits: [2], values: [1]), inner.condition
    assert_equal ['delay', [2.0]], [inner.if_block.first.name, inner.if_block.first.params]
  end

  def test_a_name_in_an_angle_is_a_new_parameter_of_the_circuit
    circuit = Alqontrol::QuantumCircuit.new(1).rx('2 * theta', 0).u('theta', Rational(1, 4), 'phi', 0)

    assert_equal %w[theta phi], circuit.parameters
    assert_includes circuit.to_qasm, "rx(2 * theta) q[0];\nU(theta, 0.25, phi) q[0];"
    error = assert_raises(Alqontrol::Error) { circuit.u('theta', Float::INFINITY, 0, 0) }
    assert_includes error.message, "'Infinity' is no angle"
  end

  def test_a_parameter_is_given_a_value_in_a_new_circuit
    circuit = Alqontrol::QuantumCircuit.from_qasm(PARAMETRIC_PROGRAM)

    assert_equal ['theta'], circuit.assign_parameters(phi: 0.5).parameters
    assert_equal ['theta'], circuit.assign_parameters({ 'phi' => 0.5 }).parameters
    assert_equal %w[theta phi], circuit.parameters
    error = assert_raises(Alqontrol::Error) { circuit.assign_parameters(lam: 1) }
    assert_includes error.message, "no input named 'lam'"
  end

  def test_a_copy_is_apart_from_its_circuit
    circuit = Circuits.make_bell_pair
    copies = [circuit.copy, circuit.dup, circuit.clone]
    program = circuit.to_qasm

    circuit.x(0)

    copies.each { |copy| assert_equal program, copy.to_qasm }
  end

  def test_a_circuit_made_of_others_leaves_them_as_they_are
    circuit = Alqontrol::QuantumCircuit.new(3).h(0)
    flip = Alqontrol::QuantumCircuit.new(1).x(0)

    composed = circuit.compose(flip.control, [2, 0]).compose(flip, 1)

    assert_includes composed.to_qasm, "h q[0];\ncx q[2], q[0];\nx q[1];"
    assert_equal 2, circuit.compose(circuit).size
    assert_equal [1, 1], [circuit.size, flip.num_qubits]
  end

  def test_a_circuit_that_is_closed_is_refused
    circuit = Alqontrol::QuantumCircuit.new(1)
    2.times { circuit.close }

    assert_raises(IOError) { circuit.h(0) }
    assert_raises(IOError) { Alqontrol.simulate(circuit) }
  end

  def test_a_program_is_formatted_and_converted
    assert_equal "qubit q;\nh q;\n", Alqontrol.format_qasm('qubit   q;h    q;')
    assert_equal "OPENQASM 3.0;\ninclude \"stdgates.inc\";",
                 Alqontrol.convert_qasm2("OPENQASM 2.0;\ninclude \"qelib1.inc\";")
  end

  private

  def make_register(name, size) = Alqontrol::Register.new(name: name, size: size)
end
