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

require 'fiddle'

module QraceControlLayer
  # The functions of the shared library, which the wrapper over the layer finds.
  module Native
    LIBRARY = Fiddle.dlopen(LIBRARY_PATH)

    ACQUISITIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_acquisitions_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    ACQUISITIONS_GET = Fiddle::Function.new(
      LIBRARY['qrace_control_acquisitions_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    ACQUISITIONS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_acquisitions_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CHANNELS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_channels_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    CHANNELS_GET = Fiddle::Function.new(
      LIBRARY['qrace_control_channels_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CLUSTER_INSTRUCTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_cluster_instructions_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    CLUSTER_INSTRUCTIONS_READ = Fiddle::Function.new(
      LIBRARY['qrace_control_cluster_instructions_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CLUSTER_INSTRUCTIONS_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_control_cluster_instructions_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILE = Fiddle::Function.new(
      LIBRARY['qrace_control_compile'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILE_TO_DEVICE = Fiddle::Function.new(
      LIBRARY['qrace_control_compile_to_device'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILED_INSTRUCTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_compiled_instructions_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    COMPILED_INSTRUCTIONS_GET_CLUSTER = Fiddle::Function.new(
      LIBRARY['qrace_control_compiled_instructions_get_cluster'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILED_INSTRUCTIONS_GET_GENERIC = Fiddle::Function.new(
      LIBRARY['qrace_control_compiled_instructions_get_generic'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILED_INSTRUCTIONS_GET_GENERIC_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_compiled_instructions_get_generic_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILED_INSTRUCTIONS_GET_NAME = Fiddle::Function.new(
      LIBRARY['qrace_control_compiled_instructions_get_name'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILED_INSTRUCTIONS_GET_NAME_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_compiled_instructions_get_name_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPILED_INSTRUCTIONS_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_control_compiled_instructions_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COMPUTE_OUTPUTS = Fiddle::Function.new(
      LIBRARY['qrace_control_compute_outputs'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_ADD_BOOLS = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_add_bools'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_ADD_FLOATS = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_add_floats'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_ADD_INCLUDE = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_add_include'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_ADD_INTEGERS = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_add_integers'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    CONVERSION_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_SET_DEVICE = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_set_device'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_SET_LOOP_STRATEGY = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_set_loop_strategy'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_SET_MAX_OPERATIONS = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_set_max_operations'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_LONG_LONG],
      Fiddle::TYPE_INT
    )

    CONVERSION_OPTIONS_SET_TIME_STEP = Fiddle::Function.new(
      LIBRARY['qrace_control_conversion_options_set_time_step'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    CONVERT_TO_SCHEDULE = Fiddle::Function.new(
      LIBRARY['qrace_control_convert_to_schedule'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DEVICE_CONFIG_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_device_config_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    DEVICE_CONFIG_READ = Fiddle::Function.new(
      LIBRARY['qrace_control_device_config_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DEVICE_CONFIG_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_control_device_config_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FREE_STRING = Fiddle::Function.new(
      LIBRARY['qrace_control_free_string'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    GET_VERSION = Fiddle::Function.new(
      LIBRARY['qrace_control_get_version'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    HARDWARE_CONFIG_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_hardware_config_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    HARDWARE_CONFIG_READ = Fiddle::Function.new(
      LIBRARY['qrace_control_hardware_config_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    HARDWARE_CONFIG_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_control_hardware_config_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    LAST_ERROR_COLUMN = Fiddle::Function.new(
      LIBRARY['qrace_control_last_error_column'],
      [],
      -Fiddle::TYPE_INT
    )

    LAST_ERROR_DETAIL = Fiddle::Function.new(
      LIBRARY['qrace_control_last_error_detail'],
      [],
      Fiddle::TYPE_VOIDP
    )

    LAST_ERROR_LINE = Fiddle::Function.new(
      LIBRARY['qrace_control_last_error_line'],
      [],
      -Fiddle::TYPE_INT
    )

    LAST_ERROR_MESSAGE = Fiddle::Function.new(
      LIBRARY['qrace_control_last_error_message'],
      [],
      Fiddle::TYPE_VOIDP
    )

    NUMBERS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_numbers_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    NUMBERS_GET = Fiddle::Function.new(
      LIBRARY['qrace_control_numbers_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_CONDITIONAL = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_conditional'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_CONDITIONAL_RESET = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_conditional_reset'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_DRAG_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_drag_pulse'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    OPERATION_GATE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_gate'],
      [Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_GAUSS_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_gauss_pulse'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_IDLE_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_idle_pulse'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_IQ_INTEGRATION = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_iq_integration'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_LOOP = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_loop'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_MARKER_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_marker_pulse'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_MEASURE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_measure'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_NUMERICAL_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_numerical_pulse'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_RAMP_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_ramp_pulse'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_READ_CLOCK_PHASE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_read_clock_phase'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_RESET_CLOCK_PHASE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_reset_clock_phase'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_RXY = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_rxy'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_RZ = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_rz'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SCHEDULE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_schedule'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SET_CLOCK_FREQUENCY = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_set_clock_frequency'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SET_CLOCK_PHASE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_set_clock_phase'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SET_CLOCK_PHASE_BY_READINGS = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_set_clock_phase_by_readings'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SHIFT_CLOCK_PHASE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_shift_clock_phase'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SHIFT_CLOCK_PHASE_BY_READINGS = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_shift_clock_phase_by_readings'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SOFT_SQUARE_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_soft_square_pulse'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SQUARE_PULSE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_square_pulse'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_STEPPED = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_stepped'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_STRETCH_DELAY = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_stretch_delay'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_SYNCHRONIZE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_synchronize'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_THRESHOLDED_IQ_INTEGRATION = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_thresholded_iq_integration'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_THRESHOLDED_TRIGGER_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_thresholded_trigger_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_TIMESTAMP = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_timestamp'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_TIMETAG = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_timetag'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_TIMETAG_TRACE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_timetag_trace'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_TRACE = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_trace'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_TRIGGER_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_trigger_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_TRIGGER_COUNT_DISTRIBUTION = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_trigger_count_distribution'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OPERATION_VOLTAGE_OFFSET = Fiddle::Function.new(
      LIBRARY['qrace_control_operation_voltage_offset'],
      [Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OUTPUTS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_outputs_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    OUTPUTS_GET = Fiddle::Function.new(
      LIBRARY['qrace_control_outputs_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    OUTPUTS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_outputs_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QASM_INSPECT = Fiddle::Function.new(
      LIBRARY['qrace_control_qasm_inspect'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QASM_PARSE = Fiddle::Function.new(
      LIBRARY['qrace_control_qasm_parse'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_ARM = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_arm'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_ARM_SEQUENCER = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_arm_sequencer'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    QBLOX_CHECK_ERROR_QUEUE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_check_error_queue'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_CLOSE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_close'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    QBLOX_COMPILE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_compile'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_CONNECT = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_connect'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_DELETE_ACQUISITION_DATA = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_delete_acquisition_data'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_ACQUISITION_CHANNEL_MAP = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_acquisition_channel_map'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_ACQUISITIONS = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_acquisitions'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_CHANNEL_MAP = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_channel_map'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_IDENTITY = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_identity'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_IO_CHANNEL_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_io_channel_config'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_IO_CHANNEL_SCOPE_DATA = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_io_channel_scope_data'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_MODULE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_module'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_MODULE_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_module_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_MODULE_PARAMETER = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_module_parameter'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_RESULTS = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_results'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_RUN_CONTROL = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_run_control'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_SCOPE_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_scope_config'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_SEQUENCER_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_sequencer_config'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_GET_SEQUENCER_STATUS = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_get_sequencer_status'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_JOIN_BITS = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_join_bits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_PREPARE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_prepare'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_SET_ACQUISITION_CHANNEL_MAP = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_set_acquisition_channel_map'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_SET_CHANNEL_MAP = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_set_channel_map'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_SET_MODULE_PARAMETER = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_set_module_parameter'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    QBLOX_SET_REFERENCE_SOURCE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_set_reference_source'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR],
      Fiddle::TYPE_INT
    )

    QBLOX_START = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_start'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_START_ALL_SEQUENCERS = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_start_all_sequencers'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_START_SEQUENCER = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_start_sequencer'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    QBLOX_STOP_ALL_SEQUENCERS = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_stop_all_sequencers'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_STOP_SEQUENCER = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_stop_sequencer'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    QBLOX_STORE_SCOPE_ACQUISITION = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_store_scope_acquisition'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_UPDATE_IO_CHANNEL_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_update_io_channel_config'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_UPDATE_SCOPE_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_update_scope_config'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_UPDATE_SEQUENCER_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_update_sequencer_config'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_UPLOAD_SEQUENCE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_upload_sequence'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QBLOX_WAIT_DONE = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_wait_done'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    QBLOX_WAIT_FOR_SEQUENCER = Fiddle::Function.new(
      LIBRARY['qrace_control_qblox_wait_for_sequencer'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RAMP_CONTROL_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_ramp_control_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    RAMP_CONTROL_IS_RAMPING = Fiddle::Function.new(
      LIBRARY['qrace_control_ramp_control_is_ramping'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RAMP_CONTROL_STOP = Fiddle::Function.new(
      LIBRARY['qrace_control_ramp_control_stop'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RESULTS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_results_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    RESULTS_GET = Fiddle::Function.new(
      LIBRARY['qrace_control_results_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RESULTS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_control_results_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_CONTROL_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_run_control_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    RUN_CONTROL_STOP = Fiddle::Function.new(
      LIBRARY['qrace_control_run_control_stop'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SCHEDULE_BUILDER_ADD = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_builder_add'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    SCHEDULE_BUILDER_BUILD = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_builder_build'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SCHEDULE_BUILDER_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_builder_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SCHEDULE_BUILDER_NEW = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_builder_new'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SCHEDULE_BUILDER_SET_CLOCK = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_builder_set_clock'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    SCHEDULE_BUILDER_SET_DURATION = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_builder_set_duration'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    SCHEDULE_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SCHEDULE_READ = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SCHEDULE_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SCHEDULE_WITH_REPETITIONS = Fiddle::Function.new(
      LIBRARY['qrace_control_schedule_with_repetitions'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SEQUENCE_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_sequence_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SEQUENCE_NEW = Fiddle::Function.new(
      LIBRARY['qrace_control_sequence_new'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SEQUENCE_READ = Fiddle::Function.new(
      LIBRARY['qrace_control_sequence_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SEQUENCER_REPORT_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_sequencer_report_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SEQUENCER_REPORT_GET = Fiddle::Function.new(
      LIBRARY['qrace_control_sequencer_report_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_ADD_COUPLERS = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_add_couplers'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_ADD_SPI_MODULE = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_add_spi_module'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    SPI_RACK_CLEAR_RAMP = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_clear_ramp'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR],
      Fiddle::TYPE_INT
    )

    SPI_RACK_CLOSE = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_close'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SPI_RACK_CONNECT = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_connect'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_BATTERY_VOLTAGES = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_battery_voltages'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_COUPLER_CURRENT = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_coupler_current'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_CURRENT = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_current'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_FIRMWARE_VERSION = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_firmware_version'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_MODULES = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_modules'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_RAMP = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_ramp'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_RAMP_CONTROL = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_ramp_control'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_SPAN = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_span'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_STEPSIZE = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_stepsize'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_TEMPERATURE = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_temperature'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_GET_VOLTAGE = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_get_voltage'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_SET_COUPLER_CURRENT = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_set_coupler_current'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    SPI_RACK_SET_CURRENT = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_set_current'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    SPI_RACK_SET_DACS_ZERO = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_set_dacs_zero'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPI_RACK_SET_RAMP = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_set_ramp'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    SPI_RACK_SET_SPAN = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_set_span'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    SPI_RACK_SET_VOLTAGE = Fiddle::Function.new(
      LIBRARY['qrace_control_spi_rack_set_voltage'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR, -Fiddle::TYPE_CHAR, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    TIMED_SCHEDULE_FREE = Fiddle::Function.new(
      LIBRARY['qrace_control_timed_schedule_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    TIMED_SCHEDULE_READ = Fiddle::Function.new(
      LIBRARY['qrace_control_timed_schedule_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TIMED_SCHEDULE_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_control_timed_schedule_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )
  end
end
