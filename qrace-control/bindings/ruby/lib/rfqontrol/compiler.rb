# This code is part of rfqontrol.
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

require_relative 'input'

module Rfqontrol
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
                   max_operations: nil)
    options = make_options(inputs, includes, time_step, max_operations)
    compiled = RfqontrolLayer.compile(program, device.handle, hardware.handle, repetitions, options)
    CompiledInstructions.new(clusters: read_clusters(compiled), generic: read_generic(compiled))
  ensure
    compiled&.close
    options&.close
  end

  # Compiles a TimedSchedule for the clusters of a hardware configuration, as `compile` does a program.
  def self.compile_timed_schedule(schedule, hardware:)
    compiled = RfqontrolLayer.qblox_compile(schedule.handle, hardware.handle)
    CompiledInstructions.new(clusters: read_clusters(compiled), generic: read_generic(compiled))
  ensure
    compiled&.close
  end

  # Copies the options of a compilation into the library.
  def self.make_options(inputs, includes, time_step, max_operations)
    options = RfqontrolLayer.conversion_options_new
    inputs.each { |name, value| Input.add(options, name.to_s, value) }
    includes.each { |name, text| RfqontrolLayer.conversion_options_add_include(options, name.to_s, text) }
    RfqontrolLayer.conversion_options_set_time_step(options, time_step) if time_step
    RfqontrolLayer.conversion_options_set_max_operations(options, max_operations) if max_operations
    options
  end

  # Takes the instructions of each cluster, by its name.
  def self.read_clusters(compiled)
    names = Array.new(RfqontrolLayer.compiled_instructions_get_name_count(compiled)) do |index|
      RfqontrolLayer.compiled_instructions_get_name(compiled, index)
    end
    names.to_h do |name|
      [name, ClusterInstructions.new(RfqontrolLayer.compiled_instructions_get_cluster(compiled, name))]
    end
  end

  # Copies the settings of the instruments outside the clusters, by name.
  def self.read_generic(compiled)
    settings = Array.new(RfqontrolLayer.compiled_instructions_get_generic_count(compiled)) do |index|
      RfqontrolLayer.compiled_instructions_get_generic(compiled, index)
    end
    settings.to_h { |setting| [setting.name, setting.value] }
  end

  private_class_method :make_options, :read_clusters, :read_generic
end
