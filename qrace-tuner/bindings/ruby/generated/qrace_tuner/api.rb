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
# Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

require_relative 'enums'
require_relative 'handles'
require_relative 'native'
require_relative 'runtime'
require_relative 'structs'

module QraceTunerLayer
  # The version of the library this was generated from.
  VERSION = '2027.1.9'

  # Raises the error of a call, if it failed.
  def self.check(status)
    return if status.zero?

    raise Qrace::Tuner::Error.new(
      get_choice(STATUS, status),
      read_text(Native::LAST_ERROR_MESSAGE.call.to_i),
      0,
      0,
      nil
    )
  end

  # Reads a text the library gave away, and frees it.
  def self.take_text(address)
    read_text(address)
  ensure
    Native::FREE_STRING.call(address)
  end

  # Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
  # with `qrace_tuner_fits_free`.
  def self.analyse(node, dataset, element)
    call([check_handle(dataset, Dataset)]) do |arena|
      node_native = arena.copy_text(node)
      dataset_native = (dataset&.address || 0)
      element_native = arena.copy_text(element)
      fits_native = arena.allocate(8)
      check(Native::ANALYSE.call(node_native, dataset_native, element_native, fits_native))
      Fits.new(read_numbers(fits_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
  def self.dataset_get_attributes(dataset)
    call([check_handle(dataset, Dataset)]) do |arena|
      dataset_native = (dataset&.address || 0)
      attributes_native = arena.allocate(8)
      check(Native::DATASET_GET_ATTRIBUTES.call(dataset_native, attributes_native))
      read_text(read_numbers(attributes_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*axis` the axis at `index`, from 0, in the order of their names.
  def self.dataset_get_axis(dataset, index)
    call([check_handle(dataset, Dataset)]) do |arena|
      dataset_native = (dataset&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      axis_native = arena.allocate(32)
      check(Native::DATASET_GET_AXIS.call(dataset_native, index_native, axis_native))
      read_axis(read_bytes(axis_native, 32))
    end
  end

  # Writes to `*count` how many axes the dataset has.
  def self.dataset_get_axis_count(dataset)
    call([check_handle(dataset, Dataset)]) do |arena|
      dataset_native = (dataset&.address || 0)
      count_native = arena.allocate(8)
      check(Native::DATASET_GET_AXIS_COUNT.call(dataset_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Writes to `*variable` the variable at `index`, from 0, in the order of their names.
  def self.dataset_get_variable(dataset, index)
    call([check_handle(dataset, Dataset)]) do |arena|
      dataset_native = (dataset&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      variable_native = arena.allocate(56)
      check(Native::DATASET_GET_VARIABLE.call(dataset_native, index_native, variable_native))
      read_variable(read_bytes(variable_native, 56))
    end
  end

  # Writes to `*count` how many variables the dataset has.
  def self.dataset_get_variable_count(dataset)
    call([check_handle(dataset, Dataset)]) do |arena|
      dataset_native = (dataset&.address || 0)
      count_native = arena.allocate(8)
      check(Native::DATASET_GET_VARIABLE_COUNT.call(dataset_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
  # caller's, to free with `qrace_tuner_dataset_free`.
  def self.dataset_read(path)
    call([]) do |arena|
      path_native = arena.copy_text(path)
      dataset_native = arena.allocate(8)
      check(Native::DATASET_READ.call(path_native, dataset_native))
      Dataset.new(read_numbers(dataset_native, 1, 8, 'J').first)
    end
  end

  # Reads a device configuration from TOML or JSON text, and checks it.
  #
  # On success `*config` is a handle to free with `qrace_tuner_device_config_free`; on failure it is null.
  # Text that is not a device configuration, or a format it is not read from, is `QRACE_TUNER_INVALID_INPUT`.
  def self.device_config_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      config_native = arena.allocate(8)
      check(Native::DEVICE_CONFIG_READ.call(text_native, format_native, config_native))
      DeviceConfig.new(read_numbers(config_native, 1, 8, 'J').first)
    end
  end

  # Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
  # `qrace_tuner_free_string`.
  def self.device_config_to_json(config)
    call([check_handle(config, DeviceConfig)]) do |arena|
      config_native = (config&.address || 0)
      json_native = arena.allocate(8)
      check(Native::DEVICE_CONFIG_TO_JSON.call(config_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
  # values, and each status `calibrated` or `not_calibrated`. Free it with `qrace_tuner_device_state_free`.
  def self.device_state_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      state_native = arena.allocate(8)
      check(Native::DEVICE_STATE_READ.call(text_native, format_native, state_native))
      DeviceState.new(read_numbers(state_native, 1, 8, 'J').first)
    end
  end

  # Writes a device state to `*toml` as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
  # The couplers are numbered from 0, in the order of their names. Free it with `qrace_tuner_free_string`.
  def self.device_state_to_calibration_seed(state)
    call([check_handle(state, DeviceState)]) do |arena|
      state_native = (state&.address || 0)
      toml_native = arena.allocate(8)
      check(Native::DEVICE_STATE_TO_CALIBRATION_SEED.call(state_native, toml_native))
      take_text(read_numbers(toml_native, 1, 8, 'J').first)
    end
  end

  # Writes a device state to `*json`, as a run's `results.json`. Free it with `qrace_tuner_free_string`.
  def self.device_state_to_json(state)
    call([check_handle(state, DeviceState)]) do |arena|
      state_native = (state&.address || 0)
      json_native = arena.allocate(8)
      check(Native::DEVICE_STATE_TO_JSON.call(state_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*fit` the value at `index`, from 0, in the order of their names.
  def self.fits_get(fits, index)
    call([check_handle(fits, Fits)]) do |arena|
      fits_native = (fits&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      fit_native = arena.allocate(32)
      check(Native::FITS_GET.call(fits_native, index_native, fit_native))
      read_fit(read_bytes(fit_native, 32))
    end
  end

  # Writes to `*count` how many values the fits hold.
  def self.fits_get_count(fits)
    call([check_handle(fits, Fits)]) do |arena|
      fits_native = (fits&.address || 0)
      count_native = arena.allocate(8)
      check(Native::FITS_GET_COUNT.call(fits_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
  # run the calibrated gates through qrace-control. The text is the caller's, to free with
  # `qrace_tuner_free_string`.
  def self.get_device_file(session)
    call([check_handle(session, Session)]) do |arena|
      session_native = (session&.address || 0)
      openpulse_native = arena.allocate(8)
      check(Native::GET_DEVICE_FILE.call(session_native, openpulse_native))
      take_text(read_numbers(openpulse_native, 1, 8, 'J').first)
    end
  end

  # The device state: each element's values, and its status per node, which a later session may start from.
  # It is the caller's, to free with `qrace_tuner_device_state_free`.
  def self.get_device_state(session)
    call([check_handle(session, Session)]) do |arena|
      session_native = (session&.address || 0)
      state_native = arena.allocate(8)
      check(Native::GET_DEVICE_STATE.call(session_native, state_native))
      DeviceState.new(read_numbers(state_native, 1, 8, 'J').first)
    end
  end

  # Reads a hardware configuration from JSON or YAML text, and checks it as qrace-control's
  # `qrace_control_hardware_config_read` does. Free it with `qrace_tuner_hardware_config_free`.
  def self.hardware_config_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      config_native = arena.allocate(8)
      check(Native::HARDWARE_CONFIG_READ.call(text_native, format_native, config_native))
      HardwareConfig.new(read_numbers(config_native, 1, 8, 'J').first)
    end
  end

  # Writes a hardware configuration to `*json`. Free it with `qrace_tuner_free_string`.
  def self.hardware_config_to_json(config)
    call([check_handle(config, HardwareConfig)]) do |arena|
      config_native = (config&.address || 0)
      json_native = arena.allocate(8)
      check(Native::HARDWARE_CONFIG_TO_JSON.call(config_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Reads limits from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
  # configuration. Free them with `qrace_tuner_limits_free`.
  def self.limits_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      limits_native = arena.allocate(8)
      check(Native::LIMITS_READ.call(text_native, format_native, limits_native))
      Limits.new(read_numbers(limits_native, 1, 8, 'J').first)
    end
  end

  # Writes limits to `*json`. Free it with `qrace_tuner_free_string`.
  def self.limits_to_json(limits)
    call([check_handle(limits, Limits)]) do |arena|
      limits_native = (limits&.address || 0)
      json_native = arena.allocate(8)
      check(Native::LIMITS_TO_JSON.call(limits_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Reads a node configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
  # configuration. Free it with `qrace_tuner_node_config_free`.
  def self.node_config_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      config_native = arena.allocate(8)
      check(Native::NODE_CONFIG_READ.call(text_native, format_native, config_native))
      NodeConfig.new(read_numbers(config_native, 1, 8, 'J').first)
    end
  end

  # Writes a node configuration to `*json`. Free it with `qrace_tuner_free_string`.
  def self.node_config_to_json(config)
    call([check_handle(config, NodeConfig)]) do |arena|
      config_native = (config&.address || 0)
      json_native = arena.allocate(8)
      check(Native::NODE_CONFIG_TO_JSON.call(config_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
  # The session is the caller's, to close with `qrace_tuner_close`.
  def self.open(config)
    call([check_handle(config, SessionConfig)]) do |arena|
      config_native = (config&.address || 0)
      session_native = arena.allocate(8)
      check(Native::OPEN.call(config_native, session_native))
      Session.new(read_numbers(session_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
  # of it.
  def self.run_get(run, index)
    call([check_handle(run, Run)]) do |arena|
      run_native = (run&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      outcome_native = arena.allocate(24)
      check(Native::RUN_GET.call(run_native, index_native, outcome_native))
      read_outcome(read_bytes(outcome_native, 24))
    end
  end

  # Writes to `*count` how many elements the node ran for.
  def self.run_get_count(run)
    call([check_handle(run, Run)]) do |arena|
      run_native = (run&.address || 0)
      count_native = arena.allocate(8)
      check(Native::RUN_GET_COUNT.call(run_native, count_native))
      read_numbers(count_native, 1, 8, 'J').first
    end
  end

  # What the node measured. The dataset is the caller's, to free with `qrace_tuner_dataset_free`, and may outlive the
  # run.
  def self.run_get_dataset(run)
    call([check_handle(run, Run)]) do |arena|
      run_native = (run&.address || 0)
      dataset_native = arena.allocate(8)
      check(Native::RUN_GET_DATASET.call(run_native, dataset_native))
      Dataset.new(read_numbers(dataset_native, 1, 8, 'J').first)
    end
  end

  # What the node found of the element at `index`, from 0. That of an element that is not calibrated is
  # `QRACE_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `qrace_tuner_fits_free`, and may outlive the run.
  def self.run_get_fits(run, index)
    call([check_handle(run, Run)]) do |arena|
      run_native = (run&.address || 0)
      index_native = check_range(index, 0, 0xFFFF_FFFF_FFFF_FFFF, 'index')
      fits_native = arena.allocate(8)
      check(Native::RUN_GET_FITS.call(run_native, index_native, fits_native))
      Fits.new(read_numbers(fits_native, 1, 8, 'J').first)
    end
  end

  # Writes to `*node` the name of the node that ran. It is valid until the run is freed.
  def self.run_get_node(run)
    call([check_handle(run, Run)]) do |arena|
      run_native = (run&.address || 0)
      node_native = arena.allocate(8)
      check(Native::RUN_GET_NODE.call(run_native, node_native))
      read_text(read_numbers(node_native, 1, 8, 'J').first)
    end
  end

  # Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
  # fits or failure, and its dataset. The run is the caller's, to free with `qrace_tuner_run_free`.
  def self.run_node(session, node)
    call([check_handle(session, Session)]) do |arena|
      session_native = (session&.address || 0)
      node_native = arena.copy_text(node)
      run_native = arena.allocate(8)
      check(Native::RUN_NODE.call(session_native, node_native, run_native))
      Run.new(read_numbers(run_native, 1, 8, 'J').first)
    end
  end

  # Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
  def self.session_config_add_cluster(config, name_, address)
    call([check_handle(config, SessionConfig)]) do |arena|
      config_native = (config&.address || 0)
      name_native = arena.copy_text(name_)
      address_native = arena.copy_text(address)
      check(Native::SESSION_CONFIG_ADD_CLUSTER.call(config_native, name_native, address_native))
      nil
    end
  end

  # Sets the nodes that `node` runs after, in place of those it runs after in the graph.
  def self.session_config_add_dependency(config, node, nodes)
    call([check_handle(config, SessionConfig)]) do |arena|
      config_native = (config&.address || 0)
      node_native = arena.copy_text(node)
      nodes_native = arena.copy_numbers(nodes, 'J') { |value| arena.copy_text(value) }
      node_count_native = get_length('node_count', nodes)
      check(Native::SESSION_CONFIG_ADD_DEPENDENCY.call(config_native, node_native, nodes_native, node_count_native))
      nil
    end
  end

  # Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
  # The address of each cluster of the hardware configuration is still to be added. The documents are copied:
  # they may be freed once it returns. Free it with `qrace_tuner_session_config_free`.
  def self.session_config_new(qubits, device_config, hardware_config)
    call([check_handle(device_config, DeviceConfig), check_handle(hardware_config, HardwareConfig)]) do |arena|
      qubits_native = arena.copy_numbers(qubits, 'J') { |value| arena.copy_text(value) }
      qubit_count_native = get_length('qubit_count', qubits)
      device_config_native = (device_config&.address || 0)
      hardware_config_native = (hardware_config&.address || 0)
      config_native = arena.allocate(8)
      check(Native::SESSION_CONFIG_NEW.call(qubits_native, qubit_count_native, device_config_native, hardware_config_native, config_native))
      SessionConfig.new(read_numbers(config_native, 1, 8, 'J').first)
    end
  end

  # Sets the couplers to tune, each of two of the qubits. They need `qrace_tuner_session_config_set_spi`.
  def self.session_config_set_couplers(config, couplers)
    call([check_handle(config, SessionConfig)]) do |arena|
      config_native = (config&.address || 0)
      couplers_native = arena.copy_numbers(couplers, 'J') { |value| arena.copy_text(value) }
      coupler_count_native = get_length('coupler_count', couplers)
      check(Native::SESSION_CONFIG_SET_COUPLERS.call(config_native, couplers_native, coupler_count_native))
      nil
    end
  end

  # Sets how far the session may go: what is beyond a limit fails its node before it is played or set.
  def self.session_config_set_limits(config, limits)
    call([check_handle(config, SessionConfig), check_handle(limits, Limits)]) do
      config_native = (config&.address || 0)
      limits_native = (limits&.address || 0)
      check(Native::SESSION_CONFIG_SET_LIMITS.call(config_native, limits_native))
      nil
    end
  end

  # Sets how each node is run, in place of the defaults.
  def self.session_config_set_node_config(config, node_config)
    call([check_handle(config, SessionConfig), check_handle(node_config, NodeConfig)]) do
      config_native = (config&.address || 0)
      node_config_native = (node_config&.address || 0)
      check(Native::SESSION_CONFIG_SET_NODE_CONFIG.call(config_native, node_config_native))
      nil
    end
  end

  # Sets the folder that what the session measures and finds is written to. Nothing is written without one.
  def self.session_config_set_output(config, output)
    call([check_handle(config, SessionConfig)]) do |arena|
      config_native = (config&.address || 0)
      output_native = arena.copy_text(output)
      check(Native::SESSION_CONFIG_SET_OUTPUT.call(config_native, output_native))
      nil
    end
  end

  # Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
  # port or `socket://HOST:PORT`.
  def self.session_config_set_spi(config, spi_config, spi_port)
    call([check_handle(config, SessionConfig), check_handle(spi_config, SpiConfig)]) do |arena|
      config_native = (config&.address || 0)
      spi_config_native = (spi_config&.address || 0)
      spi_port_native = arena.copy_text(spi_port)
      check(Native::SESSION_CONFIG_SET_SPI.call(config_native, spi_config_native, spi_port_native))
      nil
    end
  end

  # Sets what an earlier session found, laid over the device configuration.
  def self.session_config_set_start(config, start)
    call([check_handle(config, SessionConfig), check_handle(start, DeviceState)]) do
      config_native = (config&.address || 0)
      start_native = (start&.address || 0)
      check(Native::SESSION_CONFIG_SET_START.call(config_native, start_native))
      nil
    end
  end

  # Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
  # this is not called.
  def self.session_config_set_timeout(config, timeout_ms)
    call([check_handle(config, SessionConfig)]) do
      config_native = (config&.address || 0)
      timeout_ms_native = check_range(timeout_ms, 0, 0xFFFF_FFFF_FFFF_FFFF, 'timeout_ms')
      check(Native::SESSION_CONFIG_SET_TIMEOUT.call(config_native, timeout_ms_native))
      nil
    end
  end

  # Reads an SPI configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
  # configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
  # `qrace_tuner_spi_config_free`.
  def self.spi_config_read(text, format)
    call([]) do |arena|
      text_native = arena.copy_text(text)
      format_native = get_number(QRACE_CONTROL_FORMAT, format, 'format')
      config_native = arena.allocate(8)
      check(Native::SPI_CONFIG_READ.call(text_native, format_native, config_native))
      SpiConfig.new(read_numbers(config_native, 1, 8, 'J').first)
    end
  end

  # Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
  # `qrace_tuner_free_string`.
  def self.spi_config_to_json(config)
    call([check_handle(config, SpiConfig)]) do |arena|
      config_native = (config&.address || 0)
      json_native = arena.allocate(8)
      check(Native::SPI_CONFIG_TO_JSON.call(config_native, json_native))
      take_text(read_numbers(json_native, 1, 8, 'J').first)
    end
  end

  # Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
  # depend on; one that fails a node is not run for the nodes after it. The tune is as `qrace_tuner_start_tune`'s.
  def self.start_nodes(session, nodes)
    call([check_handle(session, Session)]) do |arena|
      session_native = (session&.address || 0)
      nodes_native = arena.copy_numbers(nodes, 'J') { |value| arena.copy_text(value) }
      node_count_native = get_length('node_count', nodes)
      tune_native = arena.allocate(8)
      check(Native::START_NODES.call(session_native, nodes_native, node_count_native, tune_native))
      Tune.new(read_numbers(tune_native, 1, 8, 'J').first)
    end
  end

  # Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
  # with `qrace_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
  # its end or is freed, the session refuses other calls but `qrace_tuner_stop`. The tune is the
  # caller's, to free with `qrace_tuner_tune_free`.
  def self.start_tune(session, target)
    call([check_handle(session, Session)]) do |arena|
      session_native = (session&.address || 0)
      target_native = arena.copy_text(target)
      tune_native = arena.allocate(8)
      check(Native::START_TUNE.call(session_native, target_native, tune_native))
      Tune.new(read_numbers(tune_native, 1, 8, 'J').first)
    end
  end

  # Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
  # `qrace_tuner_run_node`, before its next current: the call that runs it then returns `QRACE_TUNER_STOPPED`, and the
  # couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
  # ignored.
  def self.stop(session)
    call([check_handle(session, Session)]) do
      session_native = (session&.address || 0)
      Native::STOP.call(session_native)
      nil
    end
  end

  # Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
  # false once every node has run. What ends a tune early, such as `qrace_tuner_stop` or a lost connection, is the
  # status of the call that would have given the event after it.
  def self.tune_advance(tune)
    call([check_handle(tune, Tune)]) do |arena|
      tune_native = (tune&.address || 0)
      has_event_native = arena.allocate(1)
      check(Native::TUNE_ADVANCE.call(tune_native, has_event_native))
      (read_numbers(has_event_native, 1, 1, 'C').first != 0)
    end
  end

  # Ends a tune before its last event: stops it, as `qrace_tuner_stop` does, and waits until the node in hand has run.
  # The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
  def self.tune_end(tune)
    call([check_handle(tune, Tune)]) do
      tune_native = (tune&.address || 0)
      check(Native::TUNE_END.call(tune_native))
      nil
    end
  end

  # Writes to `*event` the event a tune is at. A tune is at none before `qrace_tuner_tune_advance` gives the first and
  # after the last, which is `QRACE_TUNER_INVALID_INPUT`.
  def self.tune_get_event(tune)
    call([check_handle(tune, Tune)]) do |arena|
      tune_native = (tune&.address || 0)
      event_native = arena.allocate(32)
      check(Native::TUNE_GET_EVENT.call(tune_native, event_native))
      read_event(read_bytes(event_native, 32))
    end
  end

  # What the node found and measured whose end a tune is at. At the start of one it is `QRACE_TUNER_INVALID_INPUT`. The
  # run is the caller's, to free with `qrace_tuner_run_free`, and may outlive the tune.
  def self.tune_get_run(tune)
    call([check_handle(tune, Tune)]) do |arena|
      tune_native = (tune&.address || 0)
      run_native = arena.allocate(8)
      check(Native::TUNE_GET_RUN.call(tune_native, run_native))
      Run.new(read_numbers(run_native, 1, 8, 'J').first)
    end
  end
end
