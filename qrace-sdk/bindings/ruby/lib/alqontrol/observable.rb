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

module Alqontrol
  # A sum of Pauli strings, each times a number: what is asked of a state or of counts.
  class SparsePauliOp
    # Makes the sum of Pauli strings, each with the number it is multiplied by:
    # `SparsePauliOp.from_list([['ZZ', 1], ['XX', 0.5]])`. A string has a letter a qubit, `I`, `X`, `Y` or `Z`, and
    # qubit 0 is the last.
    def self.from_list(list)
      pairs = list.to_a
      other = pairs.find { |pair| !pair.is_a?(Array) || pair.length != 2 }
      raise ArgumentError, "a term is a Pauli string and its number, not #{other.inspect}" if other

      new(AlqontrolLayer.sparse_pauli_op_from_list(pairs.map(&:first), pairs.map(&:last)))
    end

    private_class_method :new

    # What the library knows the observable by.
    attr_reader :handle # :nodoc:

    def initialize(handle) # :nodoc:
      @handle = handle
    end

    # Counts the qubits the observable is on.
    def num_qubits = AlqontrolLayer.sparse_pauli_op_num_qubits(handle)

    # Lists the Pauli strings with their numbers, as `from_list` takes them.
    def to_list
      Array.new(AlqontrolLayer.sparse_pauli_op_get_term_count(handle)) do |index|
        term = AlqontrolLayer.sparse_pauli_op_get_term(handle, index)
        [term.label, term.coefficient]
      end
    end

    # Gives the memory of the observable back now, and not once nothing holds it.
    def close = handle.close
  end
end
