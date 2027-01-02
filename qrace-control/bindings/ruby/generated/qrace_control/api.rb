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
#
# Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

require_relative 'enums'
require_relative 'handles'
require_relative 'native'
require_relative 'runtime'
require_relative 'structs'

module QraceControlLayer
  # The version of the library this was generated from.
  VERSION = '2027.1.7'

  # The most modules an SPI rack holds: they are at the addresses 1 to 15.
  SPI_MAX_MODULES = 15

  # Raises the error of a call, if it failed.
  def self.check(status)
    return if status.zero?

    raise Qrace::Control::Error.new(
      get_choice(STATUS, status),
      read_text(Native::LAST_ERROR_MESSAGE.call.to_i),
      Native::LAST_ERROR_LINE.call,
      Native::LAST_ERROR_COLUMN.call,
      read_text(Native::LAST_ERROR_DETAIL.call.to_i)
    )
  end

  # Reads a text the library gave away, and frees it.
  def self.take_text(address)
    read_text(address)
  ensure
    Native::FREE_STRING.call(address)
  end

  # Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
  # strings. Its pointers are valid until the acquisitions are freed.
  def self.acquisitions_get(acquisitions, index)
    call([check_handle(acquisitions, Acquisitions)]) do |arena|
      acquisitions_native = (acquisitions&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      acquisition_native = arena.allocate(128)
      check(Native::ACQUISITIONS_GET.call(acquisitions_native, index_native, acquisition_native))
      read_acquisition(read_bytes(acquisition_native, 128))
    end
  end

  # Writes to `*count` how many acquisitions there are.
  def self.acquisitions_get_count(acquisitions)
    call([check_handle(acquisitions, Acquisitions)]) do |arena|
      acquisitions_native = (acquisitions&.address || 0)
      count_native = arena.allocate(8)
      check(Native::ACQUISITIONS_GET_COUNT.call(acquisitions_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
  # freed.
  def self.channels_get(channels)
    call([check_handle(channels, Channels)]) do |arena|
      channels_native = (channels&.address || 0)
      map_native = arena.allocate(32)
      check(Native::CHANNELS_GET.call(channels_native, map_native))
      read_channel_map(read_bytes(map_native, 32))
    end
  end

  # Reads one cluster's instructions from JSON, as `qrace_control_cluster_instructions_to_json` writes them.
  # An attribute they do not have, or one of the wrong type, is `QRACE_CONTROL_INVALID_INPUT`. Free them with
  # `qrace_control_cluster_instructions_free`.
  def self.cluster_instructions_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(FORMAT, format, 'format')
      instructions_native = arena.allocate(8)
      check(Native::CLUSTER_INSTRUCTIONS_READ.call(text_native, format_native, instructions_native))
      ClusterInstructions.new(read_numbers(instructions_native, 1, 8, 'J').first)
    end
  end

  # Writes one cluster's instructions to `*json`. Free it with `qrace_control_free_string`.
  def self.cluster_instructions_to_json(instructions)
    call([check_handle(instructions, ClusterInstructions)]) do |arena|
      instructions_native = (instructions&.address || 0)
      json_native = arena.allocate(8)
      check(Native::CLUSTER_INSTRUCTIONS_TO_JSON.call(instructions_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
  #
  # `options` is null, or as for `qrace_control_convert_to_schedule`. On success `*compiled` is a handle to
  # free with `qrace_control_compiled_instructions_free`; on failure it is null.
  def self.compile(qasm, device, hardware, repetitions, options)
    call([check_handle(device, DeviceConfig), check_handle(hardware, HardwareConfig), check_handle(options, ConversionOptions)]) do |arena|
      qasm_native = arena.copy_text(qasm)
      device_native = (device&.address || 0)
      hardware_native = (hardware&.address || 0)
      repetitions_native = check_range(repetitions, 0, 0xFFFF_FFFF, 'repetitions')
      options_native = (options&.address || 0)
      compiled_native = arena.allocate(8)
      check(Native::COMPILE.call(qasm_native, device_native, hardware_native, repetitions_native, options_native, compiled_native))
      CompiledInstructions.new(read_numbers(compiled_native, 1, 8, 'J').first)
    end
  end

  # Compiles a schedule of gates and pulse-level operations to a timed schedule, which
  # `qrace_control_qblox_compile` takes.
  #
  # On success `*timed` is a handle to free with `qrace_control_timed_schedule_free`; on failure it is null.
  def self.compile_to_device(schedule, device)
    call([check_handle(schedule, Schedule), check_handle(device, DeviceConfig)]) do |arena|
      schedule_native = (schedule&.address || 0)
      device_native = (device&.address || 0)
      timed_native = arena.allocate(8)
      check(Native::COMPILE_TO_DEVICE.call(schedule_native, device_native, timed_native))
      TimedSchedule.new(read_numbers(timed_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*instructions` a handle of the instructions of the cluster `name`, which
  # `qrace_control_qblox_prepare` takes. Free it with `qrace_control_cluster_instructions_free`. Fails with
  # `QRACE_CONTROL_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
  def self.compiled_instructions_get_cluster(compiled, name_)
    call([check_handle(compiled, CompiledInstructions)]) do |arena|
      compiled_native = (compiled&.address || 0)
      name_native = arena.copy_text(name_)
      instructions_native = arena.allocate(8)
      check(Native::COMPILED_INSTRUCTIONS_GET_CLUSTER.call(compiled_native, name_native, instructions_native))
      ClusterInstructions.new(read_numbers(instructions_native, 1, 8, 'J').first)
    end
  end

  # Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
  # `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
  # to. The string is valid until the instructions are freed.
  def self.compiled_instructions_get_generic(compiled, index)
    call([check_handle(compiled, CompiledInstructions)]) do |arena|
      compiled_native = (compiled&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      name_native = arena.allocate(8)
      value_native = arena.allocate(8)
      check(Native::COMPILED_INSTRUCTIONS_GET_GENERIC.call(compiled_native, index_native, name_native, value_native))
      {
        name: read_text(read_numbers(name_native, 1, 8, 'J').first),
        value: read_numbers(value_native, 1, 8, 'd').first,
      }
    end
  end

  # Writes to `*count` how many settings there are of the local oscillators outside the clusters.
  def self.compiled_instructions_get_generic_count(compiled)
    call([check_handle(compiled, CompiledInstructions)]) do |arena|
      compiled_native = (compiled&.address || 0)
      count_native = arena.allocate(8)
      check(Native::COMPILED_INSTRUCTIONS_GET_GENERIC_COUNT.call(compiled_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*name` the name of the cluster at `index`, from 0, which
  # `qrace_control_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
  # freed.
  def self.compiled_instructions_get_name(compiled, index)
    call([check_handle(compiled, CompiledInstructions)]) do |arena|
      compiled_native = (compiled&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      name_native = arena.allocate(8)
      check(Native::COMPILED_INSTRUCTIONS_GET_NAME.call(compiled_native, index_native, name_native))
      read_text(read_numbers(name_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*count` how many clusters were compiled for.
  def self.compiled_instructions_get_name_count(compiled)
    call([check_handle(compiled, CompiledInstructions)]) do |arena|
      compiled_native = (compiled&.address || 0)
      count_native = arena.allocate(8)
      check(Native::COMPILED_INSTRUCTIONS_GET_NAME_COUNT.call(compiled_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes compiled instructions to `*json`: an object from cluster name to that cluster's
  # instructions, and beside them, under `generic`, what to set the local oscillators outside the
  # clusters to, if any. Free it with `qrace_control_free_string`.
  def self.compiled_instructions_to_json(compiled)
    call([check_handle(compiled, CompiledInstructions)]) do |arena|
      compiled_native = (compiled&.address || 0)
      json_native = arena.allocate(8)
      check(Native::COMPILED_INSTRUCTIONS_TO_JSON.call(compiled_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
  #
  # `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
  # them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
  # and `options` is null or those it was compiled with. On success `*outputs` is a handle to
  # free with `qrace_control_outputs_free`; on failure it is null.
  def self.compute_outputs(qasm, options, results, repetitions)
    call([check_handle(options, ConversionOptions)]) do |arena|
      qasm_native = arena.copy_text(qasm)
      options_native = (options&.address || 0)
      results_native = arena.copy_structs(results) { |value| pack_acquisition_result(value, arena) }
      count_native = get_length('count', results)
      repetitions_native = check_range(repetitions, 0, 0xFFFF_FFFF, 'repetitions')
      outputs_native = arena.allocate(8)
      check(Native::COMPUTE_OUTPUTS.call(qasm_native, options_native, results_native, count_native, repetitions_native, outputs_native))
      Outputs.new(read_numbers(outputs_native, 1, 8, 'J').first)
    end
  end

  # Gives an `input` of the program that is a `bool`, or an array of them.
  #
  # With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
  # array of those dimensions, each at least 1, whose values are given one after the other, the
  # last dimension varying fastest, and `count` of them is the product of the dimensions. A name
  # that was given before is `QRACE_CONTROL_INVALID_INPUT`.
  def self.conversion_options_add_bools(options, name_, values, dimensions)
    call([check_handle(options, ConversionOptions)]) do |arena|
      options_native = (options&.address || 0)
      name_native = arena.copy_text(name_)
      values_native = arena.copy_numbers(values, 'C') { |value| (value ? 1 : 0) }
      count_native = get_length('count', values)
      dimensions_native = arena.copy_numbers(dimensions, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'dimensions') }
      dimension_count_native = get_length('dimension_count', dimensions)
      check(Native::CONVERSION_OPTIONS_ADD_BOOLS.call(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native))
      nil
    end
  end

  # Gives an `input` of the program that is a number, a duration in seconds among them, or an
  # array of them, as `qrace_control_conversion_options_add_bools` does a `bool`. A value that is not finite
  # is `QRACE_CONTROL_INVALID_INPUT`.
  def self.conversion_options_add_floats(options, name_, values, dimensions)
    call([check_handle(options, ConversionOptions)]) do |arena|
      options_native = (options&.address || 0)
      name_native = arena.copy_text(name_)
      values_native = arena.copy_numbers(values, 'd') { |value| check_number(value, 'values') }
      count_native = get_length('count', values)
      dimensions_native = arena.copy_numbers(dimensions, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'dimensions') }
      dimension_count_native = get_length('dimension_count', dimensions)
      check(Native::CONVERSION_OPTIONS_ADD_FLOATS.call(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native))
      nil
    end
  end

  # Gives the text of a file the program includes, by the name it is included as. A name that was
  # given before is `QRACE_CONTROL_INVALID_INPUT`.
  def self.conversion_options_add_include(options, name_, text)
    call([check_handle(options, ConversionOptions)]) do |arena|
      options_native = (options&.address || 0)
      name_native = arena.copy_text(name_)
      text_native = arena.copy_text(text)
      check(Native::CONVERSION_OPTIONS_ADD_INCLUDE.call(options_native, name_native, text_native))
      nil
    end
  end

  # Gives an `input` of the program that is a whole number, or an array of them, as
  # `qrace_control_conversion_options_add_bools` does a `bool`.
  def self.conversion_options_add_integers(options, name_, values, dimensions)
    call([check_handle(options, ConversionOptions)]) do |arena|
      options_native = (options&.address || 0)
      name_native = arena.copy_text(name_)
      values_native = arena.copy_numbers(values, 'q') { |value| check_range(value, -0x8000_0000_0000_0000, 0x7FFF_FFFF_FFFF_FFFF, 'values') }
      count_native = get_length('count', values)
      dimensions_native = arena.copy_numbers(dimensions, 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'dimensions') }
      dimension_count_native = get_length('dimension_count', dimensions)
      check(Native::CONVERSION_OPTIONS_ADD_INTEGERS.call(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native))
      nil
    end
  end

  # Makes conversion options with nothing in them, to be given what a program takes with the
  # functions below. On success `*options` is a handle to free with `qrace_control_conversion_options_free`;
  # on failure it is null.
  def self.conversion_options_new
    call([]) do |arena|
      options_native = arena.allocate(8)
      check(Native::CONVERSION_OPTIONS_NEW.call(options_native))
      ConversionOptions.new(read_numbers(options_native, 1, 8, 'J').first)
    end
  end

  # Gives the device the program is for, which says how long its gates take: a `durationof` or a
  # `stretch` of them needs it, to be converted or to have its outputs worked out. `qrace_control_compile`
  # uses the device it compiles for, whatever is given here. The options keep a copy.
  def self.conversion_options_set_device(options, device)
    call([check_handle(options, ConversionOptions), check_handle(device, DeviceConfig)]) do
      options_native = (options&.address || 0)
      device_native = (device&.address || 0)
      check(Native::CONVERSION_OPTIONS_SET_DEVICE.call(options_native, device_native))
      nil
    end
  end

  # Says how a `for` over a range is converted whose passes differ only in what a loop of the
  # instrument can step: `strategy` is a `QraceControlLoopStrategy`. It is such a loop unless the
  # strategy is `QRACE_CONTROL_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
  def self.conversion_options_set_loop_strategy(options, strategy)
    call([check_handle(options, ConversionOptions)]) do
      options_native = (options&.address || 0)
      strategy_native = check_range(strategy, 0, 0xFFFF_FFFF, 'strategy')
      check(Native::CONVERSION_OPTIONS_SET_LOOP_STRATEGY.call(options_native, strategy_native))
      nil
    end
  end

  # Sets the most operations the schedule may have; a program that needs more is
  # `QRACE_CONTROL_STATUS_UNSUPPORTED`.
  def self.conversion_options_set_max_operations(options, max_operations)
    call([check_handle(options, ConversionOptions)]) do
      options_native = (options&.address || 0)
      max_operations_native = check_range(max_operations, 0, 0xFFFF_FFFF_FFFF_FFFF, 'max_operations')
      check(Native::CONVERSION_OPTIONS_SET_MAX_OPERATIONS.call(options_native, max_operations_native))
      nil
    end
  end

  # Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
  # options.
  def self.conversion_options_set_time_step(options, time_step)
    call([check_handle(options, ConversionOptions)]) do
      options_native = (options&.address || 0)
      time_step_native = check_number(time_step, 'time_step')
      check(Native::CONVERSION_OPTIONS_SET_TIME_STEP.call(options_native, time_step_native))
      nil
    end
  end

  # Converts an OpenQASM 3 program to a schedule of gates that is run once, which
  # `qrace_control_compile_to_device` takes.
  #
  # `options` is null, or the values of the program's inputs and the files it includes. On success
  # `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
  def self.convert_to_schedule(qasm, options)
    call([check_handle(options, ConversionOptions)]) do |arena|
      qasm_native = arena.copy_text(qasm)
      options_native = (options&.address || 0)
      schedule_native = arena.allocate(8)
      check(Native::CONVERT_TO_SCHEDULE.call(qasm_native, options_native, schedule_native))
      Schedule.new(read_numbers(schedule_native, 1, 8, 'J').first)
    end
  end

  # Reads a device configuration from JSON or YAML text, as `qrace_control_hardware_config_read` reads a
  # hardware configuration. Free it with `qrace_control_device_config_free`.
  def self.device_config_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(FORMAT, format, 'format')
      config_native = arena.allocate(8)
      check(Native::DEVICE_CONFIG_READ.call(text_native, format_native, config_native))
      DeviceConfig.new(read_numbers(config_native, 1, 8, 'J').first)
    end
  end

  # Writes a device configuration to `*json`. Free it with `qrace_control_free_string`.
  def self.device_config_to_json(config)
    call([check_handle(config, DeviceConfig)]) do |arena|
      config_native = (config&.address || 0)
      json_native = arena.allocate(8)
      check(Native::DEVICE_CONFIG_TO_JSON.call(config_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes the version of the library that is loaded to `*version`, as `2027.1.7`. It may be
  # another than the one a program was compiled with. Free it with `qrace_control_free_string`.
  def self.get_version
    call([]) do |arena|
      version_native = arena.allocate(8)
      check(Native::GET_VERSION.call(version_native))
      take_text(read_numbers(version_native, 1, 8, 'J').first)
    end
  end

  # Reads a hardware configuration from JSON or YAML text.
  #
  # On success `*config` is a handle to free with `qrace_control_hardware_config_free`; on failure it is
  # null. A configuration with an attribute it should not have, one of the wrong type or one out of
  # its range is `QRACE_CONTROL_INVALID_INPUT`.
  def self.hardware_config_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(FORMAT, format, 'format')
      config_native = arena.allocate(8)
      check(Native::HARDWARE_CONFIG_READ.call(text_native, format_native, config_native))
      HardwareConfig.new(read_numbers(config_native, 1, 8, 'J').first)
    end
  end

  # Writes a hardware configuration to `*json`. Free it with `qrace_control_free_string`.
  def self.hardware_config_to_json(config)
    call([check_handle(config, HardwareConfig)]) do |arena|
      config_native = (config&.address || 0)
      json_native = arena.allocate(8)
      check(Native::HARDWARE_CONFIG_TO_JSON.call(config_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
  # the numbers are freed, and null if there are none.
  def self.numbers_get(numbers)
    call([check_handle(numbers, Numbers)]) do |arena|
      numbers_native = (numbers&.address || 0)
      values_native = arena.allocate(8)
      length_native = arena.allocate(8)
      check(Native::NUMBERS_GET.call(numbers_native, values_native, length_native))
      read_numbers(read_numbers(values_native, 1, 8, 'J').first, read_numbers(length_native, 1, 8, 'J').first, 8, 'Q')
    end
  end

  # Makes an operation that does `body` only if the measurements with the `labels`, one at least,
  # came to 1 as `operator`, a `QraceControlTriggerOperator`, says: with one label, if its last
  # measurement came to 1. The body is copied.
  def self.operation_conditional(body, labels, operator)
    call([check_handle(body, Operation)]) do |arena|
      body_native = (body&.address || 0)
      labels_native = arena.copy_numbers(labels, 'J') { |value| arena.copy_text(value) }
      label_count_native = get_length('label_count', labels)
      operator_native = check_range(operator, 0, 0xFFFF_FFFF, 'operator')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_CONDITIONAL.call(body_native, labels_native, label_count_native, operator_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
  # `acq_label` and `average_segment_repetitions` are as for `qrace_control_operation_measure`.
  def self.operation_conditional_reset(qubit, acq_label, average_segment_repetitions)
    call([]) do |arena|
      qubit_native = arena.copy_text(qubit)
      acq_label_native = arena.copy_text(acq_label)
      average_segment_repetitions_native = arena.copy_numbers([average_segment_repetitions].compact, 'C') { |value| (value ? 1 : 0) }
      operation_native = arena.allocate(8)
      check(Native::OPERATION_CONDITIONAL_RESET.call(qubit_native, acq_label_native, average_segment_repetitions_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
  # duration if it is null. The clock is not optional.
  def self.operation_drag_pulse(amplitude, beta, duration, port, clock, sigma, phase)
    call([]) do |arena|
      amplitude_native = check_number(amplitude, 'amplitude')
      beta_native = check_number(beta, 'beta')
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      sigma_native = arena.copy_numbers([sigma].compact, 'd') { |value| check_number(value, 'sigma') }
      phase_native = check_number(phase, 'phase')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_DRAG_PULSE.call(amplitude_native, beta_native, duration_native, port_native, clock_native, sigma_native, phase_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a gate that is no more than its qubits: `qubits` are one for
  # a gate on one qubit, the control and the target for `QRACE_CONTROL_GATE_CZ` and `QRACE_CONTROL_GATE_CNOT`, and
  # one or more for `QRACE_CONTROL_GATE_H` and `QRACE_CONTROL_GATE_RESET`. `overrides` replace values of the device
  # configuration for this gate.
  #
  # On success `*operation` is a handle to free with `qrace_control_operation_free`; on failure it is null.
  # Each function that makes an operation does so, and fails with `QRACE_CONTROL_INVALID_INPUT` for a value
  # the operation cannot have.
  def self.operation_gate(gate, qubits, overrides)
    call([]) do |arena|
      gate_native = get_number(GATE, gate, 'gate')
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| arena.copy_text(value) }
      qubit_count_native = get_length('qubit_count', qubits)
      overrides_native = arena.copy_structs(overrides) { |value| pack_device_override(value, arena) }
      override_count_native = get_length('override_count', overrides)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_GATE.call(gate_native, qubits_native, qubit_count_native, overrides_native, override_count_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
  def self.operation_gauss_pulse(amplitude, duration, port, clock, sigma, phase)
    call([]) do |arena|
      amplitude_native = check_number(amplitude, 'amplitude')
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      sigma_native = arena.copy_numbers([sigma].compact, 'd') { |value| check_number(value, 'sigma') }
      phase_native = check_number(phase, 'phase')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_GAUSS_PULSE.call(amplitude_native, duration_native, port_native, clock_native, sigma_native, phase_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes nothing, for `duration` seconds.
  def self.operation_idle_pulse(duration)
    call([]) do |arena|
      duration_native = check_number(duration, 'duration')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_IDLE_PULSE.call(duration_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes an integration of the input against weights: real ones for each path, spread evenly
  # over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
  # weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
  def self.operation_iq_integration(port, clock, duration, acq_label, weights_a, weights_b, average_segment_repetitions)
    call([]) do |arena|
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      duration_native = arena.copy_numbers([duration].compact, 'd') { |value| check_number(value, 'duration') }
      acq_label_native = arena.copy_text(acq_label)
      weights_a_native = arena.copy_numbers(weights_a, 'd') { |value| check_number(value, 'weights_a') }
      weights_b_native = arena.copy_numbers(weights_b, 'd') { |value| check_number(value, 'weights_b') }
      weights_count_native = get_length('weights_count', weights_a, weights_b)
      average_segment_repetitions_native = arena.copy_numbers([average_segment_repetitions].compact, 'C') { |value| (value ? 1 : 0) }
      operation_native = arena.allocate(8)
      check(Native::OPERATION_IQ_INTEGRATION.call(port_native, clock_native, duration_native, acq_label_native, weights_a_native, weights_b_native, weights_count_native, average_segment_repetitions_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
  # a `QraceControlLoopStrategy`, says. The body is copied.
  def self.operation_loop(body, repetitions, strategy)
    call([check_handle(body, Operation)]) do |arena|
      body_native = (body&.address || 0)
      repetitions_native = check_range(repetitions, 0, 0xFFFF_FFFF, 'repetitions')
      strategy_native = check_range(strategy, 0, 0xFFFF_FFFF, 'strategy')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_LOOP.call(body_native, repetitions_native, strategy_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a digital output high for a while.
  def self.operation_marker_pulse(duration, port, clock, fine_start_delay, fine_end_delay)
    call([]) do |arena|
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      fine_start_delay_native = check_number(fine_start_delay, 'fine_start_delay')
      fine_end_delay_native = check_number(fine_end_delay, 'fine_end_delay')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_MARKER_PULSE.call(duration_native, port_native, clock_native, fine_start_delay_native, fine_end_delay_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
  # null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
  # if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
  # false. `feedback_trigger_label` is the name its result is sent under to a conditional
  # operation, or null.
  def self.operation_measure(qubits, acq_label, acq_protocol, average_segment_repetitions, feedback_trigger_label, overrides)
    call([]) do |arena|
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| arena.copy_text(value) }
      qubit_count_native = get_length('qubit_count', qubits)
      acq_label_native = arena.copy_text(acq_label)
      acq_protocol_native = arena.copy_text(acq_protocol)
      average_segment_repetitions_native = arena.copy_numbers([average_segment_repetitions].compact, 'C') { |value| (value ? 1 : 0) }
      feedback_trigger_label_native = arena.copy_text(feedback_trigger_label)
      overrides_native = arena.copy_structs(overrides) { |value| pack_device_override(value, arena) }
      override_count_native = get_length('override_count', overrides)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_MEASURE.call(qubits_native, qubit_count_native, acq_label_native, acq_protocol_native, average_segment_repetitions_native, feedback_trigger_label_native, overrides_native, override_count_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
  # pulse, interpolated onto the instrument's time grid as `interpolation`, a
  # `QraceControlInterpolation`, says. `amplitude` scales them; null is 1.
  def self.operation_numerical_pulse(samples, t_samples, port, clock, amplitude, interpolation, phase)
    call([]) do |arena|
      samples_native = arena.copy_structs(samples) { |value| pack_complex(value, arena) }
      t_samples_native = arena.copy_numbers(t_samples, 'd') { |value| check_number(value, 't_samples') }
      count_native = get_length('count', samples, t_samples)
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      amplitude_native = arena.copy_structs([amplitude].compact) { |value| pack_complex(value, arena) }
      interpolation_native = check_range(interpolation, 0, 0xFFFF_FFFF, 'interpolation')
      phase_native = check_number(phase, 'phase')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_NUMERICAL_PULSE.call(samples_native, t_samples_native, count_native, port_native, clock_native, amplitude_native, interpolation_native, phase_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a line from zero to the amplitude.
  def self.operation_ramp_pulse(amplitude, duration, port, clock, phase)
    call([]) do |arena|
      amplitude_native = check_number(amplitude, 'amplitude')
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      phase_native = check_number(phase, 'phase')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_RAMP_PULSE.call(amplitude_native, duration_native, port_native, clock_native, phase_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a reading of the phase a clock has by then, under a name.
  def self.operation_read_clock_phase(clock, reading)
    call([]) do |arena|
      clock_native = arena.copy_text(clock)
      reading_native = arena.copy_text(reading)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_READ_CLOCK_PHASE.call(clock_native, reading_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a reset of the phase of a clock to 0.
  def self.operation_reset_clock_phase(clock)
    call([]) do |arena|
      clock_native = arena.copy_text(clock)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_RESET_CLOCK_PHASE.call(clock_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
  def self.operation_rxy(theta, phi, qubit, overrides)
    call([]) do |arena|
      theta_native = check_number(theta, 'theta')
      phi_native = check_number(phi, 'phi')
      qubit_native = arena.copy_text(qubit)
      overrides_native = arena.copy_structs(overrides) { |value| pack_device_override(value, arena) }
      override_count_native = get_length('override_count', overrides)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_RXY.call(theta_native, phi_native, qubit_native, overrides_native, override_count_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a rotation by `theta` about z.
  def self.operation_rz(theta, qubit, overrides)
    call([]) do |arena|
      theta_native = check_number(theta, 'theta')
      qubit_native = arena.copy_text(qubit)
      overrides_native = arena.copy_structs(overrides) { |value| pack_device_override(value, arena) }
      override_count_native = get_length('override_count', overrides)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_RZ.call(theta_native, qubit_native, overrides_native, override_count_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a schedule an operation of another, done as one. It is copied.
  def self.operation_schedule(schedule)
    call([check_handle(schedule, Schedule)]) do |arena|
      schedule_native = (schedule&.address || 0)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SCHEDULE.call(schedule_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
  def self.operation_set_clock_frequency(clock, frequency)
    call([]) do |arena|
      clock_native = arena.copy_text(clock)
      frequency_native = arena.copy_numbers([frequency].compact, 'd') { |value| check_number(value, 'frequency') }
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SET_CLOCK_FREQUENCY.call(clock_native, frequency_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a setting of the phase of a clock, whatever it was shifted by before.
  def self.operation_set_clock_phase(phase, clock)
    call([]) do |arena|
      phase_native = check_number(phase, 'phase')
      clock_native = arena.copy_text(clock)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SET_CLOCK_PHASE.call(phase_native, clock_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
  # readings times its factor.
  def self.operation_set_clock_phase_by_readings(phase, clock, names, factors)
    call([]) do |arena|
      phase_native = check_number(phase, 'phase')
      clock_native = arena.copy_text(clock)
      names_native = arena.copy_numbers(names, 'J') { |value| arena.copy_text(value) }
      factors_native = arena.copy_numbers(factors, 'd') { |value| check_number(value, 'factors') }
      count_native = get_length('count', names, factors)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SET_CLOCK_PHASE_BY_READINGS.call(phase_native, clock_native, names_native, factors_native, count_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a shift of the phase of a clock.
  def self.operation_shift_clock_phase(phase_shift, clock)
    call([]) do |arena|
      phase_shift_native = check_number(phase_shift, 'phase_shift')
      clock_native = arena.copy_text(clock)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SHIFT_CLOCK_PHASE.call(phase_shift_native, clock_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
  # readings times its factor.
  def self.operation_shift_clock_phase_by_readings(phase_shift, clock, names, factors)
    call([]) do |arena|
      phase_shift_native = check_number(phase_shift, 'phase_shift')
      clock_native = arena.copy_text(clock)
      names_native = arena.copy_numbers(names, 'J') { |value| arena.copy_text(value) }
      factors_native = arena.copy_numbers(factors, 'd') { |value| check_number(value, 'factors') }
      count_native = get_length('count', names, factors)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SHIFT_CLOCK_PHASE_BY_READINGS.call(phase_shift_native, clock_native, names_native, factors_native, count_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a square with Hann-shaped edges.
  def self.operation_soft_square_pulse(amplitude, duration, port, clock, phase)
    call([]) do |arena|
      amplitude_native = check_number(amplitude, 'amplitude')
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      phase_native = check_number(phase, 'phase')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SOFT_SQUARE_PULSE.call(amplitude_native, duration_native, port_native, clock_native, phase_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
  # that has a default clock.
  def self.operation_square_pulse(amplitude, duration, port, clock, phase)
    call([]) do |arena|
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      phase_native = check_number(phase, 'phase')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SQUARE_PULSE.call(check_number(amplitude.re, 're'), check_number(amplitude.im, 'im'), duration_native, port_native, clock_native, phase_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
  # is given in the first pass, and `step` more in each pass after it. The parameter is the
  # amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
  # `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
  # copied.
  def self.operation_stepped(operation, step)
    call([check_handle(operation, Operation)]) do |arena|
      operation_native = (operation&.address || 0)
      step_native = check_number(step, 'step')
      stepped_native = arena.allocate(8)
      check(Native::OPERATION_STEPPED.call(operation_native, step_native, stepped_native))
      Operation.new(read_numbers(stepped_native, 1, 8, 'J').first)
    end
  end

  # Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
  # which compiling for a device solves.
  def self.operation_stretch_delay(duration, names, factors)
    call([]) do |arena|
      duration_native = check_number(duration, 'duration')
      names_native = arena.copy_numbers(names, 'J') { |value| arena.copy_text(value) }
      factors_native = arena.copy_numbers(factors, 'd') { |value| check_number(value, 'factors') }
      count_native = get_length('count', names, factors)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_STRETCH_DELAY.call(duration_native, names_native, factors_native, count_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a point where lines meet, which the lines with a stretch end at.
  def self.operation_synchronize
    call([]) do |arena|
      operation_native = arena.allocate(8)
      check(Native::OPERATION_SYNCHRONIZE.call(operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
  # compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
  # to a conditional operation, or null.
  def self.operation_thresholded_iq_integration(port, clock, duration, acq_label, acq_rotation, acq_threshold, average_segment_repetitions, feedback_trigger_label)
    call([]) do |arena|
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      duration_native = check_number(duration, 'duration')
      acq_label_native = arena.copy_text(acq_label)
      acq_rotation_native = check_number(acq_rotation, 'acq_rotation')
      acq_threshold_native = check_number(acq_threshold, 'acq_threshold')
      average_segment_repetitions_native = arena.copy_numbers([average_segment_repetitions].compact, 'C') { |value| (value ? 1 : 0) }
      feedback_trigger_label_native = arena.copy_text(feedback_trigger_label)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_THRESHOLDED_IQ_INTEGRATION.call(port_native, clock_native, duration_native, acq_label_native, acq_rotation_native, acq_threshold_native, average_segment_repetitions_native, feedback_trigger_label_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
  # `feedback_trigger_condition`, a `QraceControlTriggerCondition`, names.
  def self.operation_thresholded_trigger_count(port, clock, duration, threshold, feedback_trigger_condition, acq_label, average_segment_repetitions, feedback_trigger_label)
    call([]) do |arena|
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      duration_native = check_number(duration, 'duration')
      threshold_native = check_range(threshold, 0, 0xFFFF_FFFF, 'threshold')
      feedback_trigger_condition_native = check_range(feedback_trigger_condition, 0, 0xFFFF_FFFF, 'feedback_trigger_condition')
      acq_label_native = arena.copy_text(acq_label)
      average_segment_repetitions_native = arena.copy_numbers([average_segment_repetitions].compact, 'C') { |value| (value ? 1 : 0) }
      feedback_trigger_label_native = arena.copy_text(feedback_trigger_label)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_THRESHOLDED_TRIGGER_COUNT.call(port_native, clock_native, duration_native, threshold_native, feedback_trigger_condition_native, acq_label_native, average_segment_repetitions_native, feedback_trigger_label_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes the mark of the instant that time tags with `QRACE_CONTROL_TIME_REF_TIMESTAMP` are counted from.
  def self.operation_timestamp(port, clock)
    call([]) do |arena|
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_TIMESTAMP.call(port_native, clock_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a record of the time of one trigger on an input: the one `time_source`, a
  # `QraceControlTimeSource`, names, counted from what `time_ref`, a `QraceControlTimeRef`, names. A null clock is
  # `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
  # trigger the time is counted from with `QRACE_CONTROL_TIME_REF_PORT`, and null otherwise.
  def self.operation_timetag(duration, port, clock, acq_label, average_segment_repetitions, time_source, time_ref, time_ref_port, fine_start_delay, fine_end_delay)
    call([]) do |arena|
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      acq_label_native = arena.copy_text(acq_label)
      average_segment_repetitions_native = arena.copy_numbers([average_segment_repetitions].compact, 'C') { |value| (value ? 1 : 0) }
      time_source_native = check_range(time_source, 0, 0xFFFF_FFFF, 'time_source')
      time_ref_native = check_range(time_ref, 0, 0xFFFF_FFFF, 'time_ref')
      time_ref_port_native = arena.copy_text(time_ref_port)
      fine_start_delay_native = check_number(fine_start_delay, 'fine_start_delay')
      fine_end_delay_native = check_number(fine_end_delay, 'fine_end_delay')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_TIMETAG.call(duration_native, port_native, clock_native, acq_label_native, average_segment_repetitions_native, time_source_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a record of the times of all the triggers on an input, as `qrace_control_operation_timetag`
  # counts them.
  def self.operation_timetag_trace(duration, port, clock, acq_label, time_ref, time_ref_port, fine_start_delay, fine_end_delay)
    call([]) do |arena|
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      acq_label_native = arena.copy_text(acq_label)
      time_ref_native = check_range(time_ref, 0, 0xFFFF_FFFF, 'time_ref')
      time_ref_port_native = arena.copy_text(time_ref_port)
      fine_start_delay_native = check_number(fine_start_delay, 'fine_start_delay')
      fine_end_delay_native = check_number(fine_end_delay, 'fine_end_delay')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_TIMETAG_TRACE.call(duration_native, port_native, clock_native, acq_label_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a recording of the raw input.
  def self.operation_trace(duration, port, clock, acq_label)
    call([]) do |arena|
      duration_native = check_number(duration, 'duration')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      acq_label_native = arena.copy_text(acq_label)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_TRACE.call(duration_native, port_native, clock_native, acq_label_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
  # the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
  # nanosecond.
  def self.operation_trigger_count(port, clock, duration, acq_label, average_segment_repetitions, fine_start_delay, fine_end_delay)
    call([]) do |arena|
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      duration_native = check_number(duration, 'duration')
      acq_label_native = arena.copy_text(acq_label)
      average_segment_repetitions_native = arena.copy_numbers([average_segment_repetitions].compact, 'C') { |value| (value ? 1 : 0) }
      fine_start_delay_native = check_number(fine_start_delay, 'fine_start_delay')
      fine_end_delay_native = check_number(fine_end_delay, 'fine_end_delay')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_TRIGGER_COUNT.call(port_native, clock_native, duration_native, acq_label_native, average_segment_repetitions_native, fine_start_delay_native, fine_end_delay_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a count of the triggers on an input that keeps how many repetitions had each count.
  def self.operation_trigger_count_distribution(port, clock, duration, acq_label, fine_start_delay, fine_end_delay)
    call([]) do |arena|
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      duration_native = check_number(duration, 'duration')
      acq_label_native = arena.copy_text(acq_label)
      fine_start_delay_native = check_number(fine_start_delay, 'fine_start_delay')
      fine_end_delay_native = check_number(fine_end_delay, 'fine_end_delay')
      operation_native = arena.allocate(8)
      check(Native::OPERATION_TRIGGER_COUNT_DISTRIBUTION.call(port_native, clock_native, duration_native, acq_label_native, fine_start_delay_native, fine_end_delay_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Makes a constant output level, which holds until it is set again.
  def self.operation_voltage_offset(offset_path_i, offset_path_q, port, clock)
    call([]) do |arena|
      offset_path_i_native = check_number(offset_path_i, 'offset_path_i')
      offset_path_q_native = check_number(offset_path_q, 'offset_path_q')
      port_native = arena.copy_text(port)
      clock_native = arena.copy_text(clock)
      operation_native = arena.allocate(8)
      check(Native::OPERATION_VOLTAGE_OFFSET.call(offset_path_i_native, offset_path_q_native, port_native, clock_native, operation_native))
      Operation.new(read_numbers(operation_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*output` the output at `index`, from 0; they are in the order of their names as
  # strings. Its pointers are valid until the outputs are freed.
  def self.outputs_get(outputs, index)
    call([check_handle(outputs, Outputs)]) do |arena|
      outputs_native = (outputs&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      output_native = arena.allocate(64)
      check(Native::OUTPUTS_GET.call(outputs_native, index_native, output_native))
      read_output(read_bytes(output_native, 64))
    end
  end

  # Writes to `*count` how many outputs there are.
  def self.outputs_get_count(outputs)
    call([check_handle(outputs, Outputs)]) do |arena|
      outputs_native = (outputs&.address || 0)
      count_native = arena.allocate(8)
      check(Native::OUTPUTS_GET_COUNT.call(outputs_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Reads what a program, and the files it includes, declare, without converting it.
  #
  # `options` is null, or gives the files the program includes. `*json` becomes an object of
  # `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
  # `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
  # `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
  # Free it with
  # `qrace_control_free_string`.
  def self.qasm_inspect(qasm, options)
    call([check_handle(options, ConversionOptions)]) do |arena|
      qasm_native = arena.copy_text(qasm)
      options_native = (options&.address || 0)
      json_native = arena.allocate(8)
      check(Native::QASM_INSPECT.call(qasm_native, options_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Parses an OpenQASM 3 program.
  #
  # `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
  # an object with its type under `node`. Free it with `qrace_control_free_string`.
  def self.qasm_parse(qasm)
    call([]) do |arena|
      qasm_native = arena.copy_text(qasm)
      json_native = arena.allocate(8)
      check(Native::QASM_PARSE.call(qasm_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Arms the sequencers of prepared instructions, to be started by
  # `qrace_control_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
  # and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
  # when each is armed before any is started.
  def self.qblox_arm(cluster, instructions)
    call([check_handle(cluster, QbloxCluster), check_handle(instructions, ClusterInstructions)]) do
      cluster_native = (cluster&.address || 0)
      instructions_native = (instructions&.address || 0)
      check(Native::QBLOX_ARM.call(cluster_native, instructions_native))
      nil
    end
  end

  # Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
  def self.qblox_arm_sequencer(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      check(Native::QBLOX_ARM_SEQUENCER.call(cluster_native, slot_native, sequencer_native))
      nil
    end
  end

  # Empties the cluster's error queue. Fails with `QRACE_CONTROL_INSTRUMENT_ERROR` if it held anything.
  def self.qblox_check_error_queue(cluster)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      check(Native::QBLOX_CHECK_ERROR_QUEUE.call(cluster_native))
      nil
    end
  end

  # Compiles a timed schedule for the Qblox clusters of a hardware configuration.
  #
  # On success `*compiled` is a handle to free with `qrace_control_compiled_instructions_free`; on failure it
  # is null. `qrace_control_compiled_instructions_get_cluster` gives the instructions of each cluster.
  def self.qblox_compile(schedule, hardware)
    call([check_handle(schedule, TimedSchedule), check_handle(hardware, HardwareConfig)]) do |arena|
      schedule_native = (schedule&.address || 0)
      hardware_native = (hardware&.address || 0)
      compiled_native = arena.allocate(8)
      check(Native::QBLOX_COMPILE.call(schedule_native, hardware_native, compiled_native))
      CompiledInstructions.new(read_numbers(compiled_native, 1, 8, 'J').first)
    end
  end

  # Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
  #
  # `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
  # On success `*cluster` is a handle to close with `qrace_control_qblox_close`; on failure it is null.
  def self.qblox_connect(address, timeout_ms)
    call([]) do |arena|
      address_native = arena.copy_text(address)
      timeout_ms_native = check_range(timeout_ms, 0, 0xFFFF_FFFF, 'timeout_ms')
      cluster_native = arena.allocate(8)
      check(Native::QBLOX_CONNECT.call(address_native, timeout_ms_native, cluster_native))
      QbloxCluster.new(read_numbers(cluster_native, 1, 8, 'J').first)
    end
  end

  # Clears what a sequencer acquired, keeping its acquisitions.
  def self.qblox_delete_acquisition_data(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      check(Native::QBLOX_DELETE_ACQUISITION_DATA.call(cluster_native, slot_native, sequencer_native))
      nil
    end
  end

  # Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
  # `qrace_control_qblox_get_channel_map` does for outputs. Readout modules only.
  def self.qblox_get_acquisition_channel_map(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      channels_native = arena.allocate(8)
      check(Native::QBLOX_GET_ACQUISITION_CHANNEL_MAP.call(cluster_native, slot_native, sequencer_native, channels_native))
      Channels.new(read_numbers(channels_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
  # which `qrace_control_acquisitions_get_count` and `qrace_control_acquisitions_get` read as arrays. Free it with
  # `qrace_control_acquisitions_free`; on failure it is null.
  def self.qblox_get_acquisitions(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      acquisitions_native = arena.allocate(8)
      check(Native::QBLOX_GET_ACQUISITIONS.call(cluster_native, slot_native, sequencer_native, acquisitions_native))
      Acquisitions.new(read_numbers(acquisitions_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
  # `qrace_control_channels_get` reads. Free it with `qrace_control_channels_free`; on failure it is null.
  def self.qblox_get_channel_map(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      channels_native = arena.allocate(8)
      check(Native::QBLOX_GET_CHANNEL_MAP.call(cluster_native, slot_native, sequencer_native, channels_native))
      Channels.new(read_numbers(channels_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
  # valid until the cluster is closed.
  def self.qblox_get_identity(cluster)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      identity_native = arena.allocate(40)
      check(Native::QBLOX_GET_IDENTITY.call(cluster_native, identity_native))
      read_identity(read_bytes(identity_native, 40))
    end
  end

  # Writes to `*json` the configuration of a channel of a QTM. Free it with `qrace_control_free_string`.
  # Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that is not a QTM.
  def self.qblox_get_io_channel_config(cluster, slot, channel)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      channel_native = check_range(channel, 0, 0xFFFF_FFFF, 'channel')
      json_native = arena.allocate(8)
      check(Native::QBLOX_GET_IO_CHANNEL_CONFIG.call(cluster_native, slot_native, channel_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
  # JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
  # channel's `scope_mode` says. Free it with `qrace_control_free_string`.
  def self.qblox_get_io_channel_scope_data(cluster, slot, channel)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      channel_native = check_range(channel, 0, 0xFFFF_FFFF, 'channel')
      json_native = arena.allocate(8)
      check(Native::QBLOX_GET_IO_CHANNEL_SCOPE_DATA.call(cluster_native, slot_native, channel_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
  # valid until the cluster is closed.
  def self.qblox_get_module(cluster, index)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      module_native = arena.allocate(24)
      check(Native::QBLOX_GET_MODULE.call(cluster_native, index_native, module_native))
      read_module(read_bytes(module_native, 24))
    end
  end

  # Writes to `*count` how many modules were in the cluster when it was connected to.
  def self.qblox_get_module_count(cluster)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      count_native = arena.allocate(8)
      check(Native::QBLOX_GET_MODULE_COUNT.call(cluster_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes a setting of a module to `*value`. The parameters are those of
  # `qrace_control_qblox_set_module_parameter`.
  def self.qblox_get_module_parameter(cluster, slot, parameter, index)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      parameter_native = get_number(MODULE_PARAMETER, parameter, 'parameter')
      index_native = check_range(index, 0, 0xFFFF_FFFF, 'index')
      value_native = arena.allocate(8)
      check(Native::QBLOX_GET_MODULE_PARAMETER.call(cluster_native, slot_native, parameter_native, index_native, value_native))
      read_numbers(value_native, 1, 8, 'd').first
    end
  end

  # Writes to `*results` a handle of what a run of the instructions measured, by acquisition
  # label, which `qrace_control_results_get_count` and `qrace_control_results_get` read as arrays. Call it after
  # `qrace_control_qblox_wait_done`. Free it with `qrace_control_results_free`; on failure it is null.
  def self.qblox_get_results(cluster, instructions)
    call([check_handle(cluster, QbloxCluster), check_handle(instructions, ClusterInstructions)]) do |arena|
      cluster_native = (cluster&.address || 0)
      instructions_native = (instructions&.address || 0)
      results_native = arena.allocate(8)
      check(Native::QBLOX_GET_RESULTS.call(cluster_native, instructions_native, results_native))
      Results.new(read_numbers(results_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*control` a handle to what stops the run of the cluster. Free it with
  # `qrace_control_run_control_free`; on failure it is null.
  #
  # Ask for it before the run is waited for: the cluster is used by one thread at a time. The
  # control is then used from another thread.
  def self.qblox_get_run_control(cluster)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      control_native = arena.allocate(8)
      check(Native::QBLOX_GET_RUN_CONTROL.call(cluster_native, control_native))
      RunControl.new(read_numbers(control_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*json` the configuration of a readout module's scope, which records raw input.
  # Free it with `qrace_control_free_string`. Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that does not
  # acquire.
  def self.qblox_get_scope_config(cluster, slot)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      json_native = arena.allocate(8)
      check(Native::QBLOX_GET_SCOPE_CONFIG.call(cluster_native, slot_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
  # with `qrace_control_free_string`.
  def self.qblox_get_sequencer_config(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      json_native = arena.allocate(8)
      check(Native::QBLOX_GET_SEQUENCER_CONFIG.call(cluster_native, slot_native, sequencer_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*report` a handle of a sequencer's status, state and flags, which
  # `qrace_control_sequencer_report_get` reads. Free it with `qrace_control_sequencer_report_free`; on failure it is
  # null.
  def self.qblox_get_sequencer_status(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      report_native = arena.allocate(8)
      check(Native::QBLOX_GET_SEQUENCER_STATUS.call(cluster_native, slot_native, sequencer_native, report_native))
      SequencerReport.new(read_numbers(report_native, 1, 8, 'J').first)
    end
  end

  # Joins the bits of a register into one number for each repetition: bit `k` of the number is
  # what `register[k]` was measured as.
  #
  # `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
  # them; arrays a kind of values does not use may be null. `register` is the name of a register of
  # bits, or of one bit. On success `*numbers` is a handle, which `qrace_control_numbers_get` reads, to free
  # with `qrace_control_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
  # kind of values its protocol and bin mode do not have, or whose label is given twice is
  # `QRACE_CONTROL_INVALID_INPUT`, as is what is not a bit of the register.
  def self.qblox_join_bits(results, register)
    call([]) do |arena|
      results_native = arena.copy_structs(results) { |value| pack_acquisition_result(value, arena) }
      count_native = get_length('count', results)
      register_native = arena.copy_text(register)
      numbers_native = arena.allocate(8)
      check(Native::QBLOX_JOIN_BITS.call(results_native, count_native, register_native, numbers_native))
      Numbers.new(read_numbers(numbers_native, 1, 8, 'J').first)
    end
  end

  # Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
  # program, waveforms, weights and acquisitions.
  def self.qblox_prepare(cluster, instructions)
    call([check_handle(cluster, QbloxCluster), check_handle(instructions, ClusterInstructions)]) do
      cluster_native = (cluster&.address || 0)
      instructions_native = (instructions&.address || 0)
      check(Native::QBLOX_PREPARE.call(cluster_native, instructions_native))
      nil
    end
  end

  # Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
  def self.qblox_set_acquisition_channel_map(cluster, slot, sequencer, map)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      map_native = arena.copy_structs([map].compact) { |value| pack_channel_map(value, arena) }
      check(Native::QBLOX_SET_ACQUISITION_CHANNEL_MAP.call(cluster_native, slot_native, sequencer_native, map_native))
      nil
    end
  end

  # Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
  def self.qblox_set_channel_map(cluster, slot, sequencer, map)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      map_native = arena.copy_structs([map].compact) { |value| pack_channel_map(value, arena) }
      check(Native::QBLOX_SET_CHANNEL_MAP.call(cluster_native, slot_native, sequencer_native, map_native))
      nil
    end
  end

  # Sets a setting of a module that is one number. `index` says which output, input or oscillator
  # of the module.
  def self.qblox_set_module_parameter(cluster, slot, parameter, index, value_)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      parameter_native = get_number(MODULE_PARAMETER, parameter, 'parameter')
      index_native = check_range(index, 0, 0xFFFF_FFFF, 'index')
      value_native = check_number(value_, 'value')
      check(Native::QBLOX_SET_MODULE_PARAMETER.call(cluster_native, slot_native, parameter_native, index_native, value_native))
      nil
    end
  end

  # Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
  def self.qblox_set_reference_source(cluster, is_internal)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      is_internal_native = (is_internal ? 1 : 0)
      check(Native::QBLOX_SET_REFERENCE_SOURCE.call(cluster_native, is_internal_native))
      nil
    end
  end

  # Starts the sequencers of prepared instructions together: `qrace_control_qblox_arm`, then
  # `qrace_control_qblox_start_all_sequencers`.
  def self.qblox_start(cluster, instructions)
    call([check_handle(cluster, QbloxCluster), check_handle(instructions, ClusterInstructions)]) do
      cluster_native = (cluster&.address || 0)
      instructions_native = (instructions&.address || 0)
      check(Native::QBLOX_START.call(cluster_native, instructions_native))
      nil
    end
  end

  # Starts every armed sequencer of every module together.
  def self.qblox_start_all_sequencers(cluster)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      check(Native::QBLOX_START_ALL_SEQUENCERS.call(cluster_native))
      nil
    end
  end

  # Starts an armed sequencer.
  def self.qblox_start_sequencer(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      check(Native::QBLOX_START_SEQUENCER.call(cluster_native, slot_native, sequencer_native))
      nil
    end
  end

  # Stops every sequencer of every module, armed ones included.
  def self.qblox_stop_all_sequencers(cluster)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      check(Native::QBLOX_STOP_ALL_SEQUENCERS.call(cluster_native))
      nil
    end
  end

  # Stops a sequencer.
  def self.qblox_stop_sequencer(cluster, slot, sequencer)
    call([check_handle(cluster, QbloxCluster)]) do
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      check(Native::QBLOX_STOP_SEQUENCER.call(cluster_native, slot_native, sequencer_native))
      nil
    end
  end

  # Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
  # `qrace_control_qblox_get_acquisitions` finds it.
  def self.qblox_store_scope_acquisition(cluster, slot, sequencer, name_)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      name_native = arena.copy_text(name_)
      check(Native::QBLOX_STORE_SCOPE_ACQUISITION.call(cluster_native, slot_native, sequencer_native, name_native))
      nil
    end
  end

  # Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
  # `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
  # set it to. Fails with `QRACE_CONTROL_INVALID_INPUT` if the configuration has no such value.
  def self.qblox_update_io_channel_config(cluster, slot, channel, changes_json)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      channel_native = check_range(channel, 0, 0xFFFF_FFFF, 'channel')
      changes_json_native = arena.copy_text(changes_json)
      check(Native::QBLOX_UPDATE_IO_CHANNEL_CONFIG.call(cluster_native, slot_native, channel_native, changes_json_native))
      nil
    end
  end

  # Sets some values of a scope's configuration, as `qrace_control_qblox_update_sequencer_config` does
  # for a sequencer.
  def self.qblox_update_scope_config(cluster, slot, changes_json)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      changes_json_native = arena.copy_text(changes_json)
      check(Native::QBLOX_UPDATE_SCOPE_CONFIG.call(cluster_native, slot_native, changes_json_native))
      nil
    end
  end

  # Sets some values of a sequencer's configuration and leaves the rest as it is.
  #
  # `changes_json` is an object: each key is a JSON pointer into the configuration, such as
  # `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `QRACE_CONTROL_INVALID_INPUT` if
  # the configuration has no such value.
  def self.qblox_update_sequencer_config(cluster, slot, sequencer, changes_json)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      changes_json_native = arena.copy_text(changes_json)
      check(Native::QBLOX_UPDATE_SEQUENCER_CONFIG.call(cluster_native, slot_native, sequencer_native, changes_json_native))
      nil
    end
  end

  # Replaces the sequence of a sequencer.
  def self.qblox_upload_sequence(cluster, slot, sequencer, sequence)
    call([check_handle(cluster, QbloxCluster), check_handle(sequence, Sequence)]) do
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      sequence_native = (sequence&.address || 0)
      check(Native::QBLOX_UPLOAD_SEQUENCE.call(cluster_native, slot_native, sequencer_native, sequence_native))
      nil
    end
  end

  # Waits until every sequencer of the instructions has stopped. Fails with `QRACE_CONTROL_TIMEOUT`
  # if one is still running after `timeout_ms`, with `QRACE_CONTROL_INSTRUMENT_ERROR` if one stopped on an
  # error, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
  def self.qblox_wait_done(cluster, instructions, timeout_ms)
    call([check_handle(cluster, QbloxCluster), check_handle(instructions, ClusterInstructions)]) do
      cluster_native = (cluster&.address || 0)
      instructions_native = (instructions&.address || 0)
      timeout_ms_native = check_range(timeout_ms, 0, 0xFFFF_FFFF, 'timeout_ms')
      check(Native::QBLOX_WAIT_DONE.call(cluster_native, instructions_native, timeout_ms_native))
      nil
    end
  end

  # Waits until a sequencer is no longer running, then writes its status to `*report` as
  # `qrace_control_qblox_get_sequencer_status` does. Fails with `QRACE_CONTROL_TIMEOUT` if it is still running after
  # `timeout_ms`, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
  def self.qblox_wait_for_sequencer(cluster, slot, sequencer, timeout_ms)
    call([check_handle(cluster, QbloxCluster)]) do |arena|
      cluster_native = (cluster&.address || 0)
      slot_native = check_range(slot, 0, 0xFFFF_FFFF, 'slot')
      sequencer_native = check_range(sequencer, 0, 0xFFFF_FFFF, 'sequencer')
      timeout_ms_native = check_range(timeout_ms, 0, 0xFFFF_FFFF, 'timeout_ms')
      report_native = arena.allocate(8)
      check(Native::QBLOX_WAIT_FOR_SEQUENCER.call(cluster_native, slot_native, sequencer_native, timeout_ms_native, report_native))
      SequencerReport.new(read_numbers(report_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
  # that has a ramp, or `qrace_control_spi_rack_set_dacs_zero`.
  def self.ramp_control_is_ramping(control)
    call([check_handle(control, RampControl)]) do |arena|
      control_native = (control&.address || 0)
      is_ramping_native = arena.allocate(1)
      check(Native::RAMP_CONTROL_IS_RAMPING.call(control_native, is_ramping_native))
      (read_numbers(is_ramping_native, 1, 1, 'C').first != 0)
    end
  end

  # Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
  # on, and the call that ramps returns `QRACE_CONTROL_STOPPED`. `qrace_control_spi_rack_set_dacs_zero` is stopped
  # as a whole. Does nothing if no ramp is under way.
  def self.ramp_control_stop(control)
    call([check_handle(control, RampControl)]) do
      control_native = (control&.address || 0)
      check(Native::RAMP_CONTROL_STOP.call(control_native))
      nil
    end
  end

  # Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
  # in their order as strings. Its pointers are valid until the results are freed.
  def self.results_get(results, index)
    call([check_handle(results, Results)]) do |arena|
      results_native = (results&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      result_native = arena.allocate(88)
      check(Native::RESULTS_GET.call(results_native, index_native, result_native))
      read_acquisition_result(read_bytes(result_native, 88))
    end
  end

  # Writes to `*count` how many acquisition labels the results hold.
  def self.results_get_count(results)
    call([check_handle(results, Results)]) do |arena|
      results_native = (results&.address || 0)
      count_native = arena.allocate(8)
      check(Native::RESULTS_GET_COUNT.call(results_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Stops the run that was armed last: the call that waits for it stops every sequencer of the
  # cluster and returns `QRACE_CONTROL_STOPPED`, and so does one that waits for it later. The next run is
  # not stopped.
  def self.run_control_stop(control)
    call([check_handle(control, RunControl)]) do
      control_native = (control&.address || 0)
      check(Native::RUN_CONTROL_STOP.call(control_native))
      nil
    end
  end

  # Adds an operation where `placement` says, or, if it is null, where the one before it ends.
  # `constraints` are more places it may go. The operation is copied. The placement is checked
  # here: a label another operation has is `QRACE_CONTROL_INVALID_INPUT`. That each label it is placed
  # against is one an operation has is checked when the schedule is built.
  def self.schedule_builder_add(builder, operation, placement, constraints)
    call([check_handle(builder, ScheduleBuilder), check_handle(operation, Operation)]) do |arena|
      builder_native = (builder&.address || 0)
      operation_native = (operation&.address || 0)
      placement_native = arena.copy_structs([placement].compact) { |value| pack_placement(value, arena) }
      constraints_native = arena.copy_structs(constraints) { |value| pack_timing_constraint(value, arena) }
      constraint_count_native = get_length('constraint_count', constraints)
      check(Native::SCHEDULE_BUILDER_ADD.call(builder_native, operation_native, placement_native, constraints_native, constraint_count_native))
      nil
    end
  end

  # Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
  # left as it is, to add to and build again.
  #
  # On success `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
  def self.schedule_builder_build(builder)
    call([check_handle(builder, ScheduleBuilder)]) do |arena|
      builder_native = (builder&.address || 0)
      schedule_native = arena.allocate(8)
      check(Native::SCHEDULE_BUILDER_BUILD.call(builder_native, schedule_native))
      Schedule.new(read_numbers(schedule_native, 1, 8, 'J').first)
    end
  end

  # Starts a schedule called `name`, which may be null for none, run `repetitions` times.
  #
  # On success `*builder` is a handle to free with `qrace_control_schedule_builder_free`; on failure it is
  # null.
  def self.schedule_builder_new(name_, repetitions)
    call([]) do |arena|
      name_native = arena.copy_text(name_)
      repetitions_native = check_range(repetitions, 0, 0xFFFF_FFFF, 'repetitions')
      builder_native = arena.allocate(8)
      check(Native::SCHEDULE_BUILDER_NEW.call(name_native, repetitions_native, builder_native))
      ScheduleBuilder.new(read_numbers(builder_native, 1, 8, 'J').first)
    end
  end

  # Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
  # configuration's.
  def self.schedule_builder_set_clock(builder, clock, frequency)
    call([check_handle(builder, ScheduleBuilder)]) do |arena|
      builder_native = (builder&.address || 0)
      clock_native = arena.copy_text(clock)
      frequency_native = check_number(frequency, 'frequency')
      check(Native::SCHEDULE_BUILDER_SET_CLOCK.call(builder_native, clock_native, frequency_native))
      nil
    end
  end

  # Gives the schedule a length, in seconds: its operations end within it, and what follows it
  # waits for all of it.
  def self.schedule_builder_set_duration(builder, duration)
    call([check_handle(builder, ScheduleBuilder)]) do
      builder_native = (builder&.address || 0)
      duration_native = check_number(duration, 'duration')
      check(Native::SCHEDULE_BUILDER_SET_DURATION.call(builder_native, duration_native))
      nil
    end
  end

  # Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
  # `clocks` and `operations`. Free it with `qrace_control_schedule_free`.
  def self.schedule_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(FORMAT, format, 'format')
      schedule_native = arena.allocate(8)
      check(Native::SCHEDULE_READ.call(text_native, format_native, schedule_native))
      Schedule.new(read_numbers(schedule_native, 1, 8, 'J').first)
    end
  end

  # Writes a schedule to `*json`. Free it with `qrace_control_free_string`.
  def self.schedule_to_json(schedule)
    call([check_handle(schedule, Schedule)]) do |arena|
      schedule_native = (schedule&.address || 0)
      json_native = arena.allocate(8)
      check(Native::SCHEDULE_TO_JSON.call(schedule_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Makes a copy of a schedule that is run `repetitions` times, at least once. On success
  # `*repeated` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
  def self.schedule_with_repetitions(schedule, repetitions)
    call([check_handle(schedule, Schedule)]) do |arena|
      schedule_native = (schedule&.address || 0)
      repetitions_native = check_range(repetitions, 0, 0xFFFF_FFFF, 'repetitions')
      repeated_native = arena.allocate(8)
      check(Native::SCHEDULE_WITH_REPETITIONS.call(schedule_native, repetitions_native, repeated_native))
      Schedule.new(read_numbers(repeated_native, 1, 8, 'J').first)
    end
  end

  # Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
  # `qrace_control_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
  # null.
  #
  # On success `*sequence` is a handle to free with `qrace_control_sequence_free`; on failure it is null. A
  # program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
  # a sample outside -1 to 1 are `QRACE_CONTROL_INVALID_INPUT`.
  def self.sequence_new(program, waveforms, weights, acquisitions)
    call([]) do |arena|
      program_native = arena.copy_text(program)
      waveforms_native = arena.copy_structs(waveforms) { |value| pack_waveform(value, arena) }
      waveform_count_native = get_length('waveform_count', waveforms)
      weights_native = arena.copy_structs(weights) { |value| pack_waveform(value, arena) }
      weight_count_native = get_length('weight_count', weights)
      acquisitions_native = arena.copy_structs(acquisitions) { |value| pack_acquisition_spec(value, arena) }
      acquisition_count_native = get_length('acquisition_count', acquisitions)
      sequence_native = arena.allocate(8)
      check(Native::SEQUENCE_NEW.call(program_native, waveforms_native, waveform_count_native, weights_native, weight_count_native, acquisitions_native, acquisition_count_native, sequence_native))
      Sequence.new(read_numbers(sequence_native, 1, 8, 'J').first)
    end
  end

  # Reads what a sequencer runs from JSON, in the layout of qblox-instruments' sequence files:
  # `program`, and `waveforms`, `weights` and `acquisitions` by name, each of which may be left
  # out; one that is `null` counts as left out. It is checked as `qrace_control_sequence_new` checks it. An attribute a sequence lacks, a name that
  # is given twice and a list where an object belongs are refused. Free it with
  # `qrace_control_sequence_free`.
  def self.sequence_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(FORMAT, format, 'format')
      sequence_native = arena.allocate(8)
      check(Native::SEQUENCE_READ.call(text_native, format_native, sequence_native))
      Sequence.new(read_numbers(sequence_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*status` the status a report holds. Its pointers are valid until the report is
  # freed.
  def self.sequencer_report_get(report)
    call([check_handle(report, SequencerReport)]) do |arena|
      report_native = (report&.address || 0)
      status_native = arena.allocate(72)
      check(Native::SEQUENCER_REPORT_GET.call(report_native, status_native))
      read_sequencer_status(read_bytes(status_native, 72))
    end
  end

  # Adds the couplers of an SPI configuration, to set the current of each by its name: the S4g that
  # each is on, unless it was added before, and the ramp of its DAC. Nothing that the rack outputs
  # changes. `spi_config` is the text of an `spi_config.toml`, which qrace-tuner reads too.
  def self.spi_rack_add_couplers(rack, spi_config)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      spi_config_native = arena.copy_text(spi_config)
      check(Native::SPI_RACK_ADD_COUPLERS.call(rack_native, spi_config_native))
      nil
    end
  end

  # Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
  # Nothing they output changes. A module is added before its DACs are used.
  def self.spi_rack_add_spi_module(rack, address, module_type)
    call([check_handle(rack, SpiRack)]) do
      rack_native = (rack&.address || 0)
      address_native = check_range(address, 0, 0xFF, 'address')
      module_type_native = get_number(SPI_MODULE_TYPE, module_type, 'module_type')
      check(Native::SPI_RACK_ADD_SPI_MODULE.call(rack_native, address_native, module_type_native))
      nil
    end
  end

  # Makes a DAC go to each new value at once, which is how a DAC starts.
  def self.spi_rack_clear_ramp(rack, module_, dac)
    call([check_handle(rack, SpiRack)]) do
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      check(Native::SPI_RACK_CLEAR_RAMP.call(rack_native, module_native, dac_native))
      nil
    end
  end

  # Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
  # unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
  # the TCP socket of an emulated rack.
  #
  # `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
  # handle to close with `qrace_control_spi_rack_close`; on failure it is null.
  def self.spi_rack_connect(port, timeout_ms)
    call([]) do |arena|
      port_native = arena.copy_text(port)
      timeout_ms_native = check_range(timeout_ms, 0, 0xFFFF_FFFF, 'timeout_ms')
      rack_native = arena.allocate(8)
      check(Native::SPI_RACK_CONNECT.call(port_native, timeout_ms_native, rack_native))
      SpiRack.new(read_numbers(rack_native, 1, 8, 'J').first)
    end
  end

  # Writes the positive and the negative battery voltage, in volts, to `*positive` and
  # `*negative`.
  def self.spi_rack_get_battery_voltages(rack)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      positive_native = arena.allocate(8)
      negative_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_BATTERY_VOLTAGES.call(rack_native, positive_native, negative_native))
      {
        positive: read_numbers(positive_native, 1, 8, 'd').first,
        negative: read_numbers(negative_native, 1, 8, 'd').first,
      }
    end
  end

  # Writes the current, in amperes, that biases a coupler to `*current`.
  def self.spi_rack_get_coupler_current(rack, coupler)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      coupler_native = arena.copy_text(coupler)
      current_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_COUPLER_CURRENT.call(rack_native, coupler_native, current_native))
      read_numbers(current_native, 1, 8, 'd').first
    end
  end

  # Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
  def self.spi_rack_get_current(rack, module_, dac)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      current_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_CURRENT.call(rack_native, module_native, dac_native, current_native))
      read_numbers(current_native, 1, 8, 'd').first
    end
  end

  # Writes the firmware version of the controller to `*text`, as plain text. Free it with
  # `qrace_control_free_string`.
  def self.spi_rack_get_firmware_version(rack)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      text_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_FIRMWARE_VERSION.call(rack_native, text_native))
      take_text(read_numbers(text_native, 1, 8, 'J').first)
    end
  end

  # Writes the modules that were added to `*modules`.
  def self.spi_rack_get_modules(rack)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      modules_native = arena.allocate(128)
      check(Native::SPI_RACK_GET_MODULES.call(rack_native, modules_native))
      read_spi_modules(read_bytes(modules_native, 128))
    end
  end

  # Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
  def self.spi_rack_get_ramp(rack, module_, dac)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      rate_native = arena.allocate(8)
      max_step_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_RAMP.call(rack_native, module_native, dac_native, rate_native, max_step_native))
      {
        rate: read_numbers(rate_native, 1, 8, 'd').first,
        max_step: read_numbers(max_step_native, 1, 8, 'd').first,
      }
    end
  end

  # Writes a handle to what stops the ramps of a rack to `*control`. Free it with
  # `qrace_control_ramp_control_free`; on failure it is null.
  #
  # Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
  # holds it until it is done. The control is then used from another thread.
  def self.spi_rack_get_ramp_control(rack)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      control_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_RAMP_CONTROL.call(rack_native, control_native))
      RampControl.new(read_numbers(control_native, 1, 8, 'J').first)
    end
  end

  # Writes the span of a DAC to `*span`.
  def self.spi_rack_get_span(rack, module_, dac)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      span_native = arena.allocate(4)
      check(Native::SPI_RACK_GET_SPAN.call(rack_native, module_native, dac_native, span_native))
      get_choice(SPAN, read_numbers(span_native, 1, 4, 'l').first)
    end
  end

  # Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
  def self.spi_rack_get_stepsize(rack, module_, dac)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      stepsize_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_STEPSIZE.call(rack_native, module_native, dac_native, stepsize_native))
      read_numbers(stepsize_native, 1, 8, 'd').first
    end
  end

  # Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
  def self.spi_rack_get_temperature(rack)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      temperature_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_TEMPERATURE.call(rack_native, temperature_native))
      read_numbers(temperature_native, 1, 8, 'd').first
    end
  end

  # Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
  def self.spi_rack_get_voltage(rack, module_, dac)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      voltage_native = arena.allocate(8)
      check(Native::SPI_RACK_GET_VOLTAGE.call(rack_native, module_native, dac_native, voltage_native))
      read_numbers(voltage_native, 1, 8, 'd').first
    end
  end

  # Sets the current, in amperes, that biases a coupler. It must be within the coupler's
  # `max_current`, either way. This returns when the coupler's ramp is done.
  def self.spi_rack_set_coupler_current(rack, coupler, current)
    call([check_handle(rack, SpiRack)]) do |arena|
      rack_native = (rack&.address || 0)
      coupler_native = arena.copy_text(coupler)
      current_native = check_number(current, 'current')
      check(Native::SPI_RACK_SET_COUPLER_CURRENT.call(rack_native, coupler_native, current_native))
      nil
    end
  end

  # Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
  # must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
  # done.
  def self.spi_rack_set_current(rack, module_, dac, current)
    call([check_handle(rack, SpiRack)]) do
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      current_native = check_number(current, 'current')
      check(Native::SPI_RACK_SET_CURRENT.call(rack_native, module_native, dac_native, current_native))
      nil
    end
  end

  # Sets every DAC of every module that was added to 0, each by its ramp if it has one.
  def self.spi_rack_set_dacs_zero(rack)
    call([check_handle(rack, SpiRack)]) do
      rack_native = (rack&.address || 0)
      check(Native::SPI_RACK_SET_DACS_ZERO.call(rack_native))
      nil
    end
  end

  # Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
  # `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
  # to cross the widest span of the module is taken for a mistake, and refused.
  def self.spi_rack_set_ramp(rack, module_, dac, rate, max_step)
    call([check_handle(rack, SpiRack)]) do
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      rate_native = check_number(rate, 'rate')
      max_step_native = check_number(max_step, 'max_step')
      check(Native::SPI_RACK_SET_RAMP.call(rack_native, module_native, dac_native, rate_native, max_step_native))
      nil
    end
  end

  # Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
  # hold that.
  def self.spi_rack_set_span(rack, module_, dac, span)
    call([check_handle(rack, SpiRack)]) do
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      span_native = get_number(SPAN, span, 'span')
      check(Native::SPI_RACK_SET_SPAN.call(rack_native, module_native, dac_native, span_native))
      nil
    end
  end

  # Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
  # be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
  def self.spi_rack_set_voltage(rack, module_, dac, voltage)
    call([check_handle(rack, SpiRack)]) do
      rack_native = (rack&.address || 0)
      module_native = check_range(module_, 0, 0xFF, 'module')
      dac_native = check_range(dac, 0, 0xFF, 'dac')
      voltage_native = check_number(voltage, 'voltage')
      check(Native::SPI_RACK_SET_VOLTAGE.call(rack_native, module_native, dac_native, voltage_native))
      nil
    end
  end

  # Reads a timed schedule from JSON. Free it with `qrace_control_timed_schedule_free`.
  def self.timed_schedule_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(FORMAT, format, 'format')
      schedule_native = arena.allocate(8)
      check(Native::TIMED_SCHEDULE_READ.call(text_native, format_native, schedule_native))
      TimedSchedule.new(read_numbers(schedule_native, 1, 8, 'J').first)
    end
  end

  # Writes a timed schedule to `*json`. Free it with `qrace_control_free_string`.
  def self.timed_schedule_to_json(schedule)
    call([check_handle(schedule, TimedSchedule)]) do |arena|
      schedule_native = (schedule&.address || 0)
      json_native = arena.allocate(8)
      check(Native::TIMED_SCHEDULE_TO_JSON.call(schedule_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end
end
