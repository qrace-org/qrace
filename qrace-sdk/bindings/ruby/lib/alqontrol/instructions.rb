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
  # What an `if_else` asks of bits: whether the number they make, the first the lowest bit, is one of `values`.
  Condition = Data.define(:clbits, :values)

  # One thing a circuit does.
  #
  # `name` is that of a gate, or `gphase`, `measure`, `reset`, `barrier`, `delay`, `set_bit` or `if_else`. `params` are
  # the angles in radians, the seconds of a delay, or the 0 or 1 that a bit is set to. `qubits` has the controls of a gate
  # before its targets, and `clbits` the bits it writes, after those that an `if_else` reads. That one also has a
  # `condition`, which is nil for any other, and does `if_block` if it holds and `else_block` if not.
  Instruction = Data.define(:name, :params, :qubits, :clbits, :condition, :if_block, :else_block) do
    # Copies instructions out of the library, and frees what it has for them.
    def self.read_all(handle) # :nodoc:
      Array.new(AlqontrolLayer.instructions_get_count(handle)) { |index| read(handle, index) }
    ensure
      handle.close
    end

    def self.read(handle, index) # :nodoc:
      new(
        name: AlqontrolLayer.instructions_get_name(handle, index),
        params: AlqontrolLayer.instructions_get_params(handle, index),
        qubits: AlqontrolLayer.instructions_get_qubits(handle, index),
        clbits: AlqontrolLayer.instructions_get_clbits(handle, index),
        condition: read_condition(handle, index),
        if_block: read_all(AlqontrolLayer.instructions_get_if_block(handle, index)),
        else_block: read_all(AlqontrolLayer.instructions_get_else_block(handle, index))
      )
    end

    def self.read_condition(handle, index) # :nodoc:
      clbits = AlqontrolLayer.instructions_get_condition_clbits(handle, index)
      return nil if clbits.empty?

      Condition.new(clbits:, values: AlqontrolLayer.instructions_get_condition_values(handle, index))
    end

    private_class_method :read, :read_condition
  end
end
