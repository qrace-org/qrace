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

# The version of the library this was generated from.
QRACE_TUNER_VERSION <- "2027.1.8"

# Gives back what a call gave, or stops if it failed.
qrace_tuner_check <- function(result) {
  if (inherits(result, "qrace_tuner_failure")) {
    stop(library_failure(result$status, result$message, result$line, result$column, result$detail))
  }
  result
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_dataset_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_dataset_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_device_config_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_device_config_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_device_state_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_device_state_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_fits_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_fits_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_hardware_config_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_hardware_config_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_limits_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_limits_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_node_config_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_node_config_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_run_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_run_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_close <- function(handle) {
  invisible(.Call(C_qrace_tuner_close, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_session_config_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_session_config_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_spi_config_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_spi_config_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_tuner_tune_free <- function(handle) {
  invisible(.Call(C_qrace_tuner_tune_free, handle))
}

# Analyses a dataset for one element, with no instrument, and gives what it found: fits the caller frees
# with `qrace_tuner_fits_free`.
qrace_tuner_analyse <- function(node, dataset, element) {
  qrace_tuner_check(.Call(C_qrace_tuner_analyse, node, dataset, element))
}

# Writes to `*attributes` what the dataset was run with, a JSON object. It is the dataset's: do not free it.
qrace_tuner_dataset_get_attributes <- function(dataset) {
  qrace_tuner_check(.Call(C_qrace_tuner_dataset_get_attributes, dataset))
}

# Writes to `*axis` the axis at `index`, from 0, in the order of their names.
qrace_tuner_dataset_get_axis <- function(dataset, index) {
  qrace_tuner_check(.Call(C_qrace_tuner_dataset_get_axis, dataset, index))
}

# Writes to `*count` how many axes the dataset has.
qrace_tuner_dataset_get_axis_count <- function(dataset) {
  qrace_tuner_check(.Call(C_qrace_tuner_dataset_get_axis_count, dataset))
}

# Writes to `*variable` the variable at `index`, from 0, in the order of their names.
qrace_tuner_dataset_get_variable <- function(dataset, index) {
  qrace_tuner_check(.Call(C_qrace_tuner_dataset_get_variable, dataset, index))
}

# Writes to `*count` how many variables the dataset has.
qrace_tuner_dataset_get_variable_count <- function(dataset) {
  qrace_tuner_check(.Call(C_qrace_tuner_dataset_get_variable_count, dataset))
}

# Reads the dataset recorded in the folder at `path`, as a session with an output writes it. It is the
# caller's, to free with `qrace_tuner_dataset_free`.
qrace_tuner_dataset_read <- function(path) {
  qrace_tuner_check(.Call(C_qrace_tuner_dataset_read, path))
}

# Reads a device configuration from TOML or JSON text, and checks it.
#
# On success `*config` is a handle to free with `qrace_tuner_device_config_free`; on failure it is null.
# Text that is not a device configuration, or a format it is not read from, is `QRACE_TUNER_INVALID_INPUT`.
qrace_tuner_device_config_read <- function(text, format) {
  qrace_tuner_check(.Call(C_qrace_tuner_device_config_read, text, format))
}

# Writes a device configuration to `*json`, each element with its `all` section under it. Free it with
# `qrace_tuner_free_string`.
qrace_tuner_device_config_to_json <- function(config) {
  qrace_tuner_check(.Call(C_qrace_tuner_device_config_to_json, config))
}

# Reads a device state from JSON, as a run's `results.json`, or TOML text, and checks it: its elements'
# values, and each status `calibrated` or `not_calibrated`. Free it with `qrace_tuner_device_state_free`.
qrace_tuner_device_state_read <- function(text, format) {
  qrace_tuner_check(.Call(C_qrace_tuner_device_state_read, text, format))
}

# Writes a device state to `*toml` as a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
# The couplers are numbered from 0, in the order of their names. Free it with `qrace_tuner_free_string`.
qrace_tuner_device_state_to_calibration_seed <- function(state) {
  qrace_tuner_check(.Call(C_qrace_tuner_device_state_to_calibration_seed, state))
}

# Writes a device state to `*json`, as a run's `results.json`. Free it with `qrace_tuner_free_string`.
qrace_tuner_device_state_to_json <- function(state) {
  qrace_tuner_check(.Call(C_qrace_tuner_device_state_to_json, state))
}

# Writes to `*fit` the value at `index`, from 0, in the order of their names.
qrace_tuner_fits_get <- function(fits, index) {
  qrace_tuner_check(.Call(C_qrace_tuner_fits_get, fits, index))
}

# Writes to `*count` how many values the fits hold.
qrace_tuner_fits_get_count <- function(fits) {
  qrace_tuner_check(.Call(C_qrace_tuner_fits_get_count, fits))
}

# The device file of the device as calibrated: OpenPulse that a program includes as `device.inc` to
# run the calibrated gates through qrace-control. The text is the caller's, to free with
# `qrace_tuner_free_string`.
qrace_tuner_get_device_file <- function(session) {
  qrace_tuner_check(.Call(C_qrace_tuner_get_device_file, session))
}

# The device state: each element's values, and its status per node, which a later session may start from.
# It is the caller's, to free with `qrace_tuner_device_state_free`.
qrace_tuner_get_device_state <- function(session) {
  qrace_tuner_check(.Call(C_qrace_tuner_get_device_state, session))
}

# Reads a hardware configuration from JSON or YAML text, and checks it as qrace-control's
# `qrace_control_hardware_config_read` does. Free it with `qrace_tuner_hardware_config_free`.
qrace_tuner_hardware_config_read <- function(text, format) {
  qrace_tuner_check(.Call(C_qrace_tuner_hardware_config_read, text, format))
}

# Writes a hardware configuration to `*json`. Free it with `qrace_tuner_free_string`.
qrace_tuner_hardware_config_to_json <- function(config) {
  qrace_tuner_check(.Call(C_qrace_tuner_hardware_config_to_json, config))
}

# Reads limits from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
# configuration. Free them with `qrace_tuner_limits_free`.
qrace_tuner_limits_read <- function(text, format) {
  qrace_tuner_check(.Call(C_qrace_tuner_limits_read, text, format))
}

# Writes limits to `*json`. Free it with `qrace_tuner_free_string`.
qrace_tuner_limits_to_json <- function(limits) {
  qrace_tuner_check(.Call(C_qrace_tuner_limits_to_json, limits))
}

# Reads a node configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
# configuration. Free it with `qrace_tuner_node_config_free`.
qrace_tuner_node_config_read <- function(text, format) {
  qrace_tuner_check(.Call(C_qrace_tuner_node_config_read, text, format))
}

# Writes a node configuration to `*json`. Free it with `qrace_tuner_free_string`.
qrace_tuner_node_config_to_json <- function(config) {
  qrace_tuner_check(.Call(C_qrace_tuner_node_config_to_json, config))
}

# Opens a session, connecting to each cluster, and to the SPI rack with couplers. The configuration is copied.
# The session is the caller's, to close with `qrace_tuner_close`.
qrace_tuner_open <- function(config) {
  qrace_tuner_check(.Call(C_qrace_tuner_open, config))
}

# Writes to `*outcome` the element at `index`, from 0, in the order of their names, and what the node found
# of it.
qrace_tuner_run_get <- function(run, index) {
  qrace_tuner_check(.Call(C_qrace_tuner_run_get, run, index))
}

# Writes to `*count` how many elements the node ran for.
qrace_tuner_run_get_count <- function(run) {
  qrace_tuner_check(.Call(C_qrace_tuner_run_get_count, run))
}

# What the node measured. The dataset is the caller's, to free with `qrace_tuner_dataset_free`, and may outlive the
# run.
qrace_tuner_run_get_dataset <- function(run) {
  qrace_tuner_check(.Call(C_qrace_tuner_run_get_dataset, run))
}

# What the node found of the element at `index`, from 0. That of an element that is not calibrated is
# `QRACE_TUNER_INVALID_INPUT`. The fits are the caller's, to free with `qrace_tuner_fits_free`, and may outlive the run.
qrace_tuner_run_get_fits <- function(run, index) {
  qrace_tuner_check(.Call(C_qrace_tuner_run_get_fits, run, index))
}

# Writes to `*node` the name of the node that ran. It is valid until the run is freed.
qrace_tuner_run_get_node <- function(run) {
  qrace_tuner_check(.Call(C_qrace_tuner_run_get_node, run))
}

# Runs one node for every qubit, or every coupler, calibrated or not, and gives its run: each element's
# fits or failure, and its dataset. The run is the caller's, to free with `qrace_tuner_run_free`.
qrace_tuner_run_node <- function(session, node) {
  qrace_tuner_check(.Call(C_qrace_tuner_run_node, session, node))
}

# Says at which address a cluster of the hardware configuration is, `HOST` or `HOST:PORT`.
qrace_tuner_session_config_add_cluster <- function(config, name, address) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_add_cluster, config, name, address))
}

# Sets the nodes that `node` runs after, in place of those it runs after in the graph.
qrace_tuner_session_config_add_dependency <- function(config, node, nodes) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_add_dependency, config, node, nodes))
}

# Makes the configuration of a session for these qubits, numbered from 0 in this order in the device file.
# The address of each cluster of the hardware configuration is still to be added. The documents are copied:
# they may be freed once it returns. Free it with `qrace_tuner_session_config_free`.
qrace_tuner_session_config_new <- function(qubits, device_config, hardware_config) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_new, qubits, device_config, hardware_config))
}

# Sets the couplers to tune, each of two of the qubits. They need `qrace_tuner_session_config_set_spi`.
qrace_tuner_session_config_set_couplers <- function(config, couplers) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_set_couplers, config, couplers))
}

# Sets how far the session may go: what is beyond a limit fails its node before it is played or set.
qrace_tuner_session_config_set_limits <- function(config, limits) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_set_limits, config, limits))
}

# Sets how each node is run, in place of the defaults.
qrace_tuner_session_config_set_node_config <- function(config, node_config) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_set_node_config, config, node_config))
}

# Sets the folder that what the session measures and finds is written to. Nothing is written without one.
qrace_tuner_session_config_set_output <- function(config, output) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_set_output, config, output))
}

# Sets where the couplers' currents come from: which DAC biases each, and the port of the SPI rack, a serial
# port or `socket://HOST:PORT`.
qrace_tuner_session_config_set_spi <- function(config, spi_config, spi_port) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_set_spi, config, spi_config, spi_port))
}

# Sets what an earlier session found, laid over the device configuration.
qrace_tuner_session_config_set_start <- function(config, start) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_set_start, config, start))
}

# Sets how long a cluster may take to answer, and to run a program beyond how long it plays: 60,000 ms if
# this is not called.
qrace_tuner_session_config_set_timeout <- function(config, timeout_ms) {
  qrace_tuner_check(.Call(C_qrace_tuner_session_config_set_timeout, config, timeout_ms))
}

# Reads an SPI configuration from TOML or JSON text, as `qrace_tuner_device_config_read` reads a device
# configuration: each DAC's module, number, ramp and limit, in their ranges. Free it with
# `qrace_tuner_spi_config_free`.
qrace_tuner_spi_config_read <- function(text, format) {
  qrace_tuner_check(.Call(C_qrace_tuner_spi_config_read, text, format))
}

# Writes an SPI configuration to `*json`, each DAC with its ramp and limit. Free it with
# `qrace_tuner_free_string`.
qrace_tuner_spi_config_to_json <- function(config) {
  qrace_tuner_check(.Call(C_qrace_tuner_spi_config_to_json, config))
}

# Starts running these nodes, in the order given, each for every qubit or coupler, calibrated or not, whatever they
# depend on; one that fails a node is not run for the nodes after it. The tune is as `qrace_tuner_start_tune`'s.
qrace_tuner_start_nodes <- function(session, nodes) {
  qrace_tuner_check(.Call(C_qrace_tuner_start_nodes, session, nodes))
}

# Starts running `target` and the nodes it depends on, for each element not yet calibrated for them. Go through it
# with `qrace_tuner_tune_advance`: a node runs only as it is called again after the node's start. Until the tune is at
# its end or is freed, the session refuses other calls but `qrace_tuner_stop`. The tune is the
# caller's, to free with `qrace_tuner_tune_free`.
qrace_tuner_start_tune <- function(session, target) {
  qrace_tuner_check(.Call(C_qrace_tuner_start_tune, session, target))
}

# Asks the session's tune to stop before its next node, and a coupler node, of a tune or of
# `qrace_tuner_run_node`, before its next current: the call that runs it then returns `QRACE_TUNER_STOPPED`, and the
# couplers' currents are put back. It may be called from any thread. While neither runs, it does nothing. Null is
# ignored.
qrace_tuner_stop <- function(session) {
  qrace_tuner_check(.Call(C_qrace_tuner_stop, session))
}

# Goes on to the next event of a tune, and waits for it: until a node starts, or until it has run. `*has_event` is
# false once every node has run. What ends a tune early, such as `qrace_tuner_stop` or a lost connection, is the
# status of the call that would have given the event after it.
qrace_tuner_tune_advance <- function(tune) {
  qrace_tuner_check(.Call(C_qrace_tuner_tune_advance, tune))
}

# Ends a tune before its last event: stops it, as `qrace_tuner_stop` does, and waits until the node in hand has run.
# The tune is then at no event, and the session takes other calls. A tune at its end is left as it is.
qrace_tuner_tune_end <- function(tune) {
  qrace_tuner_check(.Call(C_qrace_tuner_tune_end, tune))
}

# Writes to `*event` the event a tune is at. A tune is at none before `qrace_tuner_tune_advance` gives the first and
# after the last, which is `QRACE_TUNER_INVALID_INPUT`.
qrace_tuner_tune_get_event <- function(tune) {
  qrace_tuner_check(.Call(C_qrace_tuner_tune_get_event, tune))
}

# What the node found and measured whose end a tune is at. At the start of one it is `QRACE_TUNER_INVALID_INPUT`. The
# run is the caller's, to free with `qrace_tuner_run_free`, and may outlive the tune.
qrace_tuner_tune_get_run <- function(tune) {
  qrace_tuner_check(.Call(C_qrace_tuner_tune_get_run, tune))
}

