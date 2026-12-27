# This code is part of rfqontrol-tuner.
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

require 'json'

module RfqontrolTuner
  # What a sweep steps through: its `values`, and what more is known of it in `attributes`, a Hash.
  Axis = Data.define(:values, :attributes)

  # What was measured over the `axes` it names, of which `shape` has the lengths. Its `values` are numbers, or for I
  # and Q each a Complex, the last axis varying fastest. What more is known of it is in `attributes`, a Hash.
  Variable = Data.define(:axes, :shape, :values, :attributes)

  # What a node measured: its `axes` and `variables` by name, and in `attributes`, a Hash, what it was run with.
  Dataset = Data.define(:axes, :variables, :attributes)

  # Reads the dataset that a session with an output recorded in a folder.
  def self.read_dataset(folder)
    handle = RfqontrolTunerLayer.dataset_read(folder.to_s)
    Datasets.read(handle)
  ensure
    handle&.close
  end

  # Copies datasets out of the library.
  module Datasets # :nodoc:
    def self.read(handle)
      axes = read_axes(handle)
      Dataset.new(
        axes: axes,
        variables: read_variables(handle, axes),
        attributes: JSON.parse(RfqontrolTunerLayer.dataset_get_attributes(handle))
      )
    end

    # Gives each axis by its name.
    def self.read_axes(handle)
      found = Array.new(RfqontrolTunerLayer.dataset_get_axis_count(handle)) do |index|
        RfqontrolTunerLayer.dataset_get_axis(handle, index)
      end
      found.to_h { |axis| [axis.name, Axis.new(values: axis.values, attributes: JSON.parse(axis.attributes))] }
    end

    # Gives each variable by its name.
    def self.read_variables(handle, axes)
      found = Array.new(RfqontrolTunerLayer.dataset_get_variable_count(handle)) do |index|
        RfqontrolTunerLayer.dataset_get_variable(handle, index)
      end
      found.to_h { |variable| [variable.name, read_variable(variable, axes)] }
    end

    def self.read_variable(variable, axes)
      is_complex = !variable.imaginary.empty?
      Variable.new(
        axes: variable.axes,
        shape: variable.axes.map { |axis| axes.fetch(axis).values.length },
        values: is_complex ? variable.real.zip(variable.imaginary).map { |i, q| Complex(i, q) } : variable.real,
        attributes: JSON.parse(variable.attributes)
      )
    end

    private_class_method :read_axes, :read_variables, :read_variable
  end
  private_constant :Datasets
end
