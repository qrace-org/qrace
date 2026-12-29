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

module Qrace::Control
  # Gives the inputs of a program to the library.
  module Input # :nodoc:
    # Gives one input: a truth value, a number, or an array of them, which holds an array for each row if it has several
    # dimensions.
    def self.add(options, name, value)
      dimensions = get_dimensions(value)
      values = flatten(value, dimensions, name)
      if values.all? { |one| [true, false].include?(one) }
        QraceControlLayer.conversion_options_add_bools(options, name, values, dimensions)
      elsif values.all?(Integer)
        QraceControlLayer.conversion_options_add_integers(options, name, values, dimensions)
      elsif values.all? { |one| one.is_a?(Numeric) && one.real? }
        QraceControlLayer.conversion_options_add_floats(options, name, values, dimensions)
      else
        raise ArgumentError, "the input `#{name}` must be of numbers, or of truth values: #{value.inspect}"
      end
    end

    # How many values there are in each dimension, by the first of each. One value has none.
    def self.get_dimensions(value)
      dimensions = []
      while value.is_a?(Array)
        dimensions << value.length
        value = value.first
      end
      dimensions
    end

    # The values, row by row.
    def self.flatten(value, dimensions, name)
      dimensions.reduce([value]) do |rows, length|
        unless rows.all? { |row| row.is_a?(Array) && row.length == length }
          raise ArgumentError, "the rows of the input `#{name}` differ in length: #{value.inspect}"
        end

        rows.flatten(1)
      end
    end

    private_class_method :get_dimensions, :flatten
  end
  private_constant :Input
end
