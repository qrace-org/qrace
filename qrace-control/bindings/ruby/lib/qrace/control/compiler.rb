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

require 'json'

require_relative 'input'

module Qrace::Control
  # A program as instructions, for every cluster it runs on: `clusters`, the ClusterInstructions of each by its name in
  # the hardware configuration, and `generic`, what to set the local oscillators outside the clusters to, by name:
  # `lo0.frequency`, in hertz, or `lo0.power`.
  CompiledInstructions = Data.define(:clusters, :generic)

  # Compiles an OpenQASM 3 program for a chip and the clusters that are wired to it. What it gives is run with
  # Cluster#run.
  #
  # The program is run `repetitions` times. `inputs` are the values of its inputs by name, each a truth value, a number
  # or an array; a duration is in seconds. `includes` are the texts of the files it includes, by the name it includes
  # them as. `time_step` is how long `1dt` is, in seconds. A program of more than `max_operations` operations is
  # refused.
  def self.compile(program, device:, hardware:, repetitions: 1, inputs: {}, includes: {}, time_step: nil,
                   max_operations: nil, loop_strategy: nil)
    options = make_options(inputs, includes, time_step, max_operations, loop_strategy)
    compiled = QraceControlLayer.compile(program, device.handle, hardware.handle, repetitions, options)
    CompiledInstructions.new(clusters: read_clusters(compiled), generic: read_generic(compiled))
  ensure
    compiled&.close
    options&.close
  end

  # Compiles a TimedSchedule for the clusters of a hardware configuration, as `compile` does a program.
  def self.compile_timed_schedule(schedule, hardware:)
    compiled = QraceControlLayer.qblox_compile(schedule.handle, hardware.handle)
    CompiledInstructions.new(clusters: read_clusters(compiled), generic: read_generic(compiled))
  ensure
    compiled&.close
  end

  # Converts an OpenQASM 3 program to a Schedule of gates, run `repetitions` times, which compile_to_device
  # takes. A `durationof` or a `stretch` of gates needs the `device`.
  def self.convert_to_schedule(program, repetitions: 1, inputs: {}, includes: {}, time_step: nil,
                               max_operations: nil, loop_strategy: nil, device: nil)
    options = make_options(inputs, includes, time_step, max_operations, loop_strategy)
    QraceControlLayer.conversion_options_set_device(options, device.handle) if device
    Schedule.new(QraceControlLayer.convert_to_schedule(program, options)).with_repetitions(repetitions)
  ensure
    options&.close
  end

  # What a program declares: `highest_hardware_qubit` is nil if it names none, and `frames` are their names.
  ProgramSummary = Data.define(:qubit_registers, :bit_registers, :highest_hardware_qubit, :calibrations, :externs,
                               :frames)
  RegisterSummary = Data.define(:name, :size, :is_global)
  CalibrationSummary = Data.define(:name, :qubits, :argument_count, :has_result)
  ExternSummary = Data.define(:name, :argument_count)

  # Reads what a program, and the files it includes, declare, without converting it. Registers of any size are
  # reported, and what a conversion would refuse is not looked for.
  def self.inspect_program(program, includes: {})
    options = make_options({}, includes, nil, nil)
    read = JSON.parse(QraceControlLayer.qasm_inspect(program, options), symbolize_names: true)
    make_each = ->(type, key) { read[key].map { |values| type.new(**values) } }
    ProgramSummary.new(
      qubit_registers: make_each.call(RegisterSummary, :qubit_registers),
      bit_registers: make_each.call(RegisterSummary, :bit_registers),
      highest_hardware_qubit: read[:highest_hardware_qubit],
      calibrations: make_each.call(CalibrationSummary, :calibrations),
      externs: make_each.call(ExternSummary, :externs),
      frames: read[:frames]
    )
  ensure
    options&.close
  end

  # Copies the options of a compilation into the library.
  def self.make_options(inputs, includes, time_step, max_operations, loop_strategy = nil)
    options = QraceControlLayer.conversion_options_new
    inputs.each { |name, value| Input.add(options, name.to_s, value) }
    includes.each { |name, text| QraceControlLayer.conversion_options_add_include(options, name.to_s, text) }
    QraceControlLayer.conversion_options_set_time_step(options, time_step) if time_step
    QraceControlLayer.conversion_options_set_max_operations(options, max_operations) if max_operations
    if loop_strategy
      number = QraceControlLayer.get_number(QraceControlLayer::LOOP_STRATEGY, loop_strategy, 'loop_strategy')
      QraceControlLayer.conversion_options_set_loop_strategy(options, number)
    end
    options
  end

  # Takes the instructions of each cluster, by its name.
  def self.read_clusters(compiled)
    names = Array.new(QraceControlLayer.compiled_instructions_get_name_count(compiled)) do |index|
      QraceControlLayer.compiled_instructions_get_name(compiled, index)
    end
    names.to_h do |name|
      [name, ClusterInstructions.new(QraceControlLayer.compiled_instructions_get_cluster(compiled, name))]
    end
  end

  # Copies the settings of the instruments outside the clusters, by name.
  def self.read_generic(compiled)
    settings = Array.new(QraceControlLayer.compiled_instructions_get_generic_count(compiled)) do |index|
      QraceControlLayer.compiled_instructions_get_generic(compiled, index)
    end
    settings.to_h { |setting| [setting.name, setting.value] }
  end

  private_class_method :make_options, :read_clusters, :read_generic
end
