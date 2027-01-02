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

module Qrace
  # Some qubits, or some bits, under one `name`: a program calls them that. There are `size` of them.
  Register = Data.define(:name, :size)

  # A quantum circuit, built with Qiskit's methods. It is an OpenQASM 3 program underneath.
  #
  # A qubit is a number, from 0 in the order the qubits were added, and so is a bit. Angles are in radians. What adds to
  # a circuit gives it back, so that calls can follow one another: `circuit.h(0).cx(0, 1)`.
  class QuantumCircuit
    # Reads an OpenQASM 3 program, or an OpenQASM 2 one. All of it is kept.
    def self.from_qasm(qasm) = wrap(QraceLayer.quantum_circuit_from_qasm(qasm))

    # Reads the program in a file, with the files it includes, which are read from beside it.
    def self.from_qasm_file(path) = wrap(QraceLayer.quantum_circuit_from_qasm_file(File.path(path)))

    # Makes a circuit of what the library has for one.
    def self.wrap(handle) # :nodoc:
      allocate.tap { |circuit| circuit.instance_variable_set(:@handle, handle) }
    end

    # What the library knows the circuit by.
    attr_reader :handle # :nodoc:

    # Makes a circuit of qubits in a register `q` and bits in a register `c`.
    def initialize(num_qubits = 0, num_clbits = 0)
      @handle = QraceLayer.quantum_circuit_new(num_qubits, num_clbits)
    end

    # Makes `dup` and `clone` give a circuit apart from this one, as `copy` does.
    def initialize_copy(other)
      super
      @handle = QraceLayer.quantum_circuit_copy(other.handle)
    end

    # Makes a circuit that is the same: a change to one is no change to the other.
    def copy = dup

    # Counts the qubits.
    def num_qubits = QraceLayer.quantum_circuit_num_qubits(handle)

    # Counts the bits.
    def num_clbits = QraceLayer.quantum_circuit_num_clbits(handle)

    # Lists the registers of qubits, in the order of their qubits.
    def qregs
      count = QraceLayer.quantum_circuit_get_qreg_count(handle)
      Array.new(count) { |index| read_register(QraceLayer.quantum_circuit_get_qreg(handle, index)) }
    end

    # Lists the registers of bits, in the order of their bits.
    def cregs
      count = QraceLayer.quantum_circuit_get_creg_count(handle)
      Array.new(count) { |index| read_register(QraceLayer.quantum_circuit_get_creg(handle, index)) }
    end

    # Lists the names of the parameters that have no value yet: the inputs of the program.
    def parameters
      count = QraceLayer.quantum_circuit_get_parameter_count(handle)
      Array.new(count) { |index| QraceLayer.quantum_circuit_get_parameter(handle, index) }
    end

    # Adds qubits under a name, numbered after the ones there are.
    def add_quantum_register(size, name)
      QraceLayer.quantum_circuit_add_quantum_register(handle, size, name)
      self
    end

    # Adds bits under a name, numbered after the ones there are.
    def add_classical_register(size, name)
      QraceLayer.quantum_circuit_add_classical_register(handle, size, name)
      self
    end

    # Applies the Hadamard gate.
    def h(qubit) = append('h', [], [qubit])

    # Applies the Pauli X gate: a bit flip.
    def x(qubit) = append('x', [], [qubit])

    # Applies the Pauli Y gate.
    def y(qubit) = append('y', [], [qubit])

    # Applies the Pauli Z gate: a phase flip.
    def z(qubit) = append('z', [], [qubit])

    # Applies the square root of Z.
    def s(qubit) = append('s', [], [qubit])

    # Applies the inverse of `s`.
    def sdg(qubit) = append('sdg', [], [qubit])

    # Applies the square root of `s`.
    def t(qubit) = append('t', [], [qubit])

    # Applies the inverse of `t`.
    def tdg(qubit) = append('tdg', [], [qubit])

    # Applies the square root of X.
    def sx(qubit) = append('sx', [], [qubit])

    # Applies the gate that does nothing.
    def id(qubit) = append('id', [], [qubit])

    # Applies a phase of `theta` on 1, and none on 0.
    def p(theta, qubit) = append('p', [theta], [qubit])

    # Rotates by `theta` about the x axis.
    def rx(theta, qubit) = append('rx', [theta], [qubit])

    # Rotates by `theta` about the y axis.
    def ry(theta, qubit) = append('ry', [theta], [qubit])

    # Rotates by `phi` about the z axis.
    def rz(phi, qubit) = append('rz', [phi], [qubit])

    # Applies any gate on one qubit, by its three angles: OpenQASM's `U`.
    def u(theta, phi, lam, qubit) = append('U', [theta, phi, lam], [qubit])

    # Applies X to the target if the control is 1: the CNOT gate.
    def cx(control, target) = append('cx', [], [control, target])

    # Applies Y to the target if the control is 1.
    def cy(control, target) = append('cy', [], [control, target])

    # Applies Z to the target if the control is 1.
    def cz(control, target) = append('cz', [], [control, target])

    # Applies the Hadamard gate to the target if the control is 1.
    def ch(control, target) = append('ch', [], [control, target])

    # Applies `p` to the target if the control is 1.
    def cp(theta, control, target) = append('cp', [theta], [control, target])

    # Applies `rx` to the target if the control is 1.
    def crx(theta, control, target) = append('crx', [theta], [control, target])

    # Applies `ry` to the target if the control is 1.
    def cry(theta, control, target) = append('cry', [theta], [control, target])

    # Applies `rz` to the target if the control is 1.
    def crz(theta, control, target) = append('crz', [theta], [control, target])

    # Applies Qiskit's `u` to the target, with a phase of `gamma` more, if the control is 1.
    def cu(theta, phi, lam, gamma, control, target) = append('cu', [theta, phi, lam, gamma], [control, target])

    # Makes two qubits change places.
    def swap(qubit1, qubit2) = append('swap', [], [qubit1, qubit2])

    # Applies X to the target if both controls are 1: the Toffoli gate.
    def ccx(control1, control2, target) = append('ccx', [], [control1, control2, target])

    # Makes two targets change places if the control is 1: the Fredkin gate.
    def cswap(control, target1, target2) = append('cswap', [], [control, target1, target2])

    # Applies a gate by its name: any above, another of `stdgates.inc`, or one the program defines.
    #
    # An angle is a number, or the text of an expression, `'2 * theta'`. A name in it that the program does not have is
    # a new parameter of the circuit. Every gate above takes an angle so.
    def append(name, angles, qubits)
      if angles.any?(String)
        QraceLayer.quantum_circuit_append_expressions(handle, name, write_angles(angles), get_list(qubits))
      else
        QraceLayer.quantum_circuit_append(handle, name, angles, get_list(qubits))
      end
      self
    end

    # Measures a qubit into a bit, or each qubit of a list into the bit at its place in the other:
    # `measure([0, 1], [0, 1])`. If one of a list cannot be measured, those before it are.
    def measure(qubits, clbits)
      qubits = get_list(qubits)
      clbits = get_list(clbits)
      if qubits.length != clbits.length
        message = "invalid input: #{qubits.length} qubits cannot be measured into #{clbits.length} bits"
        raise Error.new(:invalid_input, message)
      end

      qubits.zip(clbits) { |qubit, clbit| QraceLayer.quantum_circuit_measure(handle, qubit, clbit) }
      self
    end

    # Measures every qubit into a new register of bits, `meas`, after a barrier.
    def measure_all
      QraceLayer.quantum_circuit_measure_all(handle)
      self
    end

    # Puts a qubit back to 0.
    def reset(qubit)
      QraceLayer.quantum_circuit_reset(handle, qubit)
      self
    end

    # Puts a barrier on these qubits, or on all of them if none is given.
    def barrier(*qubits)
      QraceLayer.quantum_circuit_barrier(handle, qubits.flat_map { |qubit| get_list(qubit) })
      self
    end

    # Makes a qubit wait, or each of a list, or all of them for an empty list. A unit is `ns`, `us`, `ms` or `s`.
    def delay(duration, qubits, unit)
      QraceLayer.quantum_circuit_delay(handle, duration, get_list(qubits), unit.to_s)
      self
    end

    # Makes a circuit with these parameters given values: `assign_parameters(theta: 0.5)`. The others stay parameters,
    # and this circuit is not changed.
    def assign_parameters(values)
      names = values.keys.map(&:to_s)
      QuantumCircuit.wrap(QraceLayer.quantum_circuit_assign_parameters(handle, names, values.values))
    end

    # Makes a circuit of this one with another after it. Qubit n of the other is the n-th of `qubits`, and its bit n the
    # n-th of `clbits`: `compose(other, [2, 0])`. With none given, they are the first of this circuit's.
    def compose(other, qubits = [], clbits = [])
      composed = QraceLayer.quantum_circuit_compose(handle, other.handle, get_list(qubits), get_list(clbits))
      QuantumCircuit.wrap(composed)
    end

    # Makes the circuit that undoes this one: the inverse of each gate, the last first.
    def inverse = QuantumCircuit.wrap(QraceLayer.quantum_circuit_inverse(handle))

    # Makes the circuit that does what this one does where `num_ctrl_qubits` more qubits are all 1. They are its first
    # qubits, in a register `control`.
    def control(num_ctrl_qubits = 1)
      QuantumCircuit.wrap(QraceLayer.quantum_circuit_control(handle, num_ctrl_qubits))
    end

    # Makes the circuit that does this one `exponent` times, or its inverse if that is below 0.
    def power(exponent) = QuantumCircuit.wrap(QraceLayer.quantum_circuit_power(handle, exponent))

    # Counts the steps the circuit takes if operations on different qubits are done at once.
    def depth = QraceLayer.quantum_circuit_depth(handle)

    # Counts the gates, measurements, resets and delays of the circuit.
    def size = QraceLayer.quantum_circuit_size(handle)

    # Counts each operation of the circuit, by name.
    def count_ops = Counts.read(QraceLayer.quantum_circuit_count_ops(handle))

    # Lists what the circuit does: its loops are run, and its definitions opened down to the gates.
    def instructions = Instruction.read_all(QraceLayer.quantum_circuit_get_instructions(handle))

    # Writes the circuit as the text of an OpenQASM 3 program.
    def to_qasm = QraceLayer.quantum_circuit_to_qasm(handle)

    # Draws the circuit as `:text`, for a terminal, as `:svg`, for a page, or as `:latex`, for a paper.
    #
    # `fold` is the most characters a line has, 80 if left out, or for the others the most columns of the circuit a row
    # has, 25 if left out. -1 is for one row, however long. An SVG drawing also has a `width`, the most units a row is
    # wide, a `scale`, how many times its own size it is shown at, and a `theme`, `:light` or `:dark`.
    def draw(output = :text, **options)
      case output.to_sym
      when :text then draw_text(**options)
      when :svg then draw_svg(**options)
      when :latex then draw_latex(**options)
      else raise ArgumentError, "a circuit is drawn as :text, :svg or :latex, not as #{output.inspect}"
      end
    end

    # Draws the circuit as text, so that `puts circuit` shows it.
    def to_s = draw

    # Draws the circuit as SVG. A notebook of IRuby calls this to show it.
    def to_svg = draw(:svg)

    # Gives the memory of the circuit back now, and not once nothing holds it.
    def close = handle.close

    private

    def read_register(register) = Register.new(name: register.name, size: register.size)

    # Gives each angle as text, a number too.
    def write_angles(angles)
      angles.map { |angle| angle.is_a?(String) ? angle : QraceLayer.check_number(angle, 'params').to_s }
    end

    # Gives the numbers of a list, or of any other collection, such as a range. One number is a list of it.
    def get_list(numbers) = numbers.respond_to?(:each) ? numbers.to_a : [numbers]

    def draw_text(fold: nil)
      options = QraceLayer.draw_options_new
      QraceLayer.draw_options_set_fold(options, fold) unless fold.nil?
      QraceLayer.draw(handle, options)
    end

    def draw_svg(fold: nil, width: nil, scale: nil, theme: nil)
      options = QraceLayer.svg_options_new
      QraceLayer.svg_options_set_fold(options, fold) unless fold.nil?
      QraceLayer.svg_options_set_width(options, width) unless width.nil?
      QraceLayer.svg_options_set_scale(options, scale) unless scale.nil?
      QraceLayer.svg_options_set_theme(options, theme) unless theme.nil?
      QraceLayer.draw_svg(handle, options)
    end

    def draw_latex(fold: nil)
      options = QraceLayer.latex_options_new
      QraceLayer.latex_options_set_fold(options, fold) unless fold.nil?
      QraceLayer.draw_latex(handle, options)
    end
  end
end
