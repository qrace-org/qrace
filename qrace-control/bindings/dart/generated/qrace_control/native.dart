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
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

/// What the library has, as C sees it.
library;

import 'dart:ffi';

import 'runtime.dart' show library;

final class Acquisition extends Struct {
  external Pointer<Char> name;
  @Uint32()
  external int index_;
  external ScopePath scopePath0;
  external ScopePath scopePath1;
  external Pointer<Double> integrationPath0;
  @Size()
  external int integrationPath0Length;
  external Pointer<Double> integrationPath1;
  @Size()
  external int integrationPath1Length;
  external Pointer<Double> threshold;
  @Size()
  external int thresholdLength;
  external Pointer<Uint32> avgCnt;
  @Size()
  external int avgCntLength;
}

final class AcquisitionResult extends Struct {
  external Pointer<Char> label;
  @Int32()
  external int protocol;
  @Int32()
  external int binMode;
  @Uint32()
  external int repetitions;
  @Int32()
  external int kind;
  external Pointer<Double> values;
  external Pointer<Double> imaginary;
  @Size()
  external int length;
  external Pointer<Uint32> counts;
  external Pointer<Uint32> occurrences;
  @Size()
  external int distributionLength;
  external Pointer<Size> traceEnds;
  @Size()
  external int traceCount;
}

final class AcquisitionSpec extends Struct {
  external Pointer<Char> name;
  @Uint32()
  external int numBins;
  external Pointer<Uint32> index_;
}

final class ChannelMap extends Struct {
  external Pointer<Uint32> path0;
  @Size()
  external int path0Length;
  external Pointer<Uint32> path1;
  @Size()
  external int path1Length;
}

final class Complex extends Struct {
  @Double()
  external double re;
  @Double()
  external double im;
}

final class DeviceOverride extends Struct {
  external Pointer<Char> name;
  @Uint32()
  external int kind;
  @Double()
  external double number;
  external Pointer<Char> text;
  @Bool()
  external bool flag;
}

final class Identity extends Struct {
  external Pointer<Char> manufacturer;
  external Pointer<Char> model;
  external Pointer<Char> serial;
  external Pointer<Char> firmwareVersion;
  @Uint32()
  external int scpiMajor;
  @Uint32()
  external int scpiMinor;
}

final class Module extends Struct {
  @Uint32()
  external int slot;
  external Pointer<Char> model;
  @Bool()
  external bool isRf;
}

final class Output extends Struct {
  external Pointer<Char> name;
  @Int32()
  external int outputType;
  @Uint32()
  external int width;
  external Pointer<Size> shape;
  @Size()
  external int dimensionCount;
  @Size()
  external int length;
  external Pointer<Bool> bools;
  external Pointer<Int64> integers;
  external Pointer<Double> floats;
}

final class Placement extends Struct {
  external Pointer<Char> label;
  @Double()
  external double relTime;
  external Pointer<Char> refOp;
  @Uint32()
  external int refPt;
  @Uint32()
  external int refPtNew;
}

final class ScopePath extends Struct {
  external Pointer<Double> data;
  @Size()
  external int length;
  @Bool()
  external bool isOutOfRange;
  @Uint32()
  external int avgCnt;
}

final class SequencerStatus extends Struct {
  @Int32()
  external int status;
  @Int32()
  external int state;
  @Int32()
  external int exitCode;
  external Pointer<Pointer<Char>> infoFlags;
  @Size()
  external int infoFlagCount;
  external Pointer<Pointer<Char>> warnFlags;
  @Size()
  external int warnFlagCount;
  external Pointer<Pointer<Char>> errFlags;
  @Size()
  external int errFlagCount;
  external Pointer<Char> log;
}

final class SpiModule extends Struct {
  @Uint8()
  external int address;
  @Int32()
  external int moduleType;
}

final class SpiModules extends Struct {
  @Size()
  external int count;
  @Array(15)
  external Array<SpiModule> modules;
}

final class TimingConstraint extends Struct {
  @Double()
  external double relTime;
  external Pointer<Char> refSchedulable;
  @Uint32()
  external int refPt;
  @Uint32()
  external int refPtNew;
}

final class Waveform extends Struct {
  external Pointer<Char> name;
  external Pointer<Double> data;
  @Size()
  external int length;
  external Pointer<Uint32> index_;
}

final acquisitionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_acquisitions_free');

final acquisitionsGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Acquisition>),
  int Function(Pointer<Void>, int, Pointer<Acquisition>)
>('qrace_control_acquisitions_get');

final acquisitionsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_control_acquisitions_get_count');

final channelsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_channels_free');

final channelsGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<ChannelMap>),
  int Function(Pointer<Void>, Pointer<ChannelMap>)
>('qrace_control_channels_get');

final clusterInstructionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_cluster_instructions_free');

final clusterInstructionsRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_cluster_instructions_read');

final clusterInstructionsToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_cluster_instructions_to_json');

final compile = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Void>, Pointer<Void>, Uint32, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Void>, Pointer<Void>, int, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_compile');

final compileToDevice = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_compile_to_device');

final compiledInstructionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_compiled_instructions_free');

final compiledInstructionsGetCluster = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_compiled_instructions_get_cluster');

final compiledInstructionsGetGeneric = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Char>>, Pointer<Double>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Char>>, Pointer<Double>)
>('qrace_control_compiled_instructions_get_generic');

final compiledInstructionsGetGenericCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_control_compiled_instructions_get_generic_count');

final compiledInstructionsGetName = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Char>>)
>('qrace_control_compiled_instructions_get_name');

final compiledInstructionsGetNameCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_control_compiled_instructions_get_name_count');

final compiledInstructionsToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_compiled_instructions_to_json');

final computeOutputs = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Void>, Pointer<AcquisitionResult>, Size, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Void>, Pointer<AcquisitionResult>, int, int, Pointer<Pointer<Void>>)
>('qrace_control_compute_outputs');

final conversionOptionsAddBools = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Bool>, Size, Pointer<Size>, Size),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Bool>, int, Pointer<Size>, int)
>('qrace_control_conversion_options_add_bools');

final conversionOptionsAddFloats = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Double>, Size, Pointer<Size>, Size),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Double>, int, Pointer<Size>, int)
>('qrace_control_conversion_options_add_floats');

final conversionOptionsAddInclude = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Char>)
>('qrace_control_conversion_options_add_include');

final conversionOptionsAddIntegers = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Int64>, Size, Pointer<Size>, Size),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Int64>, int, Pointer<Size>, int)
>('qrace_control_conversion_options_add_integers');

final conversionOptionsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_conversion_options_free');

final conversionOptionsNew = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_control_conversion_options_new');

final conversionOptionsSetDevice = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_control_conversion_options_set_device');

final conversionOptionsSetLoopStrategy = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32),
  int Function(Pointer<Void>, int)
>('qrace_control_conversion_options_set_loop_strategy');

final conversionOptionsSetMaxOperations = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint64),
  int Function(Pointer<Void>, int)
>('qrace_control_conversion_options_set_max_operations');

final conversionOptionsSetTimeStep = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_control_conversion_options_set_time_step');

final convertToSchedule = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_convert_to_schedule');

final deviceConfigFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_device_config_free');

final deviceConfigRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_device_config_read');

final deviceConfigToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_device_config_to_json');

final freeString = library.lookupFunction<
  Void Function(Pointer<Char>),
  void Function(Pointer<Char>)
>('qrace_control_free_string');

final getVersion = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>),
  int Function(Pointer<Pointer<Char>>)
>('qrace_control_get_version');

final hardwareConfigFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_hardware_config_free');

final hardwareConfigRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_hardware_config_read');

final hardwareConfigToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_hardware_config_to_json');

final lastErrorColumn = library.lookupFunction<
  Uint32 Function(),
  int Function()
>('qrace_control_last_error_column');

final lastErrorDetail = library.lookupFunction<
  Pointer<Char> Function(),
  Pointer<Char> Function()
>('qrace_control_last_error_detail');

final lastErrorLine = library.lookupFunction<
  Uint32 Function(),
  int Function()
>('qrace_control_last_error_line');

final lastErrorMessage = library.lookupFunction<
  Pointer<Char> Function(),
  Pointer<Char> Function()
>('qrace_control_last_error_message');

final numbersFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_numbers_free');

final numbersGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Uint64>>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Pointer<Uint64>>, Pointer<Size>)
>('qrace_control_numbers_get');

final operationConditional = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>, Size, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>, int, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_conditional');

final operationConditionalReset = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Pointer<Bool>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, Pointer<Bool>, Pointer<Pointer<Void>>)
>('qrace_control_operation_conditional_reset');

final operationDragPulse = library.lookupFunction<
  Int32 Function(Double, Double, Double, Pointer<Char>, Pointer<Char>, Pointer<Double>, Double, Pointer<Pointer<Void>>),
  int Function(double, double, double, Pointer<Char>, Pointer<Char>, Pointer<Double>, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_drag_pulse');

final operationFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_operation_free');

final operationGate = library.lookupFunction<
  Int32 Function(Int32, Pointer<Pointer<Char>>, Size, Pointer<DeviceOverride>, Size, Pointer<Pointer<Void>>),
  int Function(int, Pointer<Pointer<Char>>, int, Pointer<DeviceOverride>, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_gate');

final operationGaussPulse = library.lookupFunction<
  Int32 Function(Double, Double, Pointer<Char>, Pointer<Char>, Pointer<Double>, Double, Pointer<Pointer<Void>>),
  int Function(double, double, Pointer<Char>, Pointer<Char>, Pointer<Double>, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_gauss_pulse');

final operationIdlePulse = library.lookupFunction<
  Int32 Function(Double, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Pointer<Void>>)
>('qrace_control_operation_idle_pulse');

final operationIqIntegration = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Pointer<Double>, Pointer<Char>, Pointer<Double>, Pointer<Double>, Size, Pointer<Bool>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, Pointer<Double>, Pointer<Char>, Pointer<Double>, Pointer<Double>, int, Pointer<Bool>, Pointer<Pointer<Void>>)
>('qrace_control_operation_iq_integration');

final operationLoop = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_loop');

final operationMarkerPulse = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Char>, Double, Double, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Char>, double, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_marker_pulse');

final operationMeasure = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>, Size, Pointer<Char>, Pointer<Char>, Pointer<Bool>, Pointer<Char>, Pointer<DeviceOverride>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Char>>, int, Pointer<Char>, Pointer<Char>, Pointer<Bool>, Pointer<Char>, Pointer<DeviceOverride>, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_measure');

final operationNumericalPulse = library.lookupFunction<
  Int32 Function(Pointer<Complex>, Pointer<Double>, Size, Pointer<Char>, Pointer<Char>, Pointer<Complex>, Uint32, Double, Pointer<Pointer<Void>>),
  int Function(Pointer<Complex>, Pointer<Double>, int, Pointer<Char>, Pointer<Char>, Pointer<Complex>, int, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_numerical_pulse');

final operationRampPulse = library.lookupFunction<
  Int32 Function(Double, Double, Pointer<Char>, Pointer<Char>, Double, Pointer<Pointer<Void>>),
  int Function(double, double, Pointer<Char>, Pointer<Char>, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_ramp_pulse');

final operationReadClockPhase = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_read_clock_phase');

final operationResetClockPhase = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_reset_clock_phase');

final operationRxy = library.lookupFunction<
  Int32 Function(Double, Double, Pointer<Char>, Pointer<DeviceOverride>, Size, Pointer<Pointer<Void>>),
  int Function(double, double, Pointer<Char>, Pointer<DeviceOverride>, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_rxy');

final operationRz = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<DeviceOverride>, Size, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<DeviceOverride>, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_rz');

final operationSchedule = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_operation_schedule');

final operationSetClockFrequency = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Double>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Double>, Pointer<Pointer<Void>>)
>('qrace_control_operation_set_clock_frequency');

final operationSetClockPhase = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_set_clock_phase');

final operationSetClockPhaseByReadings = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Pointer<Char>>, Pointer<Double>, Size, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Pointer<Char>>, Pointer<Double>, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_set_clock_phase_by_readings');

final operationShiftClockPhase = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_shift_clock_phase');

final operationShiftClockPhaseByReadings = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Pointer<Char>>, Pointer<Double>, Size, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Pointer<Char>>, Pointer<Double>, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_shift_clock_phase_by_readings');

final operationSoftSquarePulse = library.lookupFunction<
  Int32 Function(Double, Double, Pointer<Char>, Pointer<Char>, Double, Pointer<Pointer<Void>>),
  int Function(double, double, Pointer<Char>, Pointer<Char>, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_soft_square_pulse');

final operationSquarePulse = library.lookupFunction<
  Int32 Function(Complex, Double, Pointer<Char>, Pointer<Char>, Double, Pointer<Pointer<Void>>),
  int Function(Complex, double, Pointer<Char>, Pointer<Char>, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_square_pulse');

final operationStepped = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_stepped');

final operationStretchDelay = library.lookupFunction<
  Int32 Function(Double, Pointer<Pointer<Char>>, Pointer<Double>, Size, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Pointer<Char>>, Pointer<Double>, int, Pointer<Pointer<Void>>)
>('qrace_control_operation_stretch_delay');

final operationSynchronize = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Void>>),
  int Function(Pointer<Pointer<Void>>)
>('qrace_control_operation_synchronize');

final operationThresholdedIqIntegration = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Double, Pointer<Char>, Double, Double, Pointer<Bool>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, double, Pointer<Char>, double, double, Pointer<Bool>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_thresholded_iq_integration');

final operationThresholdedTriggerCount = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Double, Uint32, Uint32, Pointer<Char>, Pointer<Bool>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, double, int, int, Pointer<Char>, Pointer<Bool>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_thresholded_trigger_count');

final operationTimestamp = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_timestamp');

final operationTimetag = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Char>, Pointer<Char>, Pointer<Bool>, Uint32, Uint32, Pointer<Char>, Double, Double, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Char>, Pointer<Char>, Pointer<Bool>, int, int, Pointer<Char>, double, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_timetag');

final operationTimetagTrace = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Char>, Pointer<Char>, Uint32, Pointer<Char>, Double, Double, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Char>, Pointer<Char>, int, Pointer<Char>, double, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_timetag_trace');

final operationTrace = library.lookupFunction<
  Int32 Function(Double, Pointer<Char>, Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(double, Pointer<Char>, Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_trace');

final operationTriggerCount = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Double, Pointer<Char>, Pointer<Bool>, Double, Double, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, double, Pointer<Char>, Pointer<Bool>, double, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_trigger_count');

final operationTriggerCountDistribution = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Char>, Double, Pointer<Char>, Double, Double, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Char>, double, Pointer<Char>, double, double, Pointer<Pointer<Void>>)
>('qrace_control_operation_trigger_count_distribution');

final operationVoltageOffset = library.lookupFunction<
  Int32 Function(Double, Double, Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(double, double, Pointer<Char>, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_operation_voltage_offset');

final outputsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_outputs_free');

final outputsGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Output>),
  int Function(Pointer<Void>, int, Pointer<Output>)
>('qrace_control_outputs_get');

final outputsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_control_outputs_get_count');

final qasmInspect = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Char>, Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_qasm_inspect');

final qasmParse = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Pointer<Char>>),
  int Function(Pointer<Char>, Pointer<Pointer<Char>>)
>('qrace_control_qasm_parse');

final qbloxArm = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_control_qblox_arm');

final qbloxArmSequencer = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32),
  int Function(Pointer<Void>, int, int)
>('qrace_control_qblox_arm_sequencer');

final qbloxCheckErrorQueue = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_control_qblox_check_error_queue');

final qbloxClose = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_qblox_close');

final qbloxCompile = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_qblox_compile');

final qbloxConnect = library.lookupFunction<
  Int32 Function(Pointer<Char>, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_qblox_connect');

final qbloxDeleteAcquisitionData = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32),
  int Function(Pointer<Void>, int, int)
>('qrace_control_qblox_delete_acquisition_data');

final qbloxGetAcquisitionChannelMap = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Void>>)
>('qrace_control_qblox_get_acquisition_channel_map');

final qbloxGetAcquisitions = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Void>>)
>('qrace_control_qblox_get_acquisitions');

final qbloxGetChannelMap = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Void>>)
>('qrace_control_qblox_get_channel_map');

final qbloxGetIdentity = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Identity>),
  int Function(Pointer<Void>, Pointer<Identity>)
>('qrace_control_qblox_get_identity');

final qbloxGetIoChannelConfig = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Char>>)
>('qrace_control_qblox_get_io_channel_config');

final qbloxGetIoChannelScopeData = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Char>>)
>('qrace_control_qblox_get_io_channel_scope_data');

final qbloxGetModule = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<Module>),
  int Function(Pointer<Void>, int, Pointer<Module>)
>('qrace_control_qblox_get_module');

final qbloxGetModuleCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_control_qblox_get_module_count');

final qbloxGetModuleParameter = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Int32, Uint32, Pointer<Double>),
  int Function(Pointer<Void>, int, int, int, Pointer<Double>)
>('qrace_control_qblox_get_module_parameter');

final qbloxGetResults = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_qblox_get_results');

final qbloxGetRunControl = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_qblox_get_run_control');

final qbloxGetScopeConfig = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Char>>)
>('qrace_control_qblox_get_scope_config');

final qbloxGetSequencerConfig = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Char>>)
>('qrace_control_qblox_get_sequencer_config');

final qbloxGetSequencerStatus = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, int, Pointer<Pointer<Void>>)
>('qrace_control_qblox_get_sequencer_status');

final qbloxJoinBits = library.lookupFunction<
  Int32 Function(Pointer<AcquisitionResult>, Size, Pointer<Char>, Pointer<Pointer<Void>>),
  int Function(Pointer<AcquisitionResult>, int, Pointer<Char>, Pointer<Pointer<Void>>)
>('qrace_control_qblox_join_bits');

final qbloxPrepare = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_control_qblox_prepare');

final qbloxSetAcquisitionChannelMap = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<ChannelMap>),
  int Function(Pointer<Void>, int, int, Pointer<ChannelMap>)
>('qrace_control_qblox_set_acquisition_channel_map');

final qbloxSetChannelMap = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<ChannelMap>),
  int Function(Pointer<Void>, int, int, Pointer<ChannelMap>)
>('qrace_control_qblox_set_channel_map');

final qbloxSetModuleParameter = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Int32, Uint32, Double),
  int Function(Pointer<Void>, int, int, int, double)
>('qrace_control_qblox_set_module_parameter');

final qbloxSetReferenceSource = library.lookupFunction<
  Int32 Function(Pointer<Void>, Bool),
  int Function(Pointer<Void>, bool)
>('qrace_control_qblox_set_reference_source');

final qbloxStart = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>),
  int Function(Pointer<Void>, Pointer<Void>)
>('qrace_control_qblox_start');

final qbloxStartAllSequencers = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_control_qblox_start_all_sequencers');

final qbloxStartSequencer = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32),
  int Function(Pointer<Void>, int, int)
>('qrace_control_qblox_start_sequencer');

final qbloxStopAllSequencers = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_control_qblox_stop_all_sequencers');

final qbloxStopSequencer = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32),
  int Function(Pointer<Void>, int, int)
>('qrace_control_qblox_stop_sequencer');

final qbloxStoreScopeAcquisition = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Char>),
  int Function(Pointer<Void>, int, int, Pointer<Char>)
>('qrace_control_qblox_store_scope_acquisition');

final qbloxUpdateIoChannelConfig = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Char>),
  int Function(Pointer<Void>, int, int, Pointer<Char>)
>('qrace_control_qblox_update_io_channel_config');

final qbloxUpdateScopeConfig = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Pointer<Char>),
  int Function(Pointer<Void>, int, Pointer<Char>)
>('qrace_control_qblox_update_scope_config');

final qbloxUpdateSequencerConfig = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Char>),
  int Function(Pointer<Void>, int, int, Pointer<Char>)
>('qrace_control_qblox_update_sequencer_config');

final qbloxUploadSequence = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Pointer<Void>),
  int Function(Pointer<Void>, int, int, Pointer<Void>)
>('qrace_control_qblox_upload_sequence');

final qbloxWaitDone = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Uint32),
  int Function(Pointer<Void>, Pointer<Void>, int)
>('qrace_control_qblox_wait_done');

final qbloxWaitForSequencer = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Uint32, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, int, int, Pointer<Pointer<Void>>)
>('qrace_control_qblox_wait_for_sequencer');

final rampControlFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_ramp_control_free');

final rampControlIsRamping = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Bool>),
  int Function(Pointer<Void>, Pointer<Bool>)
>('qrace_control_ramp_control_is_ramping');

final rampControlStop = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_control_ramp_control_stop');

final resultsFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_results_free');

final resultsGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Size, Pointer<AcquisitionResult>),
  int Function(Pointer<Void>, int, Pointer<AcquisitionResult>)
>('qrace_control_results_get');

final resultsGetCount = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Size>),
  int Function(Pointer<Void>, Pointer<Size>)
>('qrace_control_results_get_count');

final runControlFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_run_control_free');

final runControlStop = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_control_run_control_stop');

final scheduleBuilderAdd = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Placement>, Pointer<TimingConstraint>, Size),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Placement>, Pointer<TimingConstraint>, int)
>('qrace_control_schedule_builder_add');

final scheduleBuilderBuild = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_schedule_builder_build');

final scheduleBuilderFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_schedule_builder_free');

final scheduleBuilderNew = library.lookupFunction<
  Int32 Function(Pointer<Char>, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_schedule_builder_new');

final scheduleBuilderSetClock = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Double),
  int Function(Pointer<Void>, Pointer<Char>, double)
>('qrace_control_schedule_builder_set_clock');

final scheduleBuilderSetDuration = library.lookupFunction<
  Int32 Function(Pointer<Void>, Double),
  int Function(Pointer<Void>, double)
>('qrace_control_schedule_builder_set_duration');

final scheduleFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_schedule_free');

final scheduleRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_schedule_read');

final scheduleToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_schedule_to_json');

final scheduleWithRepetitions = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, int, Pointer<Pointer<Void>>)
>('qrace_control_schedule_with_repetitions');

final sequenceFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_sequence_free');

final sequenceNew = library.lookupFunction<
  Int32 Function(Pointer<Char>, Pointer<Waveform>, Size, Pointer<Waveform>, Size, Pointer<AcquisitionSpec>, Size, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, Pointer<Waveform>, int, Pointer<Waveform>, int, Pointer<AcquisitionSpec>, int, Pointer<Pointer<Void>>)
>('qrace_control_sequence_new');

final sequenceRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_sequence_read');

final sequencerReportFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_sequencer_report_free');

final sequencerReportGet = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<SequencerStatus>),
  int Function(Pointer<Void>, Pointer<SequencerStatus>)
>('qrace_control_sequencer_report_get');

final spiRackAddCouplers = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>),
  int Function(Pointer<Void>, Pointer<Char>)
>('qrace_control_spi_rack_add_couplers');

final spiRackAddSpiModule = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Int32),
  int Function(Pointer<Void>, int, int)
>('qrace_control_spi_rack_add_spi_module');

final spiRackClearRamp = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8),
  int Function(Pointer<Void>, int, int)
>('qrace_control_spi_rack_clear_ramp');

final spiRackClose = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_spi_rack_close');

final spiRackConnect = library.lookupFunction<
  Int32 Function(Pointer<Char>, Uint32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_spi_rack_connect');

final spiRackGetBatteryVoltages = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Double>, Pointer<Double>),
  int Function(Pointer<Void>, Pointer<Double>, Pointer<Double>)
>('qrace_control_spi_rack_get_battery_voltages');

final spiRackGetCouplerCurrent = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Pointer<Double>),
  int Function(Pointer<Void>, Pointer<Char>, Pointer<Double>)
>('qrace_control_spi_rack_get_coupler_current');

final spiRackGetCurrent = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Pointer<Double>),
  int Function(Pointer<Void>, int, int, Pointer<Double>)
>('qrace_control_spi_rack_get_current');

final spiRackGetFirmwareVersion = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_spi_rack_get_firmware_version');

final spiRackGetModules = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<SpiModules>),
  int Function(Pointer<Void>, Pointer<SpiModules>)
>('qrace_control_spi_rack_get_modules');

final spiRackGetRamp = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Pointer<Double>, Pointer<Double>),
  int Function(Pointer<Void>, int, int, Pointer<Double>, Pointer<Double>)
>('qrace_control_spi_rack_get_ramp');

final spiRackGetRampControl = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Pointer<Void>>)
>('qrace_control_spi_rack_get_ramp_control');

final spiRackGetSpan = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Pointer<Int32>),
  int Function(Pointer<Void>, int, int, Pointer<Int32>)
>('qrace_control_spi_rack_get_span');

final spiRackGetStepsize = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Pointer<Double>),
  int Function(Pointer<Void>, int, int, Pointer<Double>)
>('qrace_control_spi_rack_get_stepsize');

final spiRackGetTemperature = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Double>),
  int Function(Pointer<Void>, Pointer<Double>)
>('qrace_control_spi_rack_get_temperature');

final spiRackGetVoltage = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Pointer<Double>),
  int Function(Pointer<Void>, int, int, Pointer<Double>)
>('qrace_control_spi_rack_get_voltage');

final spiRackSetCouplerCurrent = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Char>, Double),
  int Function(Pointer<Void>, Pointer<Char>, double)
>('qrace_control_spi_rack_set_coupler_current');

final spiRackSetCurrent = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Double),
  int Function(Pointer<Void>, int, int, double)
>('qrace_control_spi_rack_set_current');

final spiRackSetDacsZero = library.lookupFunction<
  Int32 Function(Pointer<Void>),
  int Function(Pointer<Void>)
>('qrace_control_spi_rack_set_dacs_zero');

final spiRackSetRamp = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Double, Double),
  int Function(Pointer<Void>, int, int, double, double)
>('qrace_control_spi_rack_set_ramp');

final spiRackSetSpan = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Int32),
  int Function(Pointer<Void>, int, int, int)
>('qrace_control_spi_rack_set_span');

final spiRackSetVoltage = library.lookupFunction<
  Int32 Function(Pointer<Void>, Uint8, Uint8, Double),
  int Function(Pointer<Void>, int, int, double)
>('qrace_control_spi_rack_set_voltage');

final timedScheduleFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_control_timed_schedule_free');

final timedScheduleRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_control_timed_schedule_read');

final timedScheduleToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_control_timed_schedule_to_json');

