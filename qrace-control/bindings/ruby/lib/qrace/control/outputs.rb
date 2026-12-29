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
  # An `output` variable of a program: its `kind`, `:bool`, `:int`, `:uint`, `:float`, `:angle` or `:bit`; the
  # `width` in bits it is declared with, or nil; its `shape`, empty for one value; and its `values`, repetition by
  # repetition.
  OutputResult = Data.define(:kind, :width, :shape, :values)

  # Works out the `output` variables of a program from the results of a run of it, and gives each OutputResult by
  # its name. The arguments are those the program was compiled with.
  def self.compute_outputs(program, results, repetitions, inputs: {}, includes: {}, time_step: nil, device: nil,
                           loop_strategy: nil)
    options = make_options(inputs, includes, time_step, nil, loop_strategy)
    QraceControlLayer.conversion_options_set_device(options, device.handle) if device
    measured = results.map { |label, result| Results.write(label, result) }
    outputs = QraceControlLayer.compute_outputs(program, options, measured, repetitions)
    Array.new(QraceControlLayer.outputs_get_count(outputs)) do |index|
      output = QraceControlLayer.outputs_get(outputs, index)
      [output.name, read_output(output)]
    end.to_h
  ensure
    outputs&.close
    options&.close
  end

  # Joins the bits of a register of the results into one number for each repetition: bit `k` of it is what
  # `register[k]` was measured as.
  def self.join_bits(results, register)
    measured = results.map { |label, result| Results.write(label, result) }
    numbers = QraceControlLayer.qblox_join_bits(measured, register)
    QraceControlLayer.numbers_get(numbers)
  ensure
    numbers&.close
  end

  def self.read_output(output)
    values = case output.output_type
             when :bool, :bit then output.bools
             when :int, :uint then output.integers
             else output.floats
             end
    width = output.width.nonzero?
    OutputResult.new(kind: output.output_type, width: width, shape: output.shape, values: values)
  end

  private_class_method :read_output
end
