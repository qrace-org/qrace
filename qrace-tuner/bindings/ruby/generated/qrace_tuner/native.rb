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

require 'fiddle'

module QraceTunerLayer
  # The functions of the shared library, which the wrapper over the layer finds.
  module Native
    LIBRARY = Fiddle.dlopen(LIBRARY_PATH)

    ANALYSE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_analyse'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CLOSE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_close'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    DATASET_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_dataset_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    DATASET_GET_ATTRIBUTES = Fiddle::Function.new(
      LIBRARY['qrace_tuner_dataset_get_attributes'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DATASET_GET_AXIS = Fiddle::Function.new(
      LIBRARY['qrace_tuner_dataset_get_axis'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DATASET_GET_AXIS_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_tuner_dataset_get_axis_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DATASET_GET_VARIABLE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_dataset_get_variable'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DATASET_GET_VARIABLE_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_tuner_dataset_get_variable_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DATASET_READ = Fiddle::Function.new(
      LIBRARY['qrace_tuner_dataset_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DEVICE_CONFIG_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_device_config_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    DEVICE_CONFIG_READ = Fiddle::Function.new(
      LIBRARY['qrace_tuner_device_config_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DEVICE_CONFIG_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_tuner_device_config_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DEVICE_STATE_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_device_state_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    DEVICE_STATE_READ = Fiddle::Function.new(
      LIBRARY['qrace_tuner_device_state_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DEVICE_STATE_TO_CALIBRATION_SEED = Fiddle::Function.new(
      LIBRARY['qrace_tuner_device_state_to_calibration_seed'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DEVICE_STATE_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_tuner_device_state_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FITS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_fits_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    FITS_GET = Fiddle::Function.new(
      LIBRARY['qrace_tuner_fits_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FITS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_tuner_fits_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FREE_STRING = Fiddle::Function.new(
      LIBRARY['qrace_tuner_free_string'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    GET_DEVICE_FILE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_get_device_file'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GET_DEVICE_STATE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_get_device_state'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    HARDWARE_CONFIG_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_hardware_config_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    HARDWARE_CONFIG_READ = Fiddle::Function.new(
      LIBRARY['qrace_tuner_hardware_config_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    HARDWARE_CONFIG_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_tuner_hardware_config_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    LAST_ERROR_MESSAGE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_last_error_message'],
      [],
      Fiddle::TYPE_VOIDP
    )

    LIMITS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_limits_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    LIMITS_READ = Fiddle::Function.new(
      LIBRARY['qrace_tuner_limits_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    LIMITS_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_tuner_limits_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    NODE_CONFIG_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_node_config_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    NODE_CONFIG_READ = Fiddle::Function.new(
      LIBRARY['qrace_tuner_node_config_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    NODE_CONFIG_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_tuner_node_config_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPEN = Fiddle::Function.new(
      LIBRARY['qrace_tuner_open'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_run_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    RUN_GET = Fiddle::Function.new(
      LIBRARY['qrace_tuner_run_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_tuner_run_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_GET_DATASET = Fiddle::Function.new(
      LIBRARY['qrace_tuner_run_get_dataset'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_GET_FITS = Fiddle::Function.new(
      LIBRARY['qrace_tuner_run_get_fits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_GET_NODE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_run_get_node'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_NODE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_run_node'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_ADD_CLUSTER = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_add_cluster'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_ADD_DEPENDENCY = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_add_dependency'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SESSION_CONFIG_NEW = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_new'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_SET_COUPLERS = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_set_couplers'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_SET_LIMITS = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_set_limits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_SET_NODE_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_set_node_config'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_SET_OUTPUT = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_set_output'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_SET_SPI = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_set_spi'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_SET_START = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_set_start'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SESSION_CONFIG_SET_TIMEOUT = Fiddle::Function.new(
      LIBRARY['qrace_tuner_session_config_set_timeout'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_LONG_LONG],
      Fiddle::TYPE_INT
    )

    SPI_CONFIG_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_spi_config_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SPI_CONFIG_READ = Fiddle::Function.new(
      LIBRARY['qrace_tuner_spi_config_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_CONFIG_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_tuner_spi_config_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    START_NODES = Fiddle::Function.new(
      LIBRARY['qrace_tuner_start_nodes'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    START_TUNE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_start_tune'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STOP = Fiddle::Function.new(
      LIBRARY['qrace_tuner_stop'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    TUNE_ADVANCE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_tune_advance'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TUNE_END = Fiddle::Function.new(
      LIBRARY['qrace_tuner_tune_end'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TUNE_FREE = Fiddle::Function.new(
      LIBRARY['qrace_tuner_tune_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    TUNE_GET_EVENT = Fiddle::Function.new(
      LIBRARY['qrace_tuner_tune_get_event'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TUNE_GET_RUN = Fiddle::Function.new(
      LIBRARY['qrace_tuner_tune_get_run'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )
  end
end
