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

"""The structs and functions of C, as `ctypes` has them."""

import ctypes

from .._library import open_library


class QraceBackendInfo(ctypes.Structure):
    _fields_ = [
        ("name", ctypes.c_char_p),
        ("version", ctypes.c_char_p),
        ("description", ctypes.c_char_p),
        ("num_qubits", ctypes.c_size_t),
        ("is_online", ctypes.c_bool),
        ("is_simulator", ctypes.c_bool),
    ]


class QraceBooking(ctypes.Structure):
    _fields_ = [
        ("id", ctypes.c_char_p),
        ("user_id", ctypes.c_char_p),
        ("starts_at", ctypes.c_double),
        ("ends_at", ctypes.c_double),
    ]


class QraceBookingRules(ctypes.Structure):
    _fields_ = [
        ("min_length", ctypes.c_double),
        ("max_length", ctypes.c_double),
        ("max_per_day", ctypes.c_uint64),
        ("max_idle_time", ctypes.c_double),
        ("max_days_ahead", ctypes.c_uint64),
    ]


class QraceComplex(ctypes.Structure):
    _fields_ = [
        ("re", ctypes.c_double),
        ("im", ctypes.c_double),
    ]


class QraceCount(ctypes.Structure):
    _fields_ = [
        ("key", ctypes.c_char_p),
        ("count", ctypes.c_uint64),
    ]


class QraceCoupling(ctypes.Structure):
    _fields_ = [
        ("qubit1", ctypes.c_size_t),
        ("qubit2", ctypes.c_size_t),
    ]


class QraceJobDataInfo(ctypes.Structure):
    _fields_ = [
        ("job_id", ctypes.c_char_p),
        ("meas_level", ctypes.c_int32),
        ("meas_return", ctypes.c_int32),
        ("shots", ctypes.c_uint64),
        ("measurement_count", ctypes.c_size_t),
    ]


class QraceMeasurement(ctypes.Structure):
    _fields_ = [
        ("circuit", ctypes.c_size_t),
        ("qubit", ctypes.c_int64),
        ("clbit", ctypes.c_size_t),
        ("frequency", ctypes.c_double),
        ("start", ctypes.c_double),
    ]


class QracePauliTerm(ctypes.Structure):
    _fields_ = [
        ("label", ctypes.c_char_p),
        ("coefficient", ctypes.c_double),
    ]


class QraceProject(ctypes.Structure):
    _fields_ = [
        ("id", ctypes.c_char_p),
        ("name", ctypes.c_char_p),
        ("description", ctypes.c_char_p),
        ("is_personal", ctypes.c_bool),
        ("is_active", ctypes.c_bool),
        ("is_pulse_allowed", ctypes.c_bool),
        ("qpu_seconds", ctypes.c_double),
    ]


class QraceRegister(ctypes.Structure):
    _fields_ = [
        ("name", ctypes.c_char_p),
        ("size", ctypes.c_size_t),
        ("is_indexed", ctypes.c_bool),
    ]


class QraceRequest(ctypes.Structure):
    _fields_ = [
        ("id", ctypes.c_char_p),
        ("kind", ctypes.c_char_p),
        ("project_name", ctypes.c_char_p),
        ("qpu_seconds", ctypes.c_double),
        ("reason", ctypes.c_char_p),
        ("status", ctypes.c_int32),
        ("answer", ctypes.c_char_p),
        ("granted_qpu_seconds", ctypes.c_double),
        ("created_at", ctypes.c_double),
    ]


LIBRARY = open_library("qrace_ffi")

qrace_adder = LIBRARY.qrace_adder
qrace_adder.argtypes = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_adder.restype = ctypes.c_int32

qrace_backend_cancel_booking = LIBRARY.qrace_backend_cancel_booking
qrace_backend_cancel_booking.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
qrace_backend_cancel_booking.restype = ctypes.c_int32

qrace_backend_change_booking = LIBRARY.qrace_backend_change_booking
qrace_backend_change_booking.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_double, ctypes.c_double]
qrace_backend_change_booking.restype = ctypes.c_int32

qrace_backend_create_booking = LIBRARY.qrace_backend_create_booking
qrace_backend_create_booking.argtypes = [ctypes.c_void_p, ctypes.c_double, ctypes.c_double, ctypes.POINTER(ctypes.c_void_p)]
qrace_backend_create_booking.restype = ctypes.c_int32

qrace_backend_free = LIBRARY.qrace_backend_free
qrace_backend_free.argtypes = [ctypes.c_void_p]
qrace_backend_free.restype = None

qrace_backend_get_booking_rules = LIBRARY.qrace_backend_get_booking_rules
qrace_backend_get_booking_rules.argtypes = [ctypes.c_void_p, ctypes.POINTER(QraceBookingRules)]
qrace_backend_get_booking_rules.restype = ctypes.c_int32

qrace_backend_get_bookings = LIBRARY.qrace_backend_get_bookings
qrace_backend_get_bookings.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_backend_get_bookings.restype = ctypes.c_int32

qrace_backend_get_info = LIBRARY.qrace_backend_get_info
qrace_backend_get_info.argtypes = [ctypes.c_void_p, ctypes.POINTER(QraceBackendInfo)]
qrace_backend_get_info.restype = ctypes.c_int32

qrace_backend_get_my_bookings = LIBRARY.qrace_backend_get_my_bookings
qrace_backend_get_my_bookings.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_backend_get_my_bookings.restype = ctypes.c_int32

qrace_backend_get_target = LIBRARY.qrace_backend_get_target
qrace_backend_get_target.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_backend_get_target.restype = ctypes.c_int32

qrace_backend_run = LIBRARY.qrace_backend_run
qrace_backend_run.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_backend_run.restype = ctypes.c_int32

qrace_backends_free = LIBRARY.qrace_backends_free
qrace_backends_free.argtypes = [ctypes.c_void_p]
qrace_backends_free.restype = None

qrace_backends_get_backend = LIBRARY.qrace_backends_get_backend
qrace_backends_get_backend.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_backends_get_backend.restype = ctypes.c_int32

qrace_backends_get_count = LIBRARY.qrace_backends_get_count
qrace_backends_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_backends_get_count.restype = ctypes.c_int32

qrace_bookings_free = LIBRARY.qrace_bookings_free
qrace_bookings_free.argtypes = [ctypes.c_void_p]
qrace_bookings_free.restype = None

qrace_bookings_get_booking = LIBRARY.qrace_bookings_get_booking
qrace_bookings_get_booking.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceBooking)]
qrace_bookings_get_booking.restype = ctypes.c_int32

qrace_bookings_get_count = LIBRARY.qrace_bookings_get_count
qrace_bookings_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_bookings_get_count.restype = ctypes.c_int32

qrace_circuits_add = LIBRARY.qrace_circuits_add
qrace_circuits_add.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
qrace_circuits_add.restype = ctypes.c_int32

qrace_circuits_free = LIBRARY.qrace_circuits_free
qrace_circuits_free.argtypes = [ctypes.c_void_p]
qrace_circuits_free.restype = None

qrace_circuits_new = LIBRARY.qrace_circuits_new
qrace_circuits_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_circuits_new.restype = ctypes.c_int32

qrace_convert_qasm2 = LIBRARY.qrace_convert_qasm2
qrace_convert_qasm2.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_convert_qasm2.restype = ctypes.c_int32

qrace_counts_free = LIBRARY.qrace_counts_free
qrace_counts_free.argtypes = [ctypes.c_void_p]
qrace_counts_free.restype = None

qrace_counts_from_list = LIBRARY.qrace_counts_from_list
qrace_counts_from_list.argtypes = [ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_counts_from_list.restype = ctypes.c_int32

qrace_counts_get = LIBRARY.qrace_counts_get
qrace_counts_get.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceCount)]
qrace_counts_get.restype = ctypes.c_int32

qrace_counts_get_count = LIBRARY.qrace_counts_get_count
qrace_counts_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_counts_get_count.restype = ctypes.c_int32

qrace_draw = LIBRARY.qrace_draw
qrace_draw.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_draw.restype = ctypes.c_int32

qrace_draw_histogram_of_runs_svg = LIBRARY.qrace_draw_histogram_of_runs_svg
qrace_draw_histogram_of_runs_svg.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_draw_histogram_of_runs_svg.restype = ctypes.c_int32

qrace_draw_histogram_svg = LIBRARY.qrace_draw_histogram_svg
qrace_draw_histogram_svg.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_draw_histogram_svg.restype = ctypes.c_int32

qrace_draw_latex = LIBRARY.qrace_draw_latex
qrace_draw_latex.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_draw_latex.restype = ctypes.c_int32

qrace_draw_options_free = LIBRARY.qrace_draw_options_free
qrace_draw_options_free.argtypes = [ctypes.c_void_p]
qrace_draw_options_free.restype = None

qrace_draw_options_new = LIBRARY.qrace_draw_options_new
qrace_draw_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_draw_options_new.restype = ctypes.c_int32

qrace_draw_options_set_fold = LIBRARY.qrace_draw_options_set_fold
qrace_draw_options_set_fold.argtypes = [ctypes.c_void_p, ctypes.c_int32]
qrace_draw_options_set_fold.restype = ctypes.c_int32

qrace_draw_svg = LIBRARY.qrace_draw_svg
qrace_draw_svg.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_draw_svg.restype = ctypes.c_int32

qrace_efficient_su2 = LIBRARY.qrace_efficient_su2
qrace_efficient_su2.argtypes = [ctypes.c_size_t, ctypes.c_int32, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_efficient_su2.restype = ctypes.c_int32

qrace_estimate_expectation_value = LIBRARY.qrace_estimate_expectation_value
qrace_estimate_expectation_value.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
qrace_estimate_expectation_value.restype = ctypes.c_int32

qrace_fitted_circuit_free = LIBRARY.qrace_fitted_circuit_free
qrace_fitted_circuit_free.argtypes = [ctypes.c_void_p]
qrace_fitted_circuit_free.restype = None

qrace_fitted_circuit_get_circuit = LIBRARY.qrace_fitted_circuit_get_circuit
qrace_fitted_circuit_get_circuit.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_fitted_circuit_get_circuit.restype = ctypes.c_int32

qrace_fitted_circuit_get_final_layout = LIBRARY.qrace_fitted_circuit_get_final_layout
qrace_fitted_circuit_get_final_layout.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
qrace_fitted_circuit_get_final_layout.restype = ctypes.c_int32

qrace_fitted_circuit_get_initial_layout = LIBRARY.qrace_fitted_circuit_get_initial_layout
qrace_fitted_circuit_get_initial_layout.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
qrace_fitted_circuit_get_initial_layout.restype = ctypes.c_int32

qrace_format_qasm = LIBRARY.qrace_format_qasm
qrace_format_qasm.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_format_qasm.restype = ctypes.c_int32

qrace_free_string = LIBRARY.qrace_free_string
qrace_free_string.argtypes = [ctypes.c_void_p]
qrace_free_string.restype = None

qrace_get_counts_of_shots = LIBRARY.qrace_get_counts_of_shots
qrace_get_counts_of_shots.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_get_counts_of_shots.restype = ctypes.c_int32

qrace_get_expectation_value = LIBRARY.qrace_get_expectation_value
qrace_get_expectation_value.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
qrace_get_expectation_value.restype = ctypes.c_int32

qrace_get_expectation_value_of_counts = LIBRARY.qrace_get_expectation_value_of_counts
qrace_get_expectation_value_of_counts.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
qrace_get_expectation_value_of_counts.restype = ctypes.c_int32

qrace_get_gradient = LIBRARY.qrace_get_gradient
qrace_get_gradient.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_get_gradient.restype = ctypes.c_int32

qrace_get_statevector = LIBRARY.qrace_get_statevector
qrace_get_statevector.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_get_statevector.restype = ctypes.c_int32

qrace_get_version = LIBRARY.qrace_get_version
qrace_get_version.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_get_version.restype = ctypes.c_int32

qrace_gradient_free = LIBRARY.qrace_gradient_free
qrace_gradient_free.argtypes = [ctypes.c_void_p]
qrace_gradient_free.restype = None

qrace_gradient_get_values = LIBRARY.qrace_gradient_get_values
qrace_gradient_get_values.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_double)), ctypes.POINTER(ctypes.c_size_t)]
qrace_gradient_get_values.restype = ctypes.c_int32

qrace_grover_operator = LIBRARY.qrace_grover_operator
qrace_grover_operator.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_grover_operator.restype = ctypes.c_int32

qrace_grover_oracle = LIBRARY.qrace_grover_oracle
qrace_grover_oracle.argtypes = [ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_grover_oracle.restype = ctypes.c_int32

qrace_histogram_options_free = LIBRARY.qrace_histogram_options_free
qrace_histogram_options_free.argtypes = [ctypes.c_void_p]
qrace_histogram_options_free.restype = None

qrace_histogram_options_new = LIBRARY.qrace_histogram_options_new
qrace_histogram_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_histogram_options_new.restype = ctypes.c_int32

qrace_histogram_options_set_scale = LIBRARY.qrace_histogram_options_set_scale
qrace_histogram_options_set_scale.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_histogram_options_set_scale.restype = ctypes.c_int32

qrace_histogram_options_set_should_show_probabilities = LIBRARY.qrace_histogram_options_set_should_show_probabilities
qrace_histogram_options_set_should_show_probabilities.argtypes = [ctypes.c_void_p, ctypes.c_bool]
qrace_histogram_options_set_should_show_probabilities.restype = ctypes.c_int32

qrace_histogram_options_set_theme = LIBRARY.qrace_histogram_options_set_theme
qrace_histogram_options_set_theme.argtypes = [ctypes.c_void_p, ctypes.c_int32]
qrace_histogram_options_set_theme.restype = ctypes.c_int32

qrace_histogram_runs_add = LIBRARY.qrace_histogram_runs_add
qrace_histogram_runs_add.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_void_p]
qrace_histogram_runs_add.restype = ctypes.c_int32

qrace_histogram_runs_free = LIBRARY.qrace_histogram_runs_free
qrace_histogram_runs_free.argtypes = [ctypes.c_void_p]
qrace_histogram_runs_free.restype = None

qrace_histogram_runs_new = LIBRARY.qrace_histogram_runs_new
qrace_histogram_runs_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_histogram_runs_new.restype = ctypes.c_int32

qrace_instructions_free = LIBRARY.qrace_instructions_free
qrace_instructions_free.argtypes = [ctypes.c_void_p]
qrace_instructions_free.restype = None

qrace_instructions_get_clbits = LIBRARY.qrace_instructions_get_clbits
qrace_instructions_get_clbits.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
qrace_instructions_get_clbits.restype = ctypes.c_int32

qrace_instructions_get_condition_clbits = LIBRARY.qrace_instructions_get_condition_clbits
qrace_instructions_get_condition_clbits.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
qrace_instructions_get_condition_clbits.restype = ctypes.c_int32

qrace_instructions_get_condition_values = LIBRARY.qrace_instructions_get_condition_values
qrace_instructions_get_condition_values.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_uint64)), ctypes.POINTER(ctypes.c_size_t)]
qrace_instructions_get_condition_values.restype = ctypes.c_int32

qrace_instructions_get_count = LIBRARY.qrace_instructions_get_count
qrace_instructions_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_instructions_get_count.restype = ctypes.c_int32

qrace_instructions_get_else_block = LIBRARY.qrace_instructions_get_else_block
qrace_instructions_get_else_block.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_instructions_get_else_block.restype = ctypes.c_int32

qrace_instructions_get_if_block = LIBRARY.qrace_instructions_get_if_block
qrace_instructions_get_if_block.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_instructions_get_if_block.restype = ctypes.c_int32

qrace_instructions_get_name = LIBRARY.qrace_instructions_get_name
qrace_instructions_get_name.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
qrace_instructions_get_name.restype = ctypes.c_int32

qrace_instructions_get_params = LIBRARY.qrace_instructions_get_params
qrace_instructions_get_params.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_double)), ctypes.POINTER(ctypes.c_size_t)]
qrace_instructions_get_params.restype = ctypes.c_int32

qrace_instructions_get_qubits = LIBRARY.qrace_instructions_get_qubits
qrace_instructions_get_qubits.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
qrace_instructions_get_qubits.restype = ctypes.c_int32

qrace_job_cancel = LIBRARY.qrace_job_cancel
qrace_job_cancel.argtypes = [ctypes.c_void_p]
qrace_job_cancel.restype = ctypes.c_int32

qrace_job_data_free = LIBRARY.qrace_job_data_free
qrace_job_data_free.argtypes = [ctypes.c_void_p]
qrace_job_data_free.restype = None

qrace_job_data_get_info = LIBRARY.qrace_job_data_get_info
qrace_job_data_get_info.argtypes = [ctypes.c_void_p, ctypes.POINTER(QraceJobDataInfo)]
qrace_job_data_get_info.restype = ctypes.c_int32

qrace_job_data_get_measurement = LIBRARY.qrace_job_data_get_measurement
qrace_job_data_get_measurement.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceMeasurement)]
qrace_job_data_get_measurement.restype = ctypes.c_int32

qrace_job_data_get_points = LIBRARY.qrace_job_data_get_points
qrace_job_data_get_points.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(QraceComplex)), ctypes.POINTER(ctypes.c_size_t)]
qrace_job_data_get_points.restype = ctypes.c_int32

qrace_job_data_read = LIBRARY.qrace_job_data_read
qrace_job_data_read.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_job_data_read.restype = ctypes.c_int32

qrace_job_free = LIBRARY.qrace_job_free
qrace_job_free.argtypes = [ctypes.c_void_p]
qrace_job_free.restype = None

qrace_job_get_data = LIBRARY.qrace_job_get_data
qrace_job_get_data.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_job_get_data.restype = ctypes.c_int32

qrace_job_get_id = LIBRARY.qrace_job_get_id
qrace_job_get_id.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_char_p)]
qrace_job_get_id.restype = ctypes.c_int32

qrace_job_get_result = LIBRARY.qrace_job_get_result
qrace_job_get_result.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_job_get_result.restype = ctypes.c_int32

qrace_job_get_status = LIBRARY.qrace_job_get_status
qrace_job_get_status.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_int32)]
qrace_job_get_status.restype = ctypes.c_int32

qrace_job_result_free = LIBRARY.qrace_job_result_free
qrace_job_result_free.argtypes = [ctypes.c_void_p]
qrace_job_result_free.restype = None

qrace_job_result_get_circuit_count = LIBRARY.qrace_job_result_get_circuit_count
qrace_job_result_get_circuit_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_job_result_get_circuit_count.restype = ctypes.c_int32

qrace_job_result_get_counts = LIBRARY.qrace_job_result_get_counts
qrace_job_result_get_counts.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_job_result_get_counts.restype = ctypes.c_int32

qrace_job_result_get_meas_level = LIBRARY.qrace_job_result_get_meas_level
qrace_job_result_get_meas_level.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_int32)]
qrace_job_result_get_meas_level.restype = ctypes.c_int32

qrace_job_result_get_measured_bit_count = LIBRARY.qrace_job_result_get_measured_bit_count
qrace_job_result_get_measured_bit_count.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
qrace_job_result_get_measured_bit_count.restype = ctypes.c_int32

qrace_job_result_get_memory = LIBRARY.qrace_job_result_get_memory
qrace_job_result_get_memory.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_job_result_get_memory.restype = ctypes.c_int32

qrace_job_result_get_points = LIBRARY.qrace_job_result_get_points
qrace_job_result_get_points.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_size_t, ctypes.POINTER(ctypes.POINTER(QraceComplex)), ctypes.POINTER(ctypes.c_size_t)]
qrace_job_result_get_points.restype = ctypes.c_int32

qrace_job_result_get_shots = LIBRARY.qrace_job_result_get_shots
qrace_job_result_get_shots.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint64)]
qrace_job_result_get_shots.restype = ctypes.c_int32

qrace_job_save_data = LIBRARY.qrace_job_save_data
qrace_job_save_data.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
qrace_job_save_data.restype = ctypes.c_int32

qrace_job_wait = LIBRARY.qrace_job_wait
qrace_job_wait.argtypes = [ctypes.c_void_p, ctypes.c_double, ctypes.POINTER(ctypes.c_int32)]
qrace_job_wait.restype = ctypes.c_int32

qrace_last_error_column = LIBRARY.qrace_last_error_column
qrace_last_error_column.argtypes = []
qrace_last_error_column.restype = ctypes.c_uint32

qrace_last_error_line = LIBRARY.qrace_last_error_line
qrace_last_error_line.argtypes = []
qrace_last_error_line.restype = ctypes.c_uint32

qrace_last_error_message = LIBRARY.qrace_last_error_message
qrace_last_error_message.argtypes = []
qrace_last_error_message.restype = ctypes.c_char_p

qrace_latex_options_free = LIBRARY.qrace_latex_options_free
qrace_latex_options_free.argtypes = [ctypes.c_void_p]
qrace_latex_options_free.restype = None

qrace_latex_options_new = LIBRARY.qrace_latex_options_new
qrace_latex_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_latex_options_new.restype = ctypes.c_int32

qrace_latex_options_set_fold = LIBRARY.qrace_latex_options_set_fold
qrace_latex_options_set_fold.argtypes = [ctypes.c_void_p, ctypes.c_int32]
qrace_latex_options_set_fold.restype = ctypes.c_int32

qrace_measured_bits_free = LIBRARY.qrace_measured_bits_free
qrace_measured_bits_free.argtypes = [ctypes.c_void_p]
qrace_measured_bits_free.restype = None

qrace_measured_bits_new = LIBRARY.qrace_measured_bits_new
qrace_measured_bits_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_measured_bits_new.restype = ctypes.c_int32

qrace_measured_bits_set = LIBRARY.qrace_measured_bits_set
qrace_measured_bits_set.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t]
qrace_measured_bits_set.restype = ctypes.c_int32

qrace_measured_state_free = LIBRARY.qrace_measured_state_free
qrace_measured_state_free.argtypes = [ctypes.c_void_p]
qrace_measured_state_free.restype = None

qrace_measured_state_get_statevector = LIBRARY.qrace_measured_state_get_statevector
qrace_measured_state_get_statevector.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_measured_state_get_statevector.restype = ctypes.c_int32

qrace_measured_state_get_value = LIBRARY.qrace_measured_state_get_value
qrace_measured_state_get_value.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_measured_state_get_value.restype = ctypes.c_int32

qrace_multiplier = LIBRARY.qrace_multiplier
qrace_multiplier.argtypes = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_multiplier.restype = ctypes.c_int32

qrace_noise_model_add_local = LIBRARY.qrace_noise_model_add_local
qrace_noise_model_add_local.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.c_void_p]
qrace_noise_model_add_local.restype = ctypes.c_int32

qrace_noise_model_free = LIBRARY.qrace_noise_model_free
qrace_noise_model_free.argtypes = [ctypes.c_void_p]
qrace_noise_model_free.restype = None

qrace_noise_model_new = LIBRARY.qrace_noise_model_new
qrace_noise_model_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_noise_model_new.restype = ctypes.c_int32

qrace_noise_model_set_bit_flip = LIBRARY.qrace_noise_model_set_bit_flip
qrace_noise_model_set_bit_flip.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_noise_model_set_bit_flip.restype = ctypes.c_int32

qrace_noise_model_set_depolarizing = LIBRARY.qrace_noise_model_set_depolarizing
qrace_noise_model_set_depolarizing.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_noise_model_set_depolarizing.restype = ctypes.c_int32

qrace_noise_model_set_depolarizing_pair = LIBRARY.qrace_noise_model_set_depolarizing_pair
qrace_noise_model_set_depolarizing_pair.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_noise_model_set_depolarizing_pair.restype = ctypes.c_int32

qrace_noise_model_set_depolarizing_two_qubit = LIBRARY.qrace_noise_model_set_depolarizing_two_qubit
qrace_noise_model_set_depolarizing_two_qubit.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_noise_model_set_depolarizing_two_qubit.restype = ctypes.c_int32

qrace_noise_model_set_phase_flip = LIBRARY.qrace_noise_model_set_phase_flip
qrace_noise_model_set_phase_flip.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_noise_model_set_phase_flip.restype = ctypes.c_int32

qrace_noise_model_set_readout_0_as_1 = LIBRARY.qrace_noise_model_set_readout_0_as_1
qrace_noise_model_set_readout_0_as_1.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_noise_model_set_readout_0_as_1.restype = ctypes.c_int32

qrace_noise_model_set_readout_1_as_0 = LIBRARY.qrace_noise_model_set_readout_1_as_0
qrace_noise_model_set_readout_1_as_0.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_noise_model_set_readout_1_as_0.restype = ctypes.c_int32

qrace_noise_model_set_relaxation = LIBRARY.qrace_noise_model_set_relaxation
qrace_noise_model_set_relaxation.argtypes = [ctypes.c_void_p, ctypes.c_double, ctypes.c_double, ctypes.c_double]
qrace_noise_model_set_relaxation.restype = ctypes.c_int32

qrace_optimal_num_iterations = LIBRARY.qrace_optimal_num_iterations
qrace_optimal_num_iterations.argtypes = [ctypes.c_uint64, ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint32)]
qrace_optimal_num_iterations.restype = ctypes.c_int32

qrace_phase_estimation = LIBRARY.qrace_phase_estimation
qrace_phase_estimation.argtypes = [ctypes.c_size_t, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_phase_estimation.restype = ctypes.c_int32

qrace_prepare_state = LIBRARY.qrace_prepare_state
qrace_prepare_state.argtypes = [ctypes.POINTER(QraceComplex), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_prepare_state.restype = ctypes.c_int32

qrace_projects_free = LIBRARY.qrace_projects_free
qrace_projects_free.argtypes = [ctypes.c_void_p]
qrace_projects_free.restype = None

qrace_projects_get_count = LIBRARY.qrace_projects_get_count
qrace_projects_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_projects_get_count.restype = ctypes.c_int32

qrace_projects_get_project = LIBRARY.qrace_projects_get_project
qrace_projects_get_project.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceProject)]
qrace_projects_get_project.restype = ctypes.c_int32

qrace_provider_create_time_request = LIBRARY.qrace_provider_create_time_request
qrace_provider_create_time_request.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_double, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_create_time_request.restype = ctypes.c_int32

qrace_provider_free = LIBRARY.qrace_provider_free
qrace_provider_free.argtypes = [ctypes.c_void_p]
qrace_provider_free.restype = None

qrace_provider_get_backend = LIBRARY.qrace_provider_get_backend
qrace_provider_get_backend.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_get_backend.restype = ctypes.c_int32

qrace_provider_get_backends = LIBRARY.qrace_provider_get_backends
qrace_provider_get_backends.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_get_backends.restype = ctypes.c_int32

qrace_provider_get_for_user = LIBRARY.qrace_provider_get_for_user
qrace_provider_get_for_user.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_get_for_user.restype = ctypes.c_int32

qrace_provider_get_job = LIBRARY.qrace_provider_get_job
qrace_provider_get_job.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_get_job.restype = ctypes.c_int32

qrace_provider_get_projects = LIBRARY.qrace_provider_get_projects
qrace_provider_get_projects.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_get_projects.restype = ctypes.c_int32

qrace_provider_get_requests = LIBRARY.qrace_provider_get_requests
qrace_provider_get_requests.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_get_requests.restype = ctypes.c_int32

qrace_provider_new = LIBRARY.qrace_provider_new
qrace_provider_new.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_new.restype = ctypes.c_int32

qrace_provider_new_with_key = LIBRARY.qrace_provider_new_with_key
qrace_provider_new_with_key.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_provider_new_with_key.restype = ctypes.c_int32

qrace_qaoa_ansatz = LIBRARY.qrace_qaoa_ansatz
qrace_qaoa_ansatz.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_qaoa_ansatz.restype = ctypes.c_int32

qrace_qft = LIBRARY.qrace_qft
qrace_qft.argtypes = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_qft.restype = ctypes.c_int32

qrace_quantum_circuit_add_classical_register = LIBRARY.qrace_quantum_circuit_add_classical_register
qrace_quantum_circuit_add_classical_register.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p]
qrace_quantum_circuit_add_classical_register.restype = ctypes.c_int32

qrace_quantum_circuit_add_quantum_register = LIBRARY.qrace_quantum_circuit_add_quantum_register
qrace_quantum_circuit_add_quantum_register.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_char_p]
qrace_quantum_circuit_add_quantum_register.restype = ctypes.c_int32

qrace_quantum_circuit_append = LIBRARY.qrace_quantum_circuit_append
qrace_quantum_circuit_append.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
qrace_quantum_circuit_append.restype = ctypes.c_int32

qrace_quantum_circuit_append_expressions = LIBRARY.qrace_quantum_circuit_append_expressions
qrace_quantum_circuit_append_expressions.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
qrace_quantum_circuit_append_expressions.restype = ctypes.c_int32

qrace_quantum_circuit_assign_parameters = LIBRARY.qrace_quantum_circuit_assign_parameters
qrace_quantum_circuit_assign_parameters.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_assign_parameters.restype = ctypes.c_int32

qrace_quantum_circuit_barrier = LIBRARY.qrace_quantum_circuit_barrier
qrace_quantum_circuit_barrier.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
qrace_quantum_circuit_barrier.restype = ctypes.c_int32

qrace_quantum_circuit_compose = LIBRARY.qrace_quantum_circuit_compose
qrace_quantum_circuit_compose.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_compose.restype = ctypes.c_int32

qrace_quantum_circuit_control = LIBRARY.qrace_quantum_circuit_control
qrace_quantum_circuit_control.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_control.restype = ctypes.c_int32

qrace_quantum_circuit_copy = LIBRARY.qrace_quantum_circuit_copy
qrace_quantum_circuit_copy.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_copy.restype = ctypes.c_int32

qrace_quantum_circuit_count_ops = LIBRARY.qrace_quantum_circuit_count_ops
qrace_quantum_circuit_count_ops.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_count_ops.restype = ctypes.c_int32

qrace_quantum_circuit_delay = LIBRARY.qrace_quantum_circuit_delay
qrace_quantum_circuit_delay.argtypes = [ctypes.c_void_p, ctypes.c_double, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.c_char_p]
qrace_quantum_circuit_delay.restype = ctypes.c_int32

qrace_quantum_circuit_depth = LIBRARY.qrace_quantum_circuit_depth
qrace_quantum_circuit_depth.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_quantum_circuit_depth.restype = ctypes.c_int32

qrace_quantum_circuit_free = LIBRARY.qrace_quantum_circuit_free
qrace_quantum_circuit_free.argtypes = [ctypes.c_void_p]
qrace_quantum_circuit_free.restype = None

qrace_quantum_circuit_from_qasm = LIBRARY.qrace_quantum_circuit_from_qasm
qrace_quantum_circuit_from_qasm.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_from_qasm.restype = ctypes.c_int32

qrace_quantum_circuit_from_qasm_file = LIBRARY.qrace_quantum_circuit_from_qasm_file
qrace_quantum_circuit_from_qasm_file.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_from_qasm_file.restype = ctypes.c_int32

qrace_quantum_circuit_get_creg = LIBRARY.qrace_quantum_circuit_get_creg
qrace_quantum_circuit_get_creg.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceRegister)]
qrace_quantum_circuit_get_creg.restype = ctypes.c_int32

qrace_quantum_circuit_get_creg_count = LIBRARY.qrace_quantum_circuit_get_creg_count
qrace_quantum_circuit_get_creg_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_quantum_circuit_get_creg_count.restype = ctypes.c_int32

qrace_quantum_circuit_get_instructions = LIBRARY.qrace_quantum_circuit_get_instructions
qrace_quantum_circuit_get_instructions.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_get_instructions.restype = ctypes.c_int32

qrace_quantum_circuit_get_parameter = LIBRARY.qrace_quantum_circuit_get_parameter
qrace_quantum_circuit_get_parameter.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)]
qrace_quantum_circuit_get_parameter.restype = ctypes.c_int32

qrace_quantum_circuit_get_parameter_count = LIBRARY.qrace_quantum_circuit_get_parameter_count
qrace_quantum_circuit_get_parameter_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_quantum_circuit_get_parameter_count.restype = ctypes.c_int32

qrace_quantum_circuit_get_qreg = LIBRARY.qrace_quantum_circuit_get_qreg
qrace_quantum_circuit_get_qreg.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceRegister)]
qrace_quantum_circuit_get_qreg.restype = ctypes.c_int32

qrace_quantum_circuit_get_qreg_count = LIBRARY.qrace_quantum_circuit_get_qreg_count
qrace_quantum_circuit_get_qreg_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_quantum_circuit_get_qreg_count.restype = ctypes.c_int32

qrace_quantum_circuit_inverse = LIBRARY.qrace_quantum_circuit_inverse
qrace_quantum_circuit_inverse.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_inverse.restype = ctypes.c_int32

qrace_quantum_circuit_measure = LIBRARY.qrace_quantum_circuit_measure
qrace_quantum_circuit_measure.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_size_t]
qrace_quantum_circuit_measure.restype = ctypes.c_int32

qrace_quantum_circuit_measure_all = LIBRARY.qrace_quantum_circuit_measure_all
qrace_quantum_circuit_measure_all.argtypes = [ctypes.c_void_p]
qrace_quantum_circuit_measure_all.restype = ctypes.c_int32

qrace_quantum_circuit_new = LIBRARY.qrace_quantum_circuit_new
qrace_quantum_circuit_new.argtypes = [ctypes.c_size_t, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_new.restype = ctypes.c_int32

qrace_quantum_circuit_num_clbits = LIBRARY.qrace_quantum_circuit_num_clbits
qrace_quantum_circuit_num_clbits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_quantum_circuit_num_clbits.restype = ctypes.c_int32

qrace_quantum_circuit_num_qubits = LIBRARY.qrace_quantum_circuit_num_qubits
qrace_quantum_circuit_num_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_quantum_circuit_num_qubits.restype = ctypes.c_int32

qrace_quantum_circuit_power = LIBRARY.qrace_quantum_circuit_power
qrace_quantum_circuit_power.argtypes = [ctypes.c_void_p, ctypes.c_int32, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_power.restype = ctypes.c_int32

qrace_quantum_circuit_reset = LIBRARY.qrace_quantum_circuit_reset
qrace_quantum_circuit_reset.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
qrace_quantum_circuit_reset.restype = ctypes.c_int32

qrace_quantum_circuit_size = LIBRARY.qrace_quantum_circuit_size
qrace_quantum_circuit_size.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_quantum_circuit_size.restype = ctypes.c_int32

qrace_quantum_circuit_to_qasm = LIBRARY.qrace_quantum_circuit_to_qasm
qrace_quantum_circuit_to_qasm.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_quantum_circuit_to_qasm.restype = ctypes.c_int32

qrace_real_amplitudes = LIBRARY.qrace_real_amplitudes
qrace_real_amplitudes.argtypes = [ctypes.c_size_t, ctypes.c_int32, ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_real_amplitudes.restype = ctypes.c_int32

qrace_requests_free = LIBRARY.qrace_requests_free
qrace_requests_free.argtypes = [ctypes.c_void_p]
qrace_requests_free.restype = None

qrace_requests_get_count = LIBRARY.qrace_requests_get_count
qrace_requests_get_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_requests_get_count.restype = ctypes.c_int32

qrace_requests_get_request = LIBRARY.qrace_requests_get_request
qrace_requests_get_request.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceRequest)]
qrace_requests_get_request.restype = ctypes.c_int32

qrace_run_options_free = LIBRARY.qrace_run_options_free
qrace_run_options_free.argtypes = [ctypes.c_void_p]
qrace_run_options_free.restype = None

qrace_run_options_new = LIBRARY.qrace_run_options_new
qrace_run_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_run_options_new.restype = ctypes.c_int32

qrace_run_options_set_meas_level = LIBRARY.qrace_run_options_set_meas_level
qrace_run_options_set_meas_level.argtypes = [ctypes.c_void_p, ctypes.c_int32]
qrace_run_options_set_meas_level.restype = ctypes.c_int32

qrace_run_options_set_meas_return = LIBRARY.qrace_run_options_set_meas_return
qrace_run_options_set_meas_return.argtypes = [ctypes.c_void_p, ctypes.c_int32]
qrace_run_options_set_meas_return.restype = ctypes.c_int32

qrace_run_options_set_project_id = LIBRARY.qrace_run_options_set_project_id
qrace_run_options_set_project_id.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
qrace_run_options_set_project_id.restype = ctypes.c_int32

qrace_run_options_set_shots = LIBRARY.qrace_run_options_set_shots
qrace_run_options_set_shots.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
qrace_run_options_set_shots.restype = ctypes.c_int32

qrace_simulate = LIBRARY.qrace_simulate
qrace_simulate.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_simulate.restype = ctypes.c_int32

qrace_simulation_options_free = LIBRARY.qrace_simulation_options_free
qrace_simulation_options_free.argtypes = [ctypes.c_void_p]
qrace_simulation_options_free.restype = None

qrace_simulation_options_new = LIBRARY.qrace_simulation_options_new
qrace_simulation_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_simulation_options_new.restype = ctypes.c_int32

qrace_simulation_options_set_max_qubits = LIBRARY.qrace_simulation_options_set_max_qubits
qrace_simulation_options_set_max_qubits.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
qrace_simulation_options_set_max_qubits.restype = ctypes.c_int32

qrace_simulation_options_set_noise = LIBRARY.qrace_simulation_options_set_noise
qrace_simulation_options_set_noise.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
qrace_simulation_options_set_noise.restype = ctypes.c_int32

qrace_simulation_options_set_seed = LIBRARY.qrace_simulation_options_set_seed
qrace_simulation_options_set_seed.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
qrace_simulation_options_set_seed.restype = ctypes.c_int32

qrace_simulation_options_set_shots = LIBRARY.qrace_simulation_options_set_shots
qrace_simulation_options_set_shots.argtypes = [ctypes.c_void_p, ctypes.c_uint64]
qrace_simulation_options_set_shots.restype = ctypes.c_int32

qrace_simulation_result_free = LIBRARY.qrace_simulation_result_free
qrace_simulation_result_free.argtypes = [ctypes.c_void_p]
qrace_simulation_result_free.restype = None

qrace_simulation_result_get_counts = LIBRARY.qrace_simulation_result_get_counts
qrace_simulation_result_get_counts.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_simulation_result_get_counts.restype = ctypes.c_int32

qrace_simulation_result_get_seed = LIBRARY.qrace_simulation_result_get_seed
qrace_simulation_result_get_seed.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint64)]
qrace_simulation_result_get_seed.restype = ctypes.c_int32

qrace_simulation_result_get_shots = LIBRARY.qrace_simulation_result_get_shots
qrace_simulation_result_get_shots.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_uint64)]
qrace_simulation_result_get_shots.restype = ctypes.c_int32

qrace_sparse_pauli_op_copy = LIBRARY.qrace_sparse_pauli_op_copy
qrace_sparse_pauli_op_copy.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_sparse_pauli_op_copy.restype = ctypes.c_int32

qrace_sparse_pauli_op_free = LIBRARY.qrace_sparse_pauli_op_free
qrace_sparse_pauli_op_free.argtypes = [ctypes.c_void_p]
qrace_sparse_pauli_op_free.restype = None

qrace_sparse_pauli_op_from_list = LIBRARY.qrace_sparse_pauli_op_from_list
qrace_sparse_pauli_op_from_list.argtypes = [ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_double), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_sparse_pauli_op_from_list.restype = ctypes.c_int32

qrace_sparse_pauli_op_get_term = LIBRARY.qrace_sparse_pauli_op_get_term
qrace_sparse_pauli_op_get_term.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QracePauliTerm)]
qrace_sparse_pauli_op_get_term.restype = ctypes.c_int32

qrace_sparse_pauli_op_get_term_count = LIBRARY.qrace_sparse_pauli_op_get_term_count
qrace_sparse_pauli_op_get_term_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_sparse_pauli_op_get_term_count.restype = ctypes.c_int32

qrace_sparse_pauli_op_num_qubits = LIBRARY.qrace_sparse_pauli_op_num_qubits
qrace_sparse_pauli_op_num_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_sparse_pauli_op_num_qubits.restype = ctypes.c_int32

qrace_statevector_evolve = LIBRARY.qrace_statevector_evolve
qrace_statevector_evolve.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_statevector_evolve.restype = ctypes.c_int32

qrace_statevector_expectation_value = LIBRARY.qrace_statevector_expectation_value
qrace_statevector_expectation_value.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
qrace_statevector_expectation_value.restype = ctypes.c_int32

qrace_statevector_free = LIBRARY.qrace_statevector_free
qrace_statevector_free.argtypes = [ctypes.c_void_p]
qrace_statevector_free.restype = None

qrace_statevector_from_label = LIBRARY.qrace_statevector_from_label
qrace_statevector_from_label.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_statevector_from_label.restype = ctypes.c_int32

qrace_statevector_get_amplitude = LIBRARY.qrace_statevector_get_amplitude
qrace_statevector_get_amplitude.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceComplex)]
qrace_statevector_get_amplitude.restype = ctypes.c_int32

qrace_statevector_get_amplitudes = LIBRARY.qrace_statevector_get_amplitudes
qrace_statevector_get_amplitudes.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(QraceComplex)), ctypes.POINTER(ctypes.c_size_t)]
qrace_statevector_get_amplitudes.restype = ctypes.c_int32

qrace_statevector_get_memory_size = LIBRARY.qrace_statevector_get_memory_size
qrace_statevector_get_memory_size.argtypes = [ctypes.c_void_p]
qrace_statevector_get_memory_size.restype = ctypes.c_size_t

qrace_statevector_get_probabilities = LIBRARY.qrace_statevector_get_probabilities
qrace_statevector_get_probabilities.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_double)), ctypes.POINTER(ctypes.c_size_t)]
qrace_statevector_get_probabilities.restype = ctypes.c_int32

qrace_statevector_measure = LIBRARY.qrace_statevector_measure
qrace_statevector_measure.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t, ctypes.POINTER(ctypes.c_uint64), ctypes.POINTER(ctypes.c_void_p)]
qrace_statevector_measure.restype = ctypes.c_int32

qrace_statevector_num_qubits = LIBRARY.qrace_statevector_num_qubits
qrace_statevector_num_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_statevector_num_qubits.restype = ctypes.c_int32

qrace_statevector_sample_counts = LIBRARY.qrace_statevector_sample_counts
qrace_statevector_sample_counts.argtypes = [ctypes.c_void_p, ctypes.c_uint64, ctypes.POINTER(ctypes.c_uint64), ctypes.POINTER(ctypes.c_void_p)]
qrace_statevector_sample_counts.restype = ctypes.c_int32

qrace_svg_options_free = LIBRARY.qrace_svg_options_free
qrace_svg_options_free.argtypes = [ctypes.c_void_p]
qrace_svg_options_free.restype = None

qrace_svg_options_new = LIBRARY.qrace_svg_options_new
qrace_svg_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_svg_options_new.restype = ctypes.c_int32

qrace_svg_options_set_fold = LIBRARY.qrace_svg_options_set_fold
qrace_svg_options_set_fold.argtypes = [ctypes.c_void_p, ctypes.c_int32]
qrace_svg_options_set_fold.restype = ctypes.c_int32

qrace_svg_options_set_scale = LIBRARY.qrace_svg_options_set_scale
qrace_svg_options_set_scale.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_svg_options_set_scale.restype = ctypes.c_int32

qrace_svg_options_set_theme = LIBRARY.qrace_svg_options_set_theme
qrace_svg_options_set_theme.argtypes = [ctypes.c_void_p, ctypes.c_int32]
qrace_svg_options_set_theme.restype = ctypes.c_int32

qrace_svg_options_set_width = LIBRARY.qrace_svg_options_set_width
qrace_svg_options_set_width.argtypes = [ctypes.c_void_p, ctypes.c_double]
qrace_svg_options_set_width.restype = ctypes.c_int32

qrace_target_copy = LIBRARY.qrace_target_copy
qrace_target_copy.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_target_copy.restype = ctypes.c_int32

qrace_target_free = LIBRARY.qrace_target_free
qrace_target_free.argtypes = [ctypes.c_void_p]
qrace_target_free.restype = None

qrace_target_from_device_config = LIBRARY.qrace_target_from_device_config
qrace_target_from_device_config.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_target_from_device_config.restype = ctypes.c_int32

qrace_target_get_coupling = LIBRARY.qrace_target_get_coupling
qrace_target_get_coupling.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(QraceCoupling)]
qrace_target_get_coupling.restype = ctypes.c_int32

qrace_target_get_coupling_count = LIBRARY.qrace_target_get_coupling_count
qrace_target_get_coupling_count.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
qrace_target_get_coupling_count.restype = ctypes.c_int32

qrace_target_get_qubits = LIBRARY.qrace_target_get_qubits
qrace_target_get_qubits.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.POINTER(ctypes.c_size_t)), ctypes.POINTER(ctypes.c_size_t)]
qrace_target_get_qubits.restype = ctypes.c_int32

qrace_target_new = LIBRARY.qrace_target_new
qrace_target_new.argtypes = [ctypes.c_size_t, ctypes.POINTER(QraceCoupling), ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p), ctypes.c_size_t, ctypes.POINTER(ctypes.c_void_p)]
qrace_target_new.restype = ctypes.c_int32

qrace_transpile = LIBRARY.qrace_transpile
qrace_transpile.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_void_p)]
qrace_transpile.restype = ctypes.c_int32

qrace_transpile_options_free = LIBRARY.qrace_transpile_options_free
qrace_transpile_options_free.argtypes = [ctypes.c_void_p]
qrace_transpile_options_free.restype = None

qrace_transpile_options_new = LIBRARY.qrace_transpile_options_new
qrace_transpile_options_new.argtypes = [ctypes.POINTER(ctypes.c_void_p)]
qrace_transpile_options_new.restype = ctypes.c_int32

qrace_transpile_options_set_initial_layout = LIBRARY.qrace_transpile_options_set_initial_layout
qrace_transpile_options_set_initial_layout.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t), ctypes.c_size_t]
qrace_transpile_options_set_initial_layout.restype = ctypes.c_int32

qrace_transpile_options_set_optimization_level = LIBRARY.qrace_transpile_options_set_optimization_level
qrace_transpile_options_set_optimization_level.argtypes = [ctypes.c_void_p, ctypes.c_uint8]
qrace_transpile_options_set_optimization_level.restype = ctypes.c_int32

qrace_transpile_options_set_should_reset_qubits = LIBRARY.qrace_transpile_options_set_should_reset_qubits
qrace_transpile_options_set_should_reset_qubits.argtypes = [ctypes.c_void_p, ctypes.c_bool]
qrace_transpile_options_set_should_reset_qubits.restype = ctypes.c_int32
