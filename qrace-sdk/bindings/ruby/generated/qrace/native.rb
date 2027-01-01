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
# Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

require 'fiddle'

module QraceLayer
  # The functions of the shared library, which the wrapper over the layer finds.
  module Native
    LIBRARY = Fiddle.dlopen(LIBRARY_PATH)

    ADDER = Fiddle::Function.new(
      LIBRARY['qrace_adder'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_CANCEL_BOOKING = Fiddle::Function.new(
      LIBRARY['qrace_backend_cancel_booking'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_CHANGE_BOOKING = Fiddle::Function.new(
      LIBRARY['qrace_backend_change_booking'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    BACKEND_CREATE_BOOKING = Fiddle::Function.new(
      LIBRARY['qrace_backend_create_booking'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_FREE = Fiddle::Function.new(
      LIBRARY['qrace_backend_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    BACKEND_GET_BOOKING_RULES = Fiddle::Function.new(
      LIBRARY['qrace_backend_get_booking_rules'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_GET_BOOKINGS = Fiddle::Function.new(
      LIBRARY['qrace_backend_get_bookings'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_GET_INFO = Fiddle::Function.new(
      LIBRARY['qrace_backend_get_info'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_GET_MY_BOOKINGS = Fiddle::Function.new(
      LIBRARY['qrace_backend_get_my_bookings'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_GET_TARGET = Fiddle::Function.new(
      LIBRARY['qrace_backend_get_target'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKEND_RUN = Fiddle::Function.new(
      LIBRARY['qrace_backend_run'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKENDS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_backends_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    BACKENDS_GET_BACKEND = Fiddle::Function.new(
      LIBRARY['qrace_backends_get_backend'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BACKENDS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_backends_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BOOKINGS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_bookings_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    BOOKINGS_GET_BOOKING = Fiddle::Function.new(
      LIBRARY['qrace_bookings_get_booking'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    BOOKINGS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_bookings_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CIRCUITS_ADD = Fiddle::Function.new(
      LIBRARY['qrace_circuits_add'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CIRCUITS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_circuits_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    CIRCUITS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_circuits_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CONVERT_QASM2 = Fiddle::Function.new(
      LIBRARY['qrace_convert_qasm2'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COUNTS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_counts_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    COUNTS_FROM_LIST = Fiddle::Function.new(
      LIBRARY['qrace_counts_from_list'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COUNTS_GET = Fiddle::Function.new(
      LIBRARY['qrace_counts_get'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    COUNTS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_counts_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DRAW = Fiddle::Function.new(
      LIBRARY['qrace_draw'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DRAW_HISTOGRAM_OF_RUNS_SVG = Fiddle::Function.new(
      LIBRARY['qrace_draw_histogram_of_runs_svg'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DRAW_HISTOGRAM_SVG = Fiddle::Function.new(
      LIBRARY['qrace_draw_histogram_svg'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DRAW_LATEX = Fiddle::Function.new(
      LIBRARY['qrace_draw_latex'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DRAW_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_draw_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    DRAW_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_draw_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    DRAW_OPTIONS_SET_FOLD = Fiddle::Function.new(
      LIBRARY['qrace_draw_options_set_fold'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    DRAW_SVG = Fiddle::Function.new(
      LIBRARY['qrace_draw_svg'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    EFFICIENT_SU2 = Fiddle::Function.new(
      LIBRARY['qrace_efficient_su2'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_INT, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    ESTIMATE_EXPECTATION_VALUE = Fiddle::Function.new(
      LIBRARY['qrace_estimate_expectation_value'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FITTED_CIRCUIT_FREE = Fiddle::Function.new(
      LIBRARY['qrace_fitted_circuit_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    FITTED_CIRCUIT_GET_CIRCUIT = Fiddle::Function.new(
      LIBRARY['qrace_fitted_circuit_get_circuit'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FITTED_CIRCUIT_GET_FINAL_LAYOUT = Fiddle::Function.new(
      LIBRARY['qrace_fitted_circuit_get_final_layout'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FITTED_CIRCUIT_GET_INITIAL_LAYOUT = Fiddle::Function.new(
      LIBRARY['qrace_fitted_circuit_get_initial_layout'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FORMAT_QASM = Fiddle::Function.new(
      LIBRARY['qrace_format_qasm'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FREE_STRING = Fiddle::Function.new(
      LIBRARY['qrace_free_string'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    GET_COUNTS_OF_SHOTS = Fiddle::Function.new(
      LIBRARY['qrace_get_counts_of_shots'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GET_EXPECTATION_VALUE = Fiddle::Function.new(
      LIBRARY['qrace_get_expectation_value'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GET_EXPECTATION_VALUE_OF_COUNTS = Fiddle::Function.new(
      LIBRARY['qrace_get_expectation_value_of_counts'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GET_GRADIENT = Fiddle::Function.new(
      LIBRARY['qrace_get_gradient'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GET_STATEVECTOR = Fiddle::Function.new(
      LIBRARY['qrace_get_statevector'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GET_VERSION = Fiddle::Function.new(
      LIBRARY['qrace_get_version'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GRADIENT_FREE = Fiddle::Function.new(
      LIBRARY['qrace_gradient_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    GRADIENT_GET_VALUES = Fiddle::Function.new(
      LIBRARY['qrace_gradient_get_values'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GROVER_OPERATOR = Fiddle::Function.new(
      LIBRARY['qrace_grover_operator'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GROVER_ORACLE = Fiddle::Function.new(
      LIBRARY['qrace_grover_oracle'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    HISTOGRAM_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_histogram_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    HISTOGRAM_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_histogram_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    HISTOGRAM_OPTIONS_SET_SCALE = Fiddle::Function.new(
      LIBRARY['qrace_histogram_options_set_scale'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    HISTOGRAM_OPTIONS_SET_SHOULD_SHOW_PROBABILITIES = Fiddle::Function.new(
      LIBRARY['qrace_histogram_options_set_should_show_probabilities'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR],
      Fiddle::TYPE_INT
    )

    HISTOGRAM_OPTIONS_SET_THEME = Fiddle::Function.new(
      LIBRARY['qrace_histogram_options_set_theme'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    HISTOGRAM_RUNS_ADD = Fiddle::Function.new(
      LIBRARY['qrace_histogram_runs_add'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    HISTOGRAM_RUNS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_histogram_runs_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    HISTOGRAM_RUNS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_histogram_runs_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_instructions_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    INSTRUCTIONS_GET_CLBITS = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_clbits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_CONDITION_CLBITS = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_condition_clbits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_CONDITION_VALUES = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_condition_values'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_ELSE_BLOCK = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_else_block'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_IF_BLOCK = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_if_block'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_NAME = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_name'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_PARAMS = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_params'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    INSTRUCTIONS_GET_QUBITS = Fiddle::Function.new(
      LIBRARY['qrace_instructions_get_qubits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_CANCEL = Fiddle::Function.new(
      LIBRARY['qrace_job_cancel'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_DATA_FREE = Fiddle::Function.new(
      LIBRARY['qrace_job_data_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    JOB_DATA_GET_INFO = Fiddle::Function.new(
      LIBRARY['qrace_job_data_get_info'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_DATA_GET_MEASUREMENT = Fiddle::Function.new(
      LIBRARY['qrace_job_data_get_measurement'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_DATA_GET_POINTS = Fiddle::Function.new(
      LIBRARY['qrace_job_data_get_points'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_DATA_READ = Fiddle::Function.new(
      LIBRARY['qrace_job_data_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_FREE = Fiddle::Function.new(
      LIBRARY['qrace_job_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    JOB_GET_DATA = Fiddle::Function.new(
      LIBRARY['qrace_job_get_data'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_GET_ID = Fiddle::Function.new(
      LIBRARY['qrace_job_get_id'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_GET_RESULT = Fiddle::Function.new(
      LIBRARY['qrace_job_get_result'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_GET_STATUS = Fiddle::Function.new(
      LIBRARY['qrace_job_get_status'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_RESULT_FREE = Fiddle::Function.new(
      LIBRARY['qrace_job_result_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    JOB_RESULT_GET_CIRCUIT_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_job_result_get_circuit_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_RESULT_GET_COUNTS = Fiddle::Function.new(
      LIBRARY['qrace_job_result_get_counts'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_RESULT_GET_MEAS_LEVEL = Fiddle::Function.new(
      LIBRARY['qrace_job_result_get_meas_level'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_RESULT_GET_MEASURED_BIT_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_job_result_get_measured_bit_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_RESULT_GET_MEMORY = Fiddle::Function.new(
      LIBRARY['qrace_job_result_get_memory'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_RESULT_GET_POINTS = Fiddle::Function.new(
      LIBRARY['qrace_job_result_get_points'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_RESULT_GET_SHOTS = Fiddle::Function.new(
      LIBRARY['qrace_job_result_get_shots'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_SAVE_DATA = Fiddle::Function.new(
      LIBRARY['qrace_job_save_data'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    JOB_WAIT = Fiddle::Function.new(
      LIBRARY['qrace_job_wait'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    LAST_ERROR_COLUMN = Fiddle::Function.new(
      LIBRARY['qrace_last_error_column'],
      [],
      -Fiddle::TYPE_INT
    )

    LAST_ERROR_LINE = Fiddle::Function.new(
      LIBRARY['qrace_last_error_line'],
      [],
      -Fiddle::TYPE_INT
    )

    LAST_ERROR_MESSAGE = Fiddle::Function.new(
      LIBRARY['qrace_last_error_message'],
      [],
      Fiddle::TYPE_VOIDP
    )

    LATEX_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_latex_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    LATEX_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_latex_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    LATEX_OPTIONS_SET_FOLD = Fiddle::Function.new(
      LIBRARY['qrace_latex_options_set_fold'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    MEASURED_BITS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_measured_bits_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    MEASURED_BITS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_measured_bits_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    MEASURED_BITS_SET = Fiddle::Function.new(
      LIBRARY['qrace_measured_bits_set'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    MEASURED_STATE_FREE = Fiddle::Function.new(
      LIBRARY['qrace_measured_state_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    MEASURED_STATE_GET_STATEVECTOR = Fiddle::Function.new(
      LIBRARY['qrace_measured_state_get_statevector'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    MEASURED_STATE_GET_VALUE = Fiddle::Function.new(
      LIBRARY['qrace_measured_state_get_value'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    MULTIPLIER = Fiddle::Function.new(
      LIBRARY['qrace_multiplier'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_ADD_LOCAL = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_add_local'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_FREE = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    NOISE_MODEL_NEW = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_BIT_FLIP = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_bit_flip'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_DEPOLARIZING = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_depolarizing'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_DEPOLARIZING_PAIR = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_depolarizing_pair'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_DEPOLARIZING_TWO_QUBIT = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_depolarizing_two_qubit'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_PHASE_FLIP = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_phase_flip'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_READOUT_0_AS_1 = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_readout_0_as_1'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_READOUT_1_AS_0 = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_readout_1_as_0'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    NOISE_MODEL_SET_RELAXATION = Fiddle::Function.new(
      LIBRARY['qrace_noise_model_set_relaxation'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    OPTIMAL_NUM_ITERATIONS = Fiddle::Function.new(
      LIBRARY['qrace_optimal_num_iterations'],
      [-Fiddle::TYPE_LONG_LONG, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PHASE_ESTIMATION = Fiddle::Function.new(
      LIBRARY['qrace_phase_estimation'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PREPARE_STATE = Fiddle::Function.new(
      LIBRARY['qrace_prepare_state'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROJECTS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_projects_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    PROJECTS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_projects_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROJECTS_GET_PROJECT = Fiddle::Function.new(
      LIBRARY['qrace_projects_get_project'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_CREATE_TIME_REQUEST = Fiddle::Function.new(
      LIBRARY['qrace_provider_create_time_request'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_FREE = Fiddle::Function.new(
      LIBRARY['qrace_provider_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    PROVIDER_GET_BACKEND = Fiddle::Function.new(
      LIBRARY['qrace_provider_get_backend'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_GET_BACKENDS = Fiddle::Function.new(
      LIBRARY['qrace_provider_get_backends'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_GET_FOR_USER = Fiddle::Function.new(
      LIBRARY['qrace_provider_get_for_user'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_GET_JOB = Fiddle::Function.new(
      LIBRARY['qrace_provider_get_job'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_GET_PROJECTS = Fiddle::Function.new(
      LIBRARY['qrace_provider_get_projects'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_GET_REQUESTS = Fiddle::Function.new(
      LIBRARY['qrace_provider_get_requests'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_NEW = Fiddle::Function.new(
      LIBRARY['qrace_provider_new'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    PROVIDER_NEW_WITH_KEY = Fiddle::Function.new(
      LIBRARY['qrace_provider_new_with_key'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QAOA_ANSATZ = Fiddle::Function.new(
      LIBRARY['qrace_qaoa_ansatz'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QFT = Fiddle::Function.new(
      LIBRARY['qrace_qft'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_ADD_CLASSICAL_REGISTER = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_add_classical_register'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_ADD_QUANTUM_REGISTER = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_add_quantum_register'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_APPEND = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_append'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_APPEND_EXPRESSIONS = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_append_expressions'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_ASSIGN_PARAMETERS = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_assign_parameters'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_BARRIER = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_barrier'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_COMPOSE = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_compose'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_CONTROL = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_control'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_COPY = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_copy'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_COUNT_OPS = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_count_ops'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_DELAY = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_delay'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_DEPTH = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_depth'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_FREE = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    QUANTUM_CIRCUIT_FROM_QASM = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_from_qasm'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_FROM_QASM_FILE = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_from_qasm_file'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_GET_CREG = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_get_creg'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_GET_CREG_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_get_creg_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_GET_INSTRUCTIONS = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_get_instructions'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_GET_PARAMETER = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_get_parameter'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_GET_PARAMETER_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_get_parameter_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_GET_QREG = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_get_qreg'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_GET_QREG_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_get_qreg_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_INVERSE = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_inverse'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_MEASURE = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_measure'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_MEASURE_ALL = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_measure_all'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_NEW = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_new'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_NUM_CLBITS = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_num_clbits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_NUM_QUBITS = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_num_qubits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_POWER = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_power'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_RESET = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_reset'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_SIZE = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_size'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    QUANTUM_CIRCUIT_TO_QASM = Fiddle::Function.new(
      LIBRARY['qrace_quantum_circuit_to_qasm'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    REAL_AMPLITUDES = Fiddle::Function.new(
      LIBRARY['qrace_real_amplitudes'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_INT, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    REQUESTS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_requests_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    REQUESTS_GET_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_requests_get_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    REQUESTS_GET_REQUEST = Fiddle::Function.new(
      LIBRARY['qrace_requests_get_request'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_run_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    RUN_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_run_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_OPTIONS_SET_MEAS_LEVEL = Fiddle::Function.new(
      LIBRARY['qrace_run_options_set_meas_level'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    RUN_OPTIONS_SET_MEAS_RETURN = Fiddle::Function.new(
      LIBRARY['qrace_run_options_set_meas_return'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    RUN_OPTIONS_SET_PROJECT_ID = Fiddle::Function.new(
      LIBRARY['qrace_run_options_set_project_id'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    RUN_OPTIONS_SET_SHOTS = Fiddle::Function.new(
      LIBRARY['qrace_run_options_set_shots'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_LONG_LONG],
      Fiddle::TYPE_INT
    )

    SIMULATE = Fiddle::Function.new(
      LIBRARY['qrace_simulate'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SIMULATION_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_simulation_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SIMULATION_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_simulation_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SIMULATION_OPTIONS_SET_MAX_QUBITS = Fiddle::Function.new(
      LIBRARY['qrace_simulation_options_set_max_qubits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    SIMULATION_OPTIONS_SET_NOISE = Fiddle::Function.new(
      LIBRARY['qrace_simulation_options_set_noise'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SIMULATION_OPTIONS_SET_SEED = Fiddle::Function.new(
      LIBRARY['qrace_simulation_options_set_seed'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_LONG_LONG],
      Fiddle::TYPE_INT
    )

    SIMULATION_OPTIONS_SET_SHOTS = Fiddle::Function.new(
      LIBRARY['qrace_simulation_options_set_shots'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_LONG_LONG],
      Fiddle::TYPE_INT
    )

    SIMULATION_RESULT_FREE = Fiddle::Function.new(
      LIBRARY['qrace_simulation_result_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SIMULATION_RESULT_GET_COUNTS = Fiddle::Function.new(
      LIBRARY['qrace_simulation_result_get_counts'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SIMULATION_RESULT_GET_SEED = Fiddle::Function.new(
      LIBRARY['qrace_simulation_result_get_seed'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SIMULATION_RESULT_GET_SHOTS = Fiddle::Function.new(
      LIBRARY['qrace_simulation_result_get_shots'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPARSE_PAULI_OP_COPY = Fiddle::Function.new(
      LIBRARY['qrace_sparse_pauli_op_copy'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPARSE_PAULI_OP_FREE = Fiddle::Function.new(
      LIBRARY['qrace_sparse_pauli_op_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SPARSE_PAULI_OP_FROM_LIST = Fiddle::Function.new(
      LIBRARY['qrace_sparse_pauli_op_from_list'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPARSE_PAULI_OP_GET_TERM = Fiddle::Function.new(
      LIBRARY['qrace_sparse_pauli_op_get_term'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPARSE_PAULI_OP_GET_TERM_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_sparse_pauli_op_get_term_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SPARSE_PAULI_OP_NUM_QUBITS = Fiddle::Function.new(
      LIBRARY['qrace_sparse_pauli_op_num_qubits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_EVOLVE = Fiddle::Function.new(
      LIBRARY['qrace_statevector_evolve'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_EXPECTATION_VALUE = Fiddle::Function.new(
      LIBRARY['qrace_statevector_expectation_value'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_FREE = Fiddle::Function.new(
      LIBRARY['qrace_statevector_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    STATEVECTOR_FROM_LABEL = Fiddle::Function.new(
      LIBRARY['qrace_statevector_from_label'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_GET_AMPLITUDE = Fiddle::Function.new(
      LIBRARY['qrace_statevector_get_amplitude'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_GET_AMPLITUDES = Fiddle::Function.new(
      LIBRARY['qrace_statevector_get_amplitudes'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_GET_MEMORY_SIZE = Fiddle::Function.new(
      LIBRARY['qrace_statevector_get_memory_size'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_SIZE_T
    )

    STATEVECTOR_GET_PROBABILITIES = Fiddle::Function.new(
      LIBRARY['qrace_statevector_get_probabilities'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_MEASURE = Fiddle::Function.new(
      LIBRARY['qrace_statevector_measure'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_NUM_QUBITS = Fiddle::Function.new(
      LIBRARY['qrace_statevector_num_qubits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STATEVECTOR_SAMPLE_COUNTS = Fiddle::Function.new(
      LIBRARY['qrace_statevector_sample_counts'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_LONG_LONG, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SVG_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_svg_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    SVG_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_svg_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    SVG_OPTIONS_SET_FOLD = Fiddle::Function.new(
      LIBRARY['qrace_svg_options_set_fold'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    SVG_OPTIONS_SET_SCALE = Fiddle::Function.new(
      LIBRARY['qrace_svg_options_set_scale'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    SVG_OPTIONS_SET_THEME = Fiddle::Function.new(
      LIBRARY['qrace_svg_options_set_theme'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT],
      Fiddle::TYPE_INT
    )

    SVG_OPTIONS_SET_WIDTH = Fiddle::Function.new(
      LIBRARY['qrace_svg_options_set_width'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_DOUBLE],
      Fiddle::TYPE_INT
    )

    TARGET_COPY = Fiddle::Function.new(
      LIBRARY['qrace_target_copy'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TARGET_FREE = Fiddle::Function.new(
      LIBRARY['qrace_target_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    TARGET_FROM_DEVICE_CONFIG = Fiddle::Function.new(
      LIBRARY['qrace_target_from_device_config'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TARGET_GET_COUPLING = Fiddle::Function.new(
      LIBRARY['qrace_target_get_coupling'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TARGET_GET_COUPLING_COUNT = Fiddle::Function.new(
      LIBRARY['qrace_target_get_coupling_count'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TARGET_GET_QUBITS = Fiddle::Function.new(
      LIBRARY['qrace_target_get_qubits'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TARGET_NEW = Fiddle::Function.new(
      LIBRARY['qrace_target_new'],
      [Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TRANSPILE = Fiddle::Function.new(
      LIBRARY['qrace_transpile'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TRANSPILE_OPTIONS_FREE = Fiddle::Function.new(
      LIBRARY['qrace_transpile_options_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    TRANSPILE_OPTIONS_NEW = Fiddle::Function.new(
      LIBRARY['qrace_transpile_options_new'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    TRANSPILE_OPTIONS_SET_INITIAL_LAYOUT = Fiddle::Function.new(
      LIBRARY['qrace_transpile_options_set_initial_layout'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_SIZE_T],
      Fiddle::TYPE_INT
    )

    TRANSPILE_OPTIONS_SET_OPTIMIZATION_LEVEL = Fiddle::Function.new(
      LIBRARY['qrace_transpile_options_set_optimization_level'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR],
      Fiddle::TYPE_INT
    )

    TRANSPILE_OPTIONS_SET_SHOULD_RESET_QUBITS = Fiddle::Function.new(
      LIBRARY['qrace_transpile_options_set_should_reset_qubits'],
      [Fiddle::TYPE_VOIDP, -Fiddle::TYPE_CHAR],
      Fiddle::TYPE_INT
    )
  end
end
