# This code is part of alqontrol.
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
#
# Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

"""The structs and functions of C, as `ctypes` has them."""

import ctypes

from .._library import open_library


class AlqBackendInfo(ctypes.Structure):
    _fields_ = [
        ("name", ctypes.c_char_p),
        ("version", ctypes.c_char_p),
        ("description", ctypes.c_char_p),
        ("num_qubits", ctypes.c_size_t),
        ("is_online", ctypes.c_bool),
        ("is_simulator", ctypes.c_bool),
    ]


class AlqComplex(ctypes.Structure):
    _fields_ = [
        ("re", ctypes.c_double),
        ("im", ctypes.c_double),
    ]


class AlqCount(ctypes.Structure):
    _fields_ = [
        ("key", ctypes.c_char_p),
        ("count", ctypes.c_uint64),
    ]


class AlqCoupling(ctypes.Structure):
    _fields_ = [
        ("qubit1", ctypes.c_size_t),
        ("qubit2", ctypes.c_size_t),
    ]


class AlqPauliTerm(ctypes.Structure):
    _fields_ = [
        ("label", ctypes.c_char_p),
        ("coefficient", ctypes.c_double),
    ]


class AlqRegister(ctypes.Structure):
    _fields_ = [
        ("name", ctypes.c_char_p),
        ("size", ctypes.c_size_t),
        ("is_indexed", ctypes.c_bool),
    ]


LIBRARY = open_library("alqontrol_ffi")

alq_adder = LIBRARY.alq_adder
alq_adder.argtypes = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_adder.restype = ctypes.c_int32

alq_backend_free = LIBRARY.alq_backend_free
alq_backend_free.argtypes = [ctypes.c_void_p]
alq_backend_free.restype = None

alq_backend_get_info = LIBRARY.alq_backend_get_info
alq_backend_get_info.argtypes = [ctypes.c_void_p, ctypes.POINTER(AlqBackendInfo)]
alq_backend_get_info.restype = ctypes.c_int32

alq_backend_get_target = LIBRARY.alq_backend_get_target
alq_backend_get_target.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_backend_get_target.restype = ctypes.c_int32

alq_backend_run = LIBRARY.alq_backend_run
alq_backend_run.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_backend_run.restype = ctypes.c_int32

alq_backends_free = LIBRARY.alq_backends_free
alq_backends_free.argtypes = [ctypes.c_void_p]
alq_backends_free.restype = None

alq_backends_get_backend = LIBRARY.alq_backends_get_backend
alq_backends_get_backend.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_backends_get_backend.restype = ctypes.c_int32

alq_backends_get_count = LIBRARY.alq_backends_get_count
alq_backends_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_backends_get_count.restype = ctypes.c_int32

alq_circuits_add = LIBRARY.alq_circuits_add
alq_circuits_add.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
alq_circuits_add.restype = ctypes.c_int32

alq_circuits_free = LIBRARY.alq_circuits_free
alq_circuits_free.argtypes = [ctypes.c_void_p]
alq_circuits_free.restype = None

alq_circuits_new = LIBRARY.alq_circuits_new
alq_circuits_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_circuits_new.restype = ctypes.c_int32

alq_convert_qasm2 = LIBRARY.alq_convert_qasm2
alq_convert_qasm2.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_convert_qasm2.restype = ctypes.c_int32

alq_counts_free = LIBRARY.alq_counts_free
alq_counts_free.argtypes = [ctypes.c_void_p]
alq_counts_free.restype = None

alq_counts_from_list = LIBRARY.alq_counts_from_list
alq_counts_from_list.argtypes = [ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_counts_from_list.restype = ctypes.c_int32

alq_counts_get = LIBRARY.alq_counts_get
alq_counts_get.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(AlqCount)]
alq_counts_get.restype = ctypes.c_int32

alq_counts_get_count = LIBRARY.alq_counts_get_count
alq_counts_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_counts_get_count.restype = ctypes.c_int32

alq_draw = LIBRARY.alq_draw
alq_draw.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_draw.restype = ctypes.c_int32

alq_draw_histogram_svg = LIBRARY.alq_draw_histogram_svg
alq_draw_histogram_svg.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_draw_histogram_svg.restype = ctypes.c_int32

alq_draw_latex = LIBRARY.alq_draw_latex
alq_draw_latex.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_draw_latex.restype = ctypes.c_int32

alq_draw_options_free = LIBRARY.alq_draw_options_free
alq_draw_options_free.argtypes = [ctypes.c_void_p]
alq_draw_options_free.restype = None

alq_draw_options_new = LIBRARY.alq_draw_options_new
alq_draw_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_draw_options_new.restype = ctypes.c_int32

alq_draw_options_set_fold = LIBRARY.alq_draw_options_set_fold
alq_draw_options_set_fold.argtypes = [ctypes.c_void_p, ctypes.c_int32]
alq_draw_options_set_fold.restype = ctypes.c_int32

alq_draw_svg = LIBRARY.alq_draw_svg
alq_draw_svg.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_draw_svg.restype = ctypes.c_int32

alq_efficient_su2 = LIBRARY.alq_efficient_su2
alq_efficient_su2.argtypes = [ctypes.c_size_t, ctypes.c_int32, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_efficient_su2.restype = ctypes.c_int32

alq_estimate_expectation_value = LIBRARY.alq_estimate_expectation_value
alq_estimate_expectation_value.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
alq_estimate_expectation_value.restype = ctypes.c_int32

alq_fitted_circuit_free = LIBRARY.alq_fitted_circuit_free
alq_fitted_circuit_free.argtypes = [ctypes.c_void_p]
alq_fitted_circuit_free.restype = None

alq_fitted_circuit_get_circuit = LIBRARY.alq_fitted_circuit_get_circuit
alq_fitted_circuit_get_circuit.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_fitted_circuit_get_circuit.restype = ctypes.c_int32

alq_fitted_circuit_get_final_layout = LIBRARY.alq_fitted_circuit_get_final_layout
alq_fitted_circuit_get_final_layout.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
alq_fitted_circuit_get_final_layout.restype = ctypes.c_int32

alq_fitted_circuit_get_initial_layout = LIBRARY.alq_fitted_circuit_get_initial_layout
alq_fitted_circuit_get_initial_layout.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
alq_fitted_circuit_get_initial_layout.restype = ctypes.c_int32

alq_format_qasm = LIBRARY.alq_format_qasm
alq_format_qasm.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_format_qasm.restype = ctypes.c_int32

alq_free_string = LIBRARY.alq_free_string
alq_free_string.argtypes = [ctypes.c_void_p]
alq_free_string.restype = None

alq_get_counts_of_shots = LIBRARY.alq_get_counts_of_shots
alq_get_counts_of_shots.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_get_counts_of_shots.restype = ctypes.c_int32

alq_get_expectation_value = LIBRARY.alq_get_expectation_value
alq_get_expectation_value.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
alq_get_expectation_value.restype = ctypes.c_int32

alq_get_expectation_value_of_counts = LIBRARY.alq_get_expectation_value_of_counts
alq_get_expectation_value_of_counts.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
alq_get_expectation_value_of_counts.restype = ctypes.c_int32

alq_get_gradient = LIBRARY.alq_get_gradient
alq_get_gradient.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_get_gradient.restype = ctypes.c_int32

alq_get_statevector = LIBRARY.alq_get_statevector
alq_get_statevector.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_get_statevector.restype = ctypes.c_int32

alq_get_version = LIBRARY.alq_get_version
alq_get_version.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_get_version.restype = ctypes.c_int32

alq_gradient_free = LIBRARY.alq_gradient_free
alq_gradient_free.argtypes = [ctypes.c_void_p]
alq_gradient_free.restype = None

alq_gradient_get_values = LIBRARY.alq_gradient_get_values
alq_gradient_get_values.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_double)), ctypes.POINTER(ctypes.c_size_t)]
alq_gradient_get_values.restype = ctypes.c_int32

alq_grover_operator = LIBRARY.alq_grover_operator
alq_grover_operator.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_grover_operator.restype = ctypes.c_int32

alq_grover_oracle = LIBRARY.alq_grover_oracle
alq_grover_oracle.argtypes = [ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_grover_oracle.restype = ctypes.c_int32

alq_histogram_options_free = LIBRARY.alq_histogram_options_free
alq_histogram_options_free.argtypes = [ctypes.c_void_p]
alq_histogram_options_free.restype = None

alq_histogram_options_new = LIBRARY.alq_histogram_options_new
alq_histogram_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_histogram_options_new.restype = ctypes.c_int32

alq_histogram_options_set_scale = LIBRARY.alq_histogram_options_set_scale
alq_histogram_options_set_scale.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_histogram_options_set_scale.restype = ctypes.c_int32

alq_histogram_options_set_theme = LIBRARY.alq_histogram_options_set_theme
alq_histogram_options_set_theme.argtypes = [ctypes.c_void_p, ctypes.c_int32]
alq_histogram_options_set_theme.restype = ctypes.c_int32

alq_instructions_free = LIBRARY.alq_instructions_free
alq_instructions_free.argtypes = [ctypes.c_void_p]
alq_instructions_free.restype = None

alq_instructions_get_clbits = LIBRARY.alq_instructions_get_clbits
alq_instructions_get_clbits.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
alq_instructions_get_clbits.restype = ctypes.c_int32

alq_instructions_get_condition_clbits = LIBRARY.alq_instructions_get_condition_clbits
alq_instructions_get_condition_clbits.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
alq_instructions_get_condition_clbits.restype = ctypes.c_int32

alq_instructions_get_condition_values = LIBRARY.alq_instructions_get_condition_values
alq_instructions_get_condition_values.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_uint64)), ctypes.POINTER(ctypes.c_size_t)]
alq_instructions_get_condition_values.restype = ctypes.c_int32

alq_instructions_get_count = LIBRARY.alq_instructions_get_count
alq_instructions_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_instructions_get_count.restype = ctypes.c_int32

alq_instructions_get_else_block = LIBRARY.alq_instructions_get_else_block
alq_instructions_get_else_block.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_instructions_get_else_block.restype = ctypes.c_int32

alq_instructions_get_if_block = LIBRARY.alq_instructions_get_if_block
alq_instructions_get_if_block.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_instructions_get_if_block.restype = ctypes.c_int32

alq_instructions_get_name = LIBRARY.alq_instructions_get_name
alq_instructions_get_name.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
alq_instructions_get_name.restype = ctypes.c_int32

alq_instructions_get_params = LIBRARY.alq_instructions_get_params
alq_instructions_get_params.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_double)), ctypes.POINTER(ctypes.c_size_t)]
alq_instructions_get_params.restype = ctypes.c_int32

alq_instructions_get_qubits = LIBRARY.alq_instructions_get_qubits
alq_instructions_get_qubits.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
alq_instructions_get_qubits.restype = ctypes.c_int32

alq_job_cancel = LIBRARY.alq_job_cancel
alq_job_cancel.argtypes = [ctypes.c_void_p]
alq_job_cancel.restype = ctypes.c_int32

alq_job_free = LIBRARY.alq_job_free
alq_job_free.argtypes = [ctypes.c_void_p]
alq_job_free.restype = None

alq_job_get_id = LIBRARY.alq_job_get_id
alq_job_get_id.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_char_p)]
alq_job_get_id.restype = ctypes.c_int32

alq_job_get_result = LIBRARY.alq_job_get_result
alq_job_get_result.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_job_get_result.restype = ctypes.c_int32

alq_job_get_status = LIBRARY.alq_job_get_status
alq_job_get_status.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_int32)]
alq_job_get_status.restype = ctypes.c_int32

alq_job_result_free = LIBRARY.alq_job_result_free
alq_job_result_free.argtypes = [ctypes.c_void_p]
alq_job_result_free.restype = None

alq_job_result_get_circuit_count = LIBRARY.alq_job_result_get_circuit_count
alq_job_result_get_circuit_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_job_result_get_circuit_count.restype = ctypes.c_int32

alq_job_result_get_counts = LIBRARY.alq_job_result_get_counts
alq_job_result_get_counts.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_job_result_get_counts.restype = ctypes.c_int32

alq_job_result_get_shots = LIBRARY.alq_job_result_get_shots
alq_job_result_get_shots.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint64)]
alq_job_result_get_shots.restype = ctypes.c_int32

alq_job_wait = LIBRARY.alq_job_wait
alq_job_wait.argtypes = [ctypes.c_void_p, ctypes.c_double, ctypes.POINTER(ctypes.c_int32)]
alq_job_wait.restype = ctypes.c_int32

alq_last_error_column = LIBRARY.alq_last_error_column
alq_last_error_column.argtypes = []
alq_last_error_column.restype = ctypes.c_uint32

alq_last_error_line = LIBRARY.alq_last_error_line
alq_last_error_line.argtypes = []
alq_last_error_line.restype = ctypes.c_uint32

alq_last_error_message = LIBRARY.alq_last_error_message
alq_last_error_message.argtypes = []
alq_last_error_message.restype = ctypes.c_char_p

alq_latex_options_free = LIBRARY.alq_latex_options_free
alq_latex_options_free.argtypes = [ctypes.c_void_p]
alq_latex_options_free.restype = None

alq_latex_options_new = LIBRARY.alq_latex_options_new
alq_latex_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_latex_options_new.restype = ctypes.c_int32

alq_latex_options_set_fold = LIBRARY.alq_latex_options_set_fold
alq_latex_options_set_fold.argtypes = [ctypes.c_void_p, ctypes.c_int32]
alq_latex_options_set_fold.restype = ctypes.c_int32

alq_measured_bits_free = LIBRARY.alq_measured_bits_free
alq_measured_bits_free.argtypes = [ctypes.c_void_p]
alq_measured_bits_free.restype = None

alq_measured_bits_new = LIBRARY.alq_measured_bits_new
alq_measured_bits_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_measured_bits_new.restype = ctypes.c_int32

alq_measured_bits_set = LIBRARY.alq_measured_bits_set
alq_measured_bits_set.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t]
alq_measured_bits_set.restype = ctypes.c_int32

alq_measured_state_free = LIBRARY.alq_measured_state_free
alq_measured_state_free.argtypes = [ctypes.c_void_p]
alq_measured_state_free.restype = None

alq_measured_state_get_statevector = LIBRARY.alq_measured_state_get_statevector
alq_measured_state_get_statevector.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_measured_state_get_statevector.restype = ctypes.c_int32

alq_measured_state_get_value = LIBRARY.alq_measured_state_get_value
alq_measured_state_get_value.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_measured_state_get_value.restype = ctypes.c_int32

alq_multiplier = LIBRARY.alq_multiplier
alq_multiplier.argtypes = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_multiplier.restype = ctypes.c_int32

alq_noise_model_add_local = LIBRARY.alq_noise_model_add_local
alq_noise_model_add_local.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.c_void_p]
alq_noise_model_add_local.restype = ctypes.c_int32

alq_noise_model_free = LIBRARY.alq_noise_model_free
alq_noise_model_free.argtypes = [ctypes.c_void_p]
alq_noise_model_free.restype = None

alq_noise_model_new = LIBRARY.alq_noise_model_new
alq_noise_model_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_noise_model_new.restype = ctypes.c_int32

alq_noise_model_set_bit_flip = LIBRARY.alq_noise_model_set_bit_flip
alq_noise_model_set_bit_flip.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_noise_model_set_bit_flip.restype = ctypes.c_int32

alq_noise_model_set_depolarizing = LIBRARY.alq_noise_model_set_depolarizing
alq_noise_model_set_depolarizing.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_noise_model_set_depolarizing.restype = ctypes.c_int32

alq_noise_model_set_depolarizing_pair = LIBRARY.alq_noise_model_set_depolarizing_pair
alq_noise_model_set_depolarizing_pair.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_noise_model_set_depolarizing_pair.restype = ctypes.c_int32

alq_noise_model_set_depolarizing_two_qubit = LIBRARY.alq_noise_model_set_depolarizing_two_qubit
alq_noise_model_set_depolarizing_two_qubit.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_noise_model_set_depolarizing_two_qubit.restype = ctypes.c_int32

alq_noise_model_set_phase_flip = LIBRARY.alq_noise_model_set_phase_flip
alq_noise_model_set_phase_flip.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_noise_model_set_phase_flip.restype = ctypes.c_int32

alq_noise_model_set_readout_0_as_1 = LIBRARY.alq_noise_model_set_readout_0_as_1
alq_noise_model_set_readout_0_as_1.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_noise_model_set_readout_0_as_1.restype = ctypes.c_int32

alq_noise_model_set_readout_1_as_0 = LIBRARY.alq_noise_model_set_readout_1_as_0
alq_noise_model_set_readout_1_as_0.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_noise_model_set_readout_1_as_0.restype = ctypes.c_int32

alq_noise_model_set_relaxation = LIBRARY.alq_noise_model_set_relaxation
alq_noise_model_set_relaxation.argtypes = [ctypes.c_void_p, ctypes.c_double, ctypes.c_double, ctypes.c_double]
alq_noise_model_set_relaxation.restype = ctypes.c_int32

alq_optimal_num_iterations = LIBRARY.alq_optimal_num_iterations
alq_optimal_num_iterations.argtypes = [ctypes.c_uint64, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint32)]
alq_optimal_num_iterations.restype = ctypes.c_int32

alq_phase_estimation = LIBRARY.alq_phase_estimation
alq_phase_estimation.argtypes = [ctypes.c_size_t, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_phase_estimation.restype = ctypes.c_int32

alq_prepare_state = LIBRARY.alq_prepare_state
alq_prepare_state.argtypes = [ctypes.POINTER(AlqComplex), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_prepare_state.restype = ctypes.c_int32

alq_provider_free = LIBRARY.alq_provider_free
alq_provider_free.argtypes = [ctypes.c_void_p]
alq_provider_free.restype = None

alq_provider_get_backend = LIBRARY.alq_provider_get_backend
alq_provider_get_backend.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_provider_get_backend.restype = ctypes.c_int32

alq_provider_get_backends = LIBRARY.alq_provider_get_backends
alq_provider_get_backends.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_provider_get_backends.restype = ctypes.c_int32

alq_provider_get_for_user = LIBRARY.alq_provider_get_for_user
alq_provider_get_for_user.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_provider_get_for_user.restype = ctypes.c_int32

alq_provider_get_job = LIBRARY.alq_provider_get_job
alq_provider_get_job.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_provider_get_job.restype = ctypes.c_int32

alq_provider_new = LIBRARY.alq_provider_new
alq_provider_new.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_provider_new.restype = ctypes.c_int32

alq_provider_new_with_key = LIBRARY.alq_provider_new_with_key
alq_provider_new_with_key.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_provider_new_with_key.restype = ctypes.c_int32

alq_qaoa_ansatz = LIBRARY.alq_qaoa_ansatz
alq_qaoa_ansatz.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_qaoa_ansatz.restype = ctypes.c_int32

alq_qft = LIBRARY.alq_qft
alq_qft.argtypes = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_qft.restype = ctypes.c_int32

alq_quantum_circuit_add_classical_register = LIBRARY.alq_quantum_circuit_add_classical_register
alq_quantum_circuit_add_classical_register.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p]
alq_quantum_circuit_add_classical_register.restype = ctypes.c_int32

alq_quantum_circuit_add_quantum_register = LIBRARY.alq_quantum_circuit_add_quantum_register
alq_quantum_circuit_add_quantum_register.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p]
alq_quantum_circuit_add_quantum_register.restype = ctypes.c_int32

alq_quantum_circuit_append = LIBRARY.alq_quantum_circuit_append
alq_quantum_circuit_append.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
alq_quantum_circuit_append.restype = ctypes.c_int32

alq_quantum_circuit_append_expressions = LIBRARY.alq_quantum_circuit_append_expressions
alq_quantum_circuit_append_expressions.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
alq_quantum_circuit_append_expressions.restype = ctypes.c_int32

alq_quantum_circuit_assign_parameters = LIBRARY.alq_quantum_circuit_assign_parameters
alq_quantum_circuit_assign_parameters.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_assign_parameters.restype = ctypes.c_int32

alq_quantum_circuit_barrier = LIBRARY.alq_quantum_circuit_barrier
alq_quantum_circuit_barrier.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
alq_quantum_circuit_barrier.restype = ctypes.c_int32

alq_quantum_circuit_compose = LIBRARY.alq_quantum_circuit_compose
alq_quantum_circuit_compose.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_compose.restype = ctypes.c_int32

alq_quantum_circuit_control = LIBRARY.alq_quantum_circuit_control
alq_quantum_circuit_control.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_control.restype = ctypes.c_int32

alq_quantum_circuit_copy = LIBRARY.alq_quantum_circuit_copy
alq_quantum_circuit_copy.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_copy.restype = ctypes.c_int32

alq_quantum_circuit_count_ops = LIBRARY.alq_quantum_circuit_count_ops
alq_quantum_circuit_count_ops.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_count_ops.restype = ctypes.c_int32

alq_quantum_circuit_delay = LIBRARY.alq_quantum_circuit_delay
alq_quantum_circuit_delay.argtypes = [ctypes.c_void_p, ctypes.c_double, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.c_char_p]
alq_quantum_circuit_delay.restype = ctypes.c_int32

alq_quantum_circuit_depth = LIBRARY.alq_quantum_circuit_depth
alq_quantum_circuit_depth.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_quantum_circuit_depth.restype = ctypes.c_int32

alq_quantum_circuit_free = LIBRARY.alq_quantum_circuit_free
alq_quantum_circuit_free.argtypes = [ctypes.c_void_p]
alq_quantum_circuit_free.restype = None

alq_quantum_circuit_from_qasm = LIBRARY.alq_quantum_circuit_from_qasm
alq_quantum_circuit_from_qasm.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_from_qasm.restype = ctypes.c_int32

alq_quantum_circuit_from_qasm_file = LIBRARY.alq_quantum_circuit_from_qasm_file
alq_quantum_circuit_from_qasm_file.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_from_qasm_file.restype = ctypes.c_int32

alq_quantum_circuit_get_creg = LIBRARY.alq_quantum_circuit_get_creg
alq_quantum_circuit_get_creg.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(AlqRegister)]
alq_quantum_circuit_get_creg.restype = ctypes.c_int32

alq_quantum_circuit_get_creg_count = LIBRARY.alq_quantum_circuit_get_creg_count
alq_quantum_circuit_get_creg_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_quantum_circuit_get_creg_count.restype = ctypes.c_int32

alq_quantum_circuit_get_instructions = LIBRARY.alq_quantum_circuit_get_instructions
alq_quantum_circuit_get_instructions.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_get_instructions.restype = ctypes.c_int32

alq_quantum_circuit_get_parameter = LIBRARY.alq_quantum_circuit_get_parameter
alq_quantum_circuit_get_parameter.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
alq_quantum_circuit_get_parameter.restype = ctypes.c_int32

alq_quantum_circuit_get_parameter_count = LIBRARY.alq_quantum_circuit_get_parameter_count
alq_quantum_circuit_get_parameter_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_quantum_circuit_get_parameter_count.restype = ctypes.c_int32

alq_quantum_circuit_get_qreg = LIBRARY.alq_quantum_circuit_get_qreg
alq_quantum_circuit_get_qreg.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(AlqRegister)]
alq_quantum_circuit_get_qreg.restype = ctypes.c_int32

alq_quantum_circuit_get_qreg_count = LIBRARY.alq_quantum_circuit_get_qreg_count
alq_quantum_circuit_get_qreg_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_quantum_circuit_get_qreg_count.restype = ctypes.c_int32

alq_quantum_circuit_inverse = LIBRARY.alq_quantum_circuit_inverse
alq_quantum_circuit_inverse.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_inverse.restype = ctypes.c_int32

alq_quantum_circuit_measure = LIBRARY.alq_quantum_circuit_measure
alq_quantum_circuit_measure.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_size_t]
alq_quantum_circuit_measure.restype = ctypes.c_int32

alq_quantum_circuit_measure_all = LIBRARY.alq_quantum_circuit_measure_all
alq_quantum_circuit_measure_all.argtypes = [ctypes.c_void_p]
alq_quantum_circuit_measure_all.restype = ctypes.c_int32

alq_quantum_circuit_new = LIBRARY.alq_quantum_circuit_new
alq_quantum_circuit_new.argtypes = [ctypes.c_size_t, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_new.restype = ctypes.c_int32

alq_quantum_circuit_num_clbits = LIBRARY.alq_quantum_circuit_num_clbits
alq_quantum_circuit_num_clbits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_quantum_circuit_num_clbits.restype = ctypes.c_int32

alq_quantum_circuit_num_qubits = LIBRARY.alq_quantum_circuit_num_qubits
alq_quantum_circuit_num_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_quantum_circuit_num_qubits.restype = ctypes.c_int32

alq_quantum_circuit_power = LIBRARY.alq_quantum_circuit_power
alq_quantum_circuit_power.argtypes = [ctypes.c_void_p, ctypes.c_int32, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_power.restype = ctypes.c_int32

alq_quantum_circuit_reset = LIBRARY.alq_quantum_circuit_reset
alq_quantum_circuit_reset.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
alq_quantum_circuit_reset.restype = ctypes.c_int32

alq_quantum_circuit_size = LIBRARY.alq_quantum_circuit_size
alq_quantum_circuit_size.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_quantum_circuit_size.restype = ctypes.c_int32

alq_quantum_circuit_to_qasm = LIBRARY.alq_quantum_circuit_to_qasm
alq_quantum_circuit_to_qasm.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_quantum_circuit_to_qasm.restype = ctypes.c_int32

alq_real_amplitudes = LIBRARY.alq_real_amplitudes
alq_real_amplitudes.argtypes = [ctypes.c_size_t, ctypes.c_int32, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_real_amplitudes.restype = ctypes.c_int32

alq_run_options_free = LIBRARY.alq_run_options_free
alq_run_options_free.argtypes = [ctypes.c_void_p]
alq_run_options_free.restype = None

alq_run_options_new = LIBRARY.alq_run_options_new
alq_run_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_run_options_new.restype = ctypes.c_int32

alq_run_options_set_shots = LIBRARY.alq_run_options_set_shots
alq_run_options_set_shots.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
alq_run_options_set_shots.restype = ctypes.c_int32

alq_simulate = LIBRARY.alq_simulate
alq_simulate.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_simulate.restype = ctypes.c_int32

alq_simulation_options_free = LIBRARY.alq_simulation_options_free
alq_simulation_options_free.argtypes = [ctypes.c_void_p]
alq_simulation_options_free.restype = None

alq_simulation_options_new = LIBRARY.alq_simulation_options_new
alq_simulation_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_simulation_options_new.restype = ctypes.c_int32

alq_simulation_options_set_max_qubits = LIBRARY.alq_simulation_options_set_max_qubits
alq_simulation_options_set_max_qubits.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
alq_simulation_options_set_max_qubits.restype = ctypes.c_int32

alq_simulation_options_set_noise = LIBRARY.alq_simulation_options_set_noise
alq_simulation_options_set_noise.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
alq_simulation_options_set_noise.restype = ctypes.c_int32

alq_simulation_options_set_seed = LIBRARY.alq_simulation_options_set_seed
alq_simulation_options_set_seed.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
alq_simulation_options_set_seed.restype = ctypes.c_int32

alq_simulation_options_set_shots = LIBRARY.alq_simulation_options_set_shots
alq_simulation_options_set_shots.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
alq_simulation_options_set_shots.restype = ctypes.c_int32

alq_simulation_result_free = LIBRARY.alq_simulation_result_free
alq_simulation_result_free.argtypes = [ctypes.c_void_p]
alq_simulation_result_free.restype = None

alq_simulation_result_get_counts = LIBRARY.alq_simulation_result_get_counts
alq_simulation_result_get_counts.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_simulation_result_get_counts.restype = ctypes.c_int32

alq_simulation_result_get_seed = LIBRARY.alq_simulation_result_get_seed
alq_simulation_result_get_seed.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint64)]
alq_simulation_result_get_seed.restype = ctypes.c_int32

alq_simulation_result_get_shots = LIBRARY.alq_simulation_result_get_shots
alq_simulation_result_get_shots.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint64)]
alq_simulation_result_get_shots.restype = ctypes.c_int32

alq_sparse_pauli_op_copy = LIBRARY.alq_sparse_pauli_op_copy
alq_sparse_pauli_op_copy.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_sparse_pauli_op_copy.restype = ctypes.c_int32

alq_sparse_pauli_op_free = LIBRARY.alq_sparse_pauli_op_free
alq_sparse_pauli_op_free.argtypes = [ctypes.c_void_p]
alq_sparse_pauli_op_free.restype = None

alq_sparse_pauli_op_from_list = LIBRARY.alq_sparse_pauli_op_from_list
alq_sparse_pauli_op_from_list.argtypes = [ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_sparse_pauli_op_from_list.restype = ctypes.c_int32

alq_sparse_pauli_op_get_term = LIBRARY.alq_sparse_pauli_op_get_term
alq_sparse_pauli_op_get_term.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(AlqPauliTerm)]
alq_sparse_pauli_op_get_term.restype = ctypes.c_int32

alq_sparse_pauli_op_get_term_count = LIBRARY.alq_sparse_pauli_op_get_term_count
alq_sparse_pauli_op_get_term_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_sparse_pauli_op_get_term_count.restype = ctypes.c_int32

alq_sparse_pauli_op_num_qubits = LIBRARY.alq_sparse_pauli_op_num_qubits
alq_sparse_pauli_op_num_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_sparse_pauli_op_num_qubits.restype = ctypes.c_int32

alq_statevector_evolve = LIBRARY.alq_statevector_evolve
alq_statevector_evolve.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_statevector_evolve.restype = ctypes.c_int32

alq_statevector_expectation_value = LIBRARY.alq_statevector_expectation_value
alq_statevector_expectation_value.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
alq_statevector_expectation_value.restype = ctypes.c_int32

alq_statevector_free = LIBRARY.alq_statevector_free
alq_statevector_free.argtypes = [ctypes.c_void_p]
alq_statevector_free.restype = None

alq_statevector_from_label = LIBRARY.alq_statevector_from_label
alq_statevector_from_label.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_statevector_from_label.restype = ctypes.c_int32

alq_statevector_get_amplitude = LIBRARY.alq_statevector_get_amplitude
alq_statevector_get_amplitude.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(AlqComplex)]
alq_statevector_get_amplitude.restype = ctypes.c_int32

alq_statevector_get_amplitudes = LIBRARY.alq_statevector_get_amplitudes
alq_statevector_get_amplitudes.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(AlqComplex)), ctypes.POINTER(ctypes.c_size_t)]
alq_statevector_get_amplitudes.restype = ctypes.c_int32

alq_statevector_get_memory_size = LIBRARY.alq_statevector_get_memory_size
alq_statevector_get_memory_size.argtypes = [ctypes.c_void_p]
alq_statevector_get_memory_size.restype = ctypes.c_size_t

alq_statevector_get_probabilities = LIBRARY.alq_statevector_get_probabilities
alq_statevector_get_probabilities.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_double)), ctypes.POINTER(ctypes.c_size_t)]
alq_statevector_get_probabilities.restype = ctypes.c_int32

alq_statevector_measure = LIBRARY.alq_statevector_measure
alq_statevector_measure.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64), ctypes.POINTER(ctypes.c_void_p)]
alq_statevector_measure.restype = ctypes.c_int32

alq_statevector_num_qubits = LIBRARY.alq_statevector_num_qubits
alq_statevector_num_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_statevector_num_qubits.restype = ctypes.c_int32

alq_statevector_sample_counts = LIBRARY.alq_statevector_sample_counts
alq_statevector_sample_counts.argtypes = [ctypes.c_void_p, ctypes.c_uint64, ctypes.POINTER(ctypes.c_uint64), ctypes.POINTER(ctypes.c_void_p)]
alq_statevector_sample_counts.restype = ctypes.c_int32

alq_svg_options_free = LIBRARY.alq_svg_options_free
alq_svg_options_free.argtypes = [ctypes.c_void_p]
alq_svg_options_free.restype = None

alq_svg_options_new = LIBRARY.alq_svg_options_new
alq_svg_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_svg_options_new.restype = ctypes.c_int32

alq_svg_options_set_fold = LIBRARY.alq_svg_options_set_fold
alq_svg_options_set_fold.argtypes = [ctypes.c_void_p, ctypes.c_int32]
alq_svg_options_set_fold.restype = ctypes.c_int32

alq_svg_options_set_scale = LIBRARY.alq_svg_options_set_scale
alq_svg_options_set_scale.argtypes = [ctypes.c_void_p, ctypes.c_double]
alq_svg_options_set_scale.restype = ctypes.c_int32

alq_svg_options_set_theme = LIBRARY.alq_svg_options_set_theme
alq_svg_options_set_theme.argtypes = [ctypes.c_void_p, ctypes.c_int32]
alq_svg_options_set_theme.restype = ctypes.c_int32

alq_target_copy = LIBRARY.alq_target_copy
alq_target_copy.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_target_copy.restype = ctypes.c_int32

alq_target_free = LIBRARY.alq_target_free
alq_target_free.argtypes = [ctypes.c_void_p]
alq_target_free.restype = None

alq_target_from_device_config = LIBRARY.alq_target_from_device_config
alq_target_from_device_config.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
alq_target_from_device_config.restype = ctypes.c_int32

alq_target_get_coupling = LIBRARY.alq_target_get_coupling
alq_target_get_coupling.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(AlqCoupling)]
alq_target_get_coupling.restype = ctypes.c_int32

alq_target_get_coupling_count = LIBRARY.alq_target_get_coupling_count
alq_target_get_coupling_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
alq_target_get_coupling_count.restype = ctypes.c_int32

alq_target_get_qubits = LIBRARY.alq_target_get_qubits
alq_target_get_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
alq_target_get_qubits.restype = ctypes.c_int32

alq_target_new = LIBRARY.alq_target_new
alq_target_new.argtypes = [ctypes.c_size_t, ctypes.POINTER(AlqCoupling), ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
alq_target_new.restype = ctypes.c_int32

alq_transpile = LIBRARY.alq_transpile
alq_transpile.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
alq_transpile.restype = ctypes.c_int32

alq_transpile_options_free = LIBRARY.alq_transpile_options_free
alq_transpile_options_free.argtypes = [ctypes.c_void_p]
alq_transpile_options_free.restype = None

alq_transpile_options_new = LIBRARY.alq_transpile_options_new
alq_transpile_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
alq_transpile_options_new.restype = ctypes.c_int32

alq_transpile_options_set_initial_layout = LIBRARY.alq_transpile_options_set_initial_layout
alq_transpile_options_set_initial_layout.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
alq_transpile_options_set_initial_layout.restype = ctypes.c_int32

alq_transpile_options_set_optimization_level = LIBRARY.alq_transpile_options_set_optimization_level
alq_transpile_options_set_optimization_level.argtypes = [ctypes.c_void_p, ctypes.c_uint8]
alq_transpile_options_set_optimization_level.restype = ctypes.c_int32

alq_transpile_options_set_should_reset_qubits = LIBRARY.alq_transpile_options_set_should_reset_qubits
alq_transpile_options_set_should_reset_qubits.argtypes = [ctypes.c_void_p, ctypes.c_bool]
alq_transpile_options_set_should_reset_qubits.restype = ctypes.c_int32
