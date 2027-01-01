// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

/// What the library has, as C sees it.
library;

import 'dart:ffi';

import 'runtime.dart' show library;

final class BackendInfo extends Struct {
  external Pointer<Char> name;
  external Pointer<Char> version_;
  external Pointer<Char> description;
  @Size()
  external int numQubits;
  @Bool()
  external bool isOnline;
  @Bool()
  external bool isSimulator;
}

final class Booking extends Struct {
  external Pointer<Char> id;
  external Pointer<Char> userId;
  @Double()
  external double startsAt;
  @Double()
  external double endsAt;
}

final class BookingRules extends Struct {
  @Double()
  external double minLength;
  @Double()
  external double maxLength;
  @Uint64()
  external int maxPerDay;
  @Double()
  external double maxIdleTime;
  @Uint64()
  external int maxDaysAhead;
}

final class Complex extends Struct {
  @Double()
  external double re;
  @Double()
  external double im;
}

final class Count extends Struct {
  external Pointer<Char> key;
  @Uint64()
  external int count;
}

final class Coupling extends Struct {
  @Size()
  external int qubit1;
  @Size()
  external int qubit2;
}

final class JobDataInfo extends Struct {
  external Pointer<Char> jobId;
  @Int32()
  external int measLevel;
  @Int32()
  external int measReturn;
  @Uint64()
  external int shots;
  @Size()
  external int measurementCount;
}

final class Measurement extends Struct {
  @Size()
  external int circuit;
  @Int64()
  external int qubit;
  @Size()
  external int clbit;
  @Double()
  external double frequency;
  @Double()
  external double start;
}

final class PauliTerm extends Struct {
  external Pointer<Char> label;
  @Double()
  external double coefficient;
}

final class Project extends Struct {
  external Pointer<Char> id;
  external Pointer<Char> name;
  external Pointer<Char> description;
  @Bool()
  external bool isPersonal;
  @Bool()
  external bool isActive;
  @Bool()
  external bool isPulseAllowed;
  @Double()
  external double qpuSeconds;
}

final class Register extends Struct {
  external Pointer<Char> name;
  @Size()
  external int size;
  @Bool()
  external bool isIndexed;
}

final class Request extends Struct {
  external Pointer<Char> id;
  external Pointer<Char> kind;
  external Pointer<Char> projectName;
  @Double()
  external double qpuSeconds;
  external Pointer<Char> reason;
  @Int32()
  external int status;
  external Pointer<Char> answer;
  @Double()
  external double grantedQpuSeconds;
  @Double()
  external double createdAt;
}

final adder = library.lookupFunction<
  Int32 Function(Size, Pointer<Pointer<Void>>),
  int Function(int, Pointer<Pointer<Void>>)
>('qrace_adder');

final backendCancelBooking = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Char>)
>('qrace_backend_cancel_booking');

final backendChangeBooking = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Double, Double),
  int Function(Pointer<Void>, Pointer<Char>, double, double)
>('qrace_backend_change_booking');

final backendCreateBooking = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double, Double, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, double, double, Pointer<Pointer<Char>>)
>('qrace_backend_create_booking');

final backendFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_backend_free');

final backendGetBookingRules = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<BookingRules>),
  int Function(Pointer<Void>, Pointer<BookingRules>)
>('qrace_backend_get_booking_rules');

final backendGetBookings = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_backend_get_bookings');

final backendGetInfo = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<BackendInfo>),
  int Function(Pointer<Void>, Pointer<BackendInfo>)
>('qrace_backend_get_info');

final backendGetMyBookings = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_backend_get_my_bookings');

final backendGetTarget = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_backend_get_target');

final backendRun = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_backend_run');

final backendsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_backends_free');

final backendsGetBackend = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_backends_get_backend');

final backendsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_backends_get_count');

final bookingsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_bookings_free');

final bookingsGetBooking = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Booking>),
  int Function(Pointer<Void>, int, Pointer<Booking>)
>('qrace_bookings_get_booking');

final bookingsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_bookings_get_count');

final circuitsAdd = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_circuits_add');

final circuitsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_circuits_free');

final circuitsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_circuits_new');

final convertQasm2 = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Char>>),
  int Function(Pointer<Char>, Pointer<Pointer<Char>>)
>('qrace_convert_qasm2');

final countsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_counts_free');

final countsFromList = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>, Size, Pointer<Uint64>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Char>>, int, Pointer<Uint64>, int, Pointer<Pointer<Void>>)
>('qrace_counts_from_list');

final countsGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Count>),
  int Function(Pointer<Void>, int, Pointer<Count>)
>('qrace_counts_get');

final countsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_counts_get_count');

final draw = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_draw');

final drawHistogramOfRunsSvg = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_draw_histogram_of_runs_svg');

final drawHistogramSvg = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_draw_histogram_svg');

final drawLatex = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_draw_latex');

final drawOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_draw_options_free');

final drawOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_draw_options_new');

final drawOptionsSetFold = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32),
  int Function(Pointer<Void>, int)
>('qrace_draw_options_set_fold');

final drawSvg = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_draw_svg');

final efficientSu2 = library.lookupFunction<
  Int32 Function(Size, Int32, Size, Pointer<Pointer<Void>>),
  int Function(int, int, int, Pointer<Pointer<Void>>)
>('qrace_efficient_su2');

final estimateExpectationValue = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Void>, Pointer<Double>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Void>, Pointer<Double>)
>('qrace_estimate_expectation_value');

final fittedCircuitFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_fitted_circuit_free');

final fittedCircuitGetCircuit = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_fitted_circuit_get_circuit');

final fittedCircuitGetFinalLayout = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Size>>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Pointer<Size>>, Pointer<Size>)
>('qrace_fitted_circuit_get_final_layout');

final fittedCircuitGetInitialLayout = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Size>>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Pointer<Size>>, Pointer<Size>)
>('qrace_fitted_circuit_get_initial_layout');

final formatQasm = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Char>>),
  int Function(Pointer<Char>, Pointer<Pointer<Char>>)
>('qrace_format_qasm');

final freeString = library.lookupFunction<
  Void Function(Pointer<Char>),
  void Function(Pointer<Char>)
>('qrace_free_string');

final getCountsOfShots = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_get_counts_of_shots');

final getExpectationValue = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Double>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Double>)
>('qrace_get_expectation_value');

final getExpectationValueOfCounts = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Double>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Double>)
>('qrace_get_expectation_value_of_counts');

final getGradient = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>, Size, Pointer<Double>, Size, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>, int, Pointer<Double>, int, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_get_gradient');

final getStatevector = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_get_statevector');

final getVersion = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>),
  int Function(Pointer<Pointer<Char>>)
>('qrace_get_version');

final gradientFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_gradient_free');

final gradientGetValues = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Double>>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Pointer<Double>>, Pointer<Size>)
>('qrace_gradient_get_values');

final groverOperator = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_grover_operator');

final groverOracle = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Char>>, int, Pointer<Pointer<Void>>)
>('qrace_grover_oracle');

final histogramOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_histogram_options_free');

final histogramOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_histogram_options_new');

final histogramOptionsSetScale = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_histogram_options_set_scale');

final histogramOptionsSetShouldShowProbabilities = library.lookupFunction<
  Int32 Function(Pointer<Void>, Bool),
  int Function(Pointer<Void>, bool)
>('qrace_histogram_options_set_should_show_probabilities');

final histogramOptionsSetTheme = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32),
  int Function(Pointer<Void>, int)
>('qrace_histogram_options_set_theme');

final histogramRunsAdd = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Void>)
>('qrace_histogram_runs_add');

final histogramRunsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_histogram_runs_free');

final histogramRunsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_histogram_runs_new');

final instructionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_instructions_free');

final instructionsGetClbits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Size>>, Pointer<Size>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Size>>, Pointer<Size>)
>('qrace_instructions_get_clbits');

final instructionsGetConditionClbits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Size>>, Pointer<Size>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Size>>, Pointer<Size>)
>('qrace_instructions_get_condition_clbits');

final instructionsGetConditionValues = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Uint64>>, Pointer<Size>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Uint64>>, Pointer<Size>)
>('qrace_instructions_get_condition_values');

final instructionsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_instructions_get_count');

final instructionsGetElseBlock = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_instructions_get_else_block');

final instructionsGetIfBlock = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_instructions_get_if_block');

final instructionsGetName = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Char>>)
>('qrace_instructions_get_name');

final instructionsGetParams = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Double>>, Pointer<Size>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Double>>, Pointer<Size>)
>('qrace_instructions_get_params');

final instructionsGetQubits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Size>>, Pointer<Size>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Size>>, Pointer<Size>)
>('qrace_instructions_get_qubits');

final jobCancel = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_job_cancel');

final jobDataFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_job_data_free');

final jobDataGetInfo = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<JobDataInfo>),
  int Function(Pointer<Void>, Pointer<JobDataInfo>)
>('qrace_job_data_get_info');

final jobDataGetMeasurement = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Measurement>),
  int Function(Pointer<Void>, int, Pointer<Measurement>)
>('qrace_job_data_get_measurement');

final jobDataGetPoints = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Complex>>, Pointer<Size>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Complex>>, Pointer<Size>)
>('qrace_job_data_get_points');

final jobDataRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_job_data_read');

final jobFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_job_free');

final jobGetData = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_job_get_data');

final jobGetId = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_job_get_id');

final jobGetResult = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_job_get_result');

final jobGetStatus = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Int32>),
  int Function(Pointer<Void>, Pointer<Int32>)
>('qrace_job_get_status');

final jobResultFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_job_result_free');

final jobResultGetCircuitCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_job_result_get_circuit_count');

final jobResultGetCounts = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_job_result_get_counts');

final jobResultGetMeasLevel = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Int32>),
  int Function(Pointer<Void>, Pointer<Int32>)
>('qrace_job_result_get_meas_level');

final jobResultGetMeasuredBitCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Size>),
  int Function(Pointer<Void>, int, Pointer<Size>)
>('qrace_job_result_get_measured_bit_count');

final jobResultGetMemory = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Char>>)
>('qrace_job_result_get_memory');

final jobResultGetPoints = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Size, Pointer<Pointer<Complex>>, Pointer<Size>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Complex>>, Pointer<Size>)
>('qrace_job_result_get_points');

final jobResultGetShots = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Uint64>),
  int Function(Pointer<Void>, Pointer<Uint64>)
>('qrace_job_result_get_shots');

final jobSaveData = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Char>)
>('qrace_job_save_data');

final jobWait = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double, Pointer<Int32>),
  int Function(Pointer<Void>, double, Pointer<Int32>)
>('qrace_job_wait');

final lastErrorColumn = library.lookupFunction<
  Uint32 Function(),
  int Function()
>('qrace_last_error_column');

final lastErrorLine = library.lookupFunction<
  Uint32 Function(),
  int Function()
>('qrace_last_error_line');

final lastErrorMessage = library.lookupFunction<
  Pointer<Char> Function(),
  Pointer<Char> Function()
>('qrace_last_error_message');

final latexOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_latex_options_free');

final latexOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_latex_options_new');

final latexOptionsSetFold = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32),
  int Function(Pointer<Void>, int)
>('qrace_latex_options_set_fold');

final measuredBitsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_measured_bits_free');

final measuredBitsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_measured_bits_new');

final measuredBitsSet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Double>, Size),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Double>, int)
>('qrace_measured_bits_set');

final measuredStateFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_measured_state_free');

final measuredStateGetStatevector = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_measured_state_get_statevector');

final measuredStateGetValue = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_measured_state_get_value');

final multiplier = library.lookupFunction<
  Int32 Function(Size, Pointer<Pointer<Void>>),
  int Function(int, Pointer<Pointer<Void>>)
>('qrace_multiplier');

final noiseModelAddLocal = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Size>, Size, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Size>, int, Pointer<Void>)
>('qrace_noise_model_add_local');

final noiseModelFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_noise_model_free');

final noiseModelNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_noise_model_new');

final noiseModelSetBitFlip = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_noise_model_set_bit_flip');

final noiseModelSetDepolarizing = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_noise_model_set_depolarizing');

final noiseModelSetDepolarizingPair = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_noise_model_set_depolarizing_pair');

final noiseModelSetDepolarizingTwoQubit = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_noise_model_set_depolarizing_two_qubit');

final noiseModelSetPhaseFlip = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_noise_model_set_phase_flip');

final noiseModelSetReadout0As1 = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_noise_model_set_readout_0_as_1');

final noiseModelSetReadout1As0 = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_noise_model_set_readout_1_as_0');

final noiseModelSetRelaxation = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double, Double, Double),
  int Function(Pointer<Void>, double, double, double)
>('qrace_noise_model_set_relaxation');

final optimalNumIterations = library.lookupFunction<
  Int32 Function(Uint64, Size, Pointer<Uint32>),
  int Function(int, int, Pointer<Uint32>)
>('qrace_optimal_num_iterations');

final phaseEstimation = library.lookupFunction<
  Int32 Function(Size, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(int, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_phase_estimation');

final prepareState = library.lookupFunction<
  Int32 Function(Pointer<Complex>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Complex>, int, Pointer<Pointer<Void>>)
>('qrace_prepare_state');

final projectsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_projects_free');

final projectsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_projects_get_count');

final projectsGetProject = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Project>),
  int Function(Pointer<Void>, int, Pointer<Project>)
>('qrace_projects_get_project');

final providerCreateTimeRequest = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Double, Pointer<Char>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Char>, double, Pointer<Char>, Pointer<Pointer<Char>>)
>('qrace_provider_create_time_request');

final providerFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_provider_free');

final providerGetBackend = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_provider_get_backend');

final providerGetBackends = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_provider_get_backends');

final providerGetForUser = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_provider_get_for_user');

final providerGetJob = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_provider_get_job');

final providerGetProjects = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_provider_get_projects');

final providerGetRequests = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_provider_get_requests');

final providerNew = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_provider_new');

final providerNewWithKey = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_provider_new_with_key');

final qaoaAnsatz = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_qaoa_ansatz');

final qft = library.lookupFunction<
  Int32 Function(Size, Pointer<Pointer<Void>>),
  int Function(int, Pointer<Pointer<Void>>)
>('qrace_qft');

final quantumCircuitAddClassicalRegister = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Char>),
  int Function(Pointer<Void>, int, Pointer<Char>)
>('qrace_quantum_circuit_add_classical_register');

final quantumCircuitAddQuantumRegister = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Char>),
  int Function(Pointer<Void>, int, Pointer<Char>)
>('qrace_quantum_circuit_add_quantum_register');

final quantumCircuitAppend = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Double>, Size, Pointer<Size>, Size),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Double>, int, Pointer<Size>, int)
>('qrace_quantum_circuit_append');

final quantumCircuitAppendExpressions = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Char>>, Size, Pointer<Size>, Size),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Char>>, int, Pointer<Size>, int)
>('qrace_quantum_circuit_append_expressions');

final quantumCircuitAssignParameters = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>, Size, Pointer<Double>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>, int, Pointer<Double>, int, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_assign_parameters');

final quantumCircuitBarrier = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>, Size),
  int Function(Pointer<Void>, Pointer<Size>, int)
>('qrace_quantum_circuit_barrier');

final quantumCircuitCompose = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Size>, Size, Pointer<Size>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Size>, int, Pointer<Size>, int, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_compose');

final quantumCircuitControl = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_control');

final quantumCircuitCopy = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_copy');

final quantumCircuitCountOps = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_count_ops');

final quantumCircuitDelay = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double, Pointer<Size>, Size, Pointer<Char>),
  int Function(Pointer<Void>, double, Pointer<Size>, int, Pointer<Char>)
>('qrace_quantum_circuit_delay');

final quantumCircuitDepth = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_quantum_circuit_depth');

final quantumCircuitFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_quantum_circuit_free');

final quantumCircuitFromQasm = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_from_qasm');

final quantumCircuitFromQasmFile = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_from_qasm_file');

final quantumCircuitGetCreg = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Register>),
  int Function(Pointer<Void>, int, Pointer<Register>)
>('qrace_quantum_circuit_get_creg');

final quantumCircuitGetCregCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_quantum_circuit_get_creg_count');

final quantumCircuitGetInstructions = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_get_instructions');

final quantumCircuitGetParameter = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Char>>)
>('qrace_quantum_circuit_get_parameter');

final quantumCircuitGetParameterCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_quantum_circuit_get_parameter_count');

final quantumCircuitGetQreg = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Register>),
  int Function(Pointer<Void>, int, Pointer<Register>)
>('qrace_quantum_circuit_get_qreg');

final quantumCircuitGetQregCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_quantum_circuit_get_qreg_count');

final quantumCircuitInverse = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_inverse');

final quantumCircuitMeasure = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Size),
  int Function(Pointer<Void>, int, int)
>('qrace_quantum_circuit_measure');

final quantumCircuitMeasureAll = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_quantum_circuit_measure_all');

final quantumCircuitNew = library.lookupFunction<
  Int32 Function(Size, Size, Pointer<Pointer<Void>>),
  int Function(int, int, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_new');

final quantumCircuitNumClbits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_quantum_circuit_num_clbits');

final quantumCircuitNumQubits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_quantum_circuit_num_qubits');

final quantumCircuitPower = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_quantum_circuit_power');

final quantumCircuitReset = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size),
  int Function(Pointer<Void>, int)
>('qrace_quantum_circuit_reset');

final quantumCircuitSize = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_quantum_circuit_size');

final quantumCircuitToQasm = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_quantum_circuit_to_qasm');

final realAmplitudes = library.lookupFunction<
  Int32 Function(Size, Int32, Size, Pointer<Pointer<Void>>),
  int Function(int, int, int, Pointer<Pointer<Void>>)
>('qrace_real_amplitudes');

final requestsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_requests_free');

final requestsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_requests_get_count');

final requestsGetRequest = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Request>),
  int Function(Pointer<Void>, int, Pointer<Request>)
>('qrace_requests_get_request');

final runOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_run_options_free');

final runOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_run_options_new');

final runOptionsSetMeasLevel = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32),
  int Function(Pointer<Void>, int)
>('qrace_run_options_set_meas_level');

final runOptionsSetMeasReturn = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32),
  int Function(Pointer<Void>, int)
>('qrace_run_options_set_meas_return');

final runOptionsSetProjectId = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Char>)
>('qrace_run_options_set_project_id');

final runOptionsSetShots = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint64),
  int Function(Pointer<Void>, int)
>('qrace_run_options_set_shots');

final simulate = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_simulate');

final simulationOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_simulation_options_free');

final simulationOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_simulation_options_new');

final simulationOptionsSetMaxQubits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size),
  int Function(Pointer<Void>, int)
>('qrace_simulation_options_set_max_qubits');

final simulationOptionsSetNoise = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_simulation_options_set_noise');

final simulationOptionsSetSeed = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint64),
  int Function(Pointer<Void>, int)
>('qrace_simulation_options_set_seed');

final simulationOptionsSetShots = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint64),
  int Function(Pointer<Void>, int)
>('qrace_simulation_options_set_shots');

final simulationResultFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_simulation_result_free');

final simulationResultGetCounts = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_simulation_result_get_counts');

final simulationResultGetSeed = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Uint64>),
  int Function(Pointer<Void>, Pointer<Uint64>)
>('qrace_simulation_result_get_seed');

final simulationResultGetShots = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Uint64>),
  int Function(Pointer<Void>, Pointer<Uint64>)
>('qrace_simulation_result_get_shots');

final sparsePauliOpCopy = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_sparse_pauli_op_copy');

final sparsePauliOpFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_sparse_pauli_op_free');

final sparsePauliOpFromList = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>, Size, Pointer<Double>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Char>>, int, Pointer<Double>, int, Pointer<Pointer<Void>>)
>('qrace_sparse_pauli_op_from_list');

final sparsePauliOpGetTerm = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<PauliTerm>),
  int Function(Pointer<Void>, int, Pointer<PauliTerm>)
>('qrace_sparse_pauli_op_get_term');

final sparsePauliOpGetTermCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_sparse_pauli_op_get_term_count');

final sparsePauliOpNumQubits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_sparse_pauli_op_num_qubits');

final statevectorEvolve = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_statevector_evolve');

final statevectorExpectationValue = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Double>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Double>)
>('qrace_statevector_expectation_value');

final statevectorFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_statevector_free');

final statevectorFromLabel = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_statevector_from_label');

final statevectorGetAmplitude = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Complex>),
  int Function(Pointer<Void>, int, Pointer<Complex>)
>('qrace_statevector_get_amplitude');

final statevectorGetAmplitudes = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Complex>>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Pointer<Complex>>, Pointer<Size>)
>('qrace_statevector_get_amplitudes');

final statevectorGetMemorySize = library.lookupFunction<
  Size Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_statevector_get_memory_size');

final statevectorGetProbabilities = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Double>>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Pointer<Double>>, Pointer<Size>)
>('qrace_statevector_get_probabilities');

final statevectorMeasure = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>, Size, Pointer<Uint64>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Size>, int, Pointer<Uint64>, Pointer<Pointer<Void>>)
>('qrace_statevector_measure');

final statevectorNumQubits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_statevector_num_qubits');

final statevectorSampleCounts = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint64, Pointer<Uint64>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Uint64>, Pointer<Pointer<Void>>)
>('qrace_statevector_sample_counts');

final svgOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_svg_options_free');

final svgOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_svg_options_new');

final svgOptionsSetFold = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32),
  int Function(Pointer<Void>, int)
>('qrace_svg_options_set_fold');

final svgOptionsSetScale = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_svg_options_set_scale');

final svgOptionsSetTheme = library.lookupFunction<
  Int32 Function(Pointer<Void>, Int32),
  int Function(Pointer<Void>, int)
>('qrace_svg_options_set_theme');

final svgOptionsSetWidth = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_svg_options_set_width');

final targetCopy = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_target_copy');

final targetFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_target_free');

final targetFromDeviceConfig = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_target_from_device_config');

final targetGetCoupling = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Coupling>),
  int Function(Pointer<Void>, int, Pointer<Coupling>)
>('qrace_target_get_coupling');

final targetGetCouplingCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_target_get_coupling_count');

final targetGetQubits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Size>>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Pointer<Size>>, Pointer<Size>)
>('qrace_target_get_qubits');

final targetNew = library.lookupFunction<
  Int32 Function(Size, Pointer<Coupling>, Size, Pointer<Pointer<Char>>, Size, Pointer<Pointer<Void>>),
  int Function(int, Pointer<Coupling>, int, Pointer<Pointer<Char>>, int, Pointer<Pointer<Void>>)
>('qrace_target_new');

final transpile = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_transpile');

final transpileOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_transpile_options_free');

final transpileOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_transpile_options_new');

final transpileOptionsSetInitialLayout = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>, Size),
  int Function(Pointer<Void>, Pointer<Size>, int)
>('qrace_transpile_options_set_initial_layout');

final transpileOptionsSetOptimizationLevel = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8),
  int Function(Pointer<Void>, int)
>('qrace_transpile_options_set_optimization_level');

final transpileOptionsSetShouldResetQubits = library.lookupFunction<
  Int32 Function(Pointer<Void>, Bool),
  int Function(Pointer<Void>, bool)
>('qrace_transpile_options_set_should_reset_qubits');

