// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Generated from the abi.json of rfqontrol by rfqontrol-bindgen. Do not edit.

package rfqontrol.generated;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_BOOLEAN;
import static java.lang.foreign.ValueLayout.JAVA_BYTE;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;
import static java.lang.foreign.ValueLayout.JAVA_SHORT;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;

/** The functions of the library, as C declares them. */
@SuppressWarnings("restricted")
final class Native {
    private static final Linker LINKER = Linker.nativeLinker();

    /**
     * The library: the file the system property `rfqontrol.library` names, or else the one of the
     * library's name that the system finds.
     */
    private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(
        System.getProperty("rfqontrol.library", System.mapLibraryName("rfqontrol_ffi")), Arena.global());

    private Native() {
    }

    private static MethodHandle find(String name, FunctionDescriptor descriptor) {
        return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
    }

    private static final MethodHandle rfq_acquisitions_free_handle = find("rfq_acquisitions_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_acquisitions_free(MemorySegment acquisitions) {
        try {
            rfq_acquisitions_free_handle.invokeExact(acquisitions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_acquisitions_get_handle = find("rfq_acquisitions_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_acquisitions_get(MemorySegment acquisitions, long index, MemorySegment acquisition) {
        try {
            return (int) rfq_acquisitions_get_handle.invokeExact(acquisitions, index, acquisition);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_acquisitions_get_count_handle = find("rfq_acquisitions_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_acquisitions_get_count(MemorySegment acquisitions, MemorySegment count) {
        try {
            return (int) rfq_acquisitions_get_count_handle.invokeExact(acquisitions, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_channels_free_handle = find("rfq_channels_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_channels_free(MemorySegment channels) {
        try {
            rfq_channels_free_handle.invokeExact(channels);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_channels_get_handle = find("rfq_channels_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_channels_get(MemorySegment channels, MemorySegment map) {
        try {
            return (int) rfq_channels_get_handle.invokeExact(channels, map);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_cluster_instructions_free_handle = find("rfq_cluster_instructions_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_cluster_instructions_free(MemorySegment instructions) {
        try {
            rfq_cluster_instructions_free_handle.invokeExact(instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_cluster_instructions_read_handle = find("rfq_cluster_instructions_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_cluster_instructions_read(MemorySegment text, int format, MemorySegment instructions) {
        try {
            return (int) rfq_cluster_instructions_read_handle.invokeExact(text, format, instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_cluster_instructions_to_json_handle = find("rfq_cluster_instructions_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_cluster_instructions_to_json(MemorySegment instructions, MemorySegment json) {
        try {
            return (int) rfq_cluster_instructions_to_json_handle.invokeExact(instructions, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compile_handle = find("rfq_compile", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_compile(MemorySegment qasm, MemorySegment device, MemorySegment hardware, int repetitions, MemorySegment options, MemorySegment compiled) {
        try {
            return (int) rfq_compile_handle.invokeExact(qasm, device, hardware, repetitions, options, compiled);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compile_to_device_handle = find("rfq_compile_to_device", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_compile_to_device(MemorySegment schedule, MemorySegment device, MemorySegment timed) {
        try {
            return (int) rfq_compile_to_device_handle.invokeExact(schedule, device, timed);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compiled_instructions_free_handle = find("rfq_compiled_instructions_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_compiled_instructions_free(MemorySegment compiled) {
        try {
            rfq_compiled_instructions_free_handle.invokeExact(compiled);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compiled_instructions_get_cluster_handle = find("rfq_compiled_instructions_get_cluster", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_compiled_instructions_get_cluster(MemorySegment compiled, MemorySegment name, MemorySegment instructions) {
        try {
            return (int) rfq_compiled_instructions_get_cluster_handle.invokeExact(compiled, name, instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compiled_instructions_get_generic_handle = find("rfq_compiled_instructions_get_generic", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int rfq_compiled_instructions_get_generic(MemorySegment compiled, long index, MemorySegment name, MemorySegment value) {
        try {
            return (int) rfq_compiled_instructions_get_generic_handle.invokeExact(compiled, index, name, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compiled_instructions_get_generic_count_handle = find("rfq_compiled_instructions_get_generic_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_compiled_instructions_get_generic_count(MemorySegment compiled, MemorySegment count) {
        try {
            return (int) rfq_compiled_instructions_get_generic_count_handle.invokeExact(compiled, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compiled_instructions_get_name_handle = find("rfq_compiled_instructions_get_name", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_compiled_instructions_get_name(MemorySegment compiled, long index, MemorySegment name) {
        try {
            return (int) rfq_compiled_instructions_get_name_handle.invokeExact(compiled, index, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compiled_instructions_get_name_count_handle = find("rfq_compiled_instructions_get_name_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_compiled_instructions_get_name_count(MemorySegment compiled, MemorySegment count) {
        try {
            return (int) rfq_compiled_instructions_get_name_count_handle.invokeExact(compiled, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compiled_instructions_to_json_handle = find("rfq_compiled_instructions_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_compiled_instructions_to_json(MemorySegment compiled, MemorySegment json) {
        try {
            return (int) rfq_compiled_instructions_to_json_handle.invokeExact(compiled, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_compute_outputs_handle = find("rfq_compute_outputs", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_INT, ADDRESS));

    static int rfq_compute_outputs(MemorySegment qasm, MemorySegment options, MemorySegment results, long count, int repetitions, MemorySegment outputs) {
        try {
            return (int) rfq_compute_outputs_handle.invokeExact(qasm, options, results, count, repetitions, outputs);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_add_bools_handle = find("rfq_conversion_options_add_bools", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

    static int rfq_conversion_options_add_bools(MemorySegment options, MemorySegment name, MemorySegment values, long count, MemorySegment dimensions, long dimensionCount) {
        try {
            return (int) rfq_conversion_options_add_bools_handle.invokeExact(options, name, values, count, dimensions, dimensionCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_add_floats_handle = find("rfq_conversion_options_add_floats", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

    static int rfq_conversion_options_add_floats(MemorySegment options, MemorySegment name, MemorySegment values, long count, MemorySegment dimensions, long dimensionCount) {
        try {
            return (int) rfq_conversion_options_add_floats_handle.invokeExact(options, name, values, count, dimensions, dimensionCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_add_include_handle = find("rfq_conversion_options_add_include", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_conversion_options_add_include(MemorySegment options, MemorySegment name, MemorySegment text) {
        try {
            return (int) rfq_conversion_options_add_include_handle.invokeExact(options, name, text);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_add_integers_handle = find("rfq_conversion_options_add_integers", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

    static int rfq_conversion_options_add_integers(MemorySegment options, MemorySegment name, MemorySegment values, long count, MemorySegment dimensions, long dimensionCount) {
        try {
            return (int) rfq_conversion_options_add_integers_handle.invokeExact(options, name, values, count, dimensions, dimensionCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_free_handle = find("rfq_conversion_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_conversion_options_free(MemorySegment options) {
        try {
            rfq_conversion_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_new_handle = find("rfq_conversion_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int rfq_conversion_options_new(MemorySegment options) {
        try {
            return (int) rfq_conversion_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_set_device_handle = find("rfq_conversion_options_set_device", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_conversion_options_set_device(MemorySegment options, MemorySegment device) {
        try {
            return (int) rfq_conversion_options_set_device_handle.invokeExact(options, device);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_set_loop_strategy_handle = find("rfq_conversion_options_set_loop_strategy", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int rfq_conversion_options_set_loop_strategy(MemorySegment options, int strategy) {
        try {
            return (int) rfq_conversion_options_set_loop_strategy_handle.invokeExact(options, strategy);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_set_max_operations_handle = find("rfq_conversion_options_set_max_operations", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int rfq_conversion_options_set_max_operations(MemorySegment options, long maxOperations) {
        try {
            return (int) rfq_conversion_options_set_max_operations_handle.invokeExact(options, maxOperations);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_conversion_options_set_time_step_handle = find("rfq_conversion_options_set_time_step", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int rfq_conversion_options_set_time_step(MemorySegment options, double timeStep) {
        try {
            return (int) rfq_conversion_options_set_time_step_handle.invokeExact(options, timeStep);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_convert_to_schedule_handle = find("rfq_convert_to_schedule", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_convert_to_schedule(MemorySegment qasm, MemorySegment options, MemorySegment schedule) {
        try {
            return (int) rfq_convert_to_schedule_handle.invokeExact(qasm, options, schedule);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_device_config_free_handle = find("rfq_device_config_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_device_config_free(MemorySegment config) {
        try {
            rfq_device_config_free_handle.invokeExact(config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_device_config_read_handle = find("rfq_device_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_device_config_read(MemorySegment text, int format, MemorySegment config) {
        try {
            return (int) rfq_device_config_read_handle.invokeExact(text, format, config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_device_config_to_json_handle = find("rfq_device_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_device_config_to_json(MemorySegment config, MemorySegment json) {
        try {
            return (int) rfq_device_config_to_json_handle.invokeExact(config, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_free_string_handle = find("rfq_free_string", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_free_string(MemorySegment text) {
        try {
            rfq_free_string_handle.invokeExact(text);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_hardware_config_free_handle = find("rfq_hardware_config_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_hardware_config_free(MemorySegment config) {
        try {
            rfq_hardware_config_free_handle.invokeExact(config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_hardware_config_read_handle = find("rfq_hardware_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_hardware_config_read(MemorySegment text, int format, MemorySegment config) {
        try {
            return (int) rfq_hardware_config_read_handle.invokeExact(text, format, config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_hardware_config_to_json_handle = find("rfq_hardware_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_hardware_config_to_json(MemorySegment config, MemorySegment json) {
        try {
            return (int) rfq_hardware_config_to_json_handle.invokeExact(config, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_last_error_column_handle = find("rfq_last_error_column", FunctionDescriptor.of(JAVA_INT));

    static int rfq_last_error_column() {
        try {
            return (int) rfq_last_error_column_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_last_error_detail_handle = find("rfq_last_error_detail", FunctionDescriptor.of(ADDRESS));

    static MemorySegment rfq_last_error_detail() {
        try {
            return (MemorySegment) rfq_last_error_detail_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_last_error_line_handle = find("rfq_last_error_line", FunctionDescriptor.of(JAVA_INT));

    static int rfq_last_error_line() {
        try {
            return (int) rfq_last_error_line_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_last_error_message_handle = find("rfq_last_error_message", FunctionDescriptor.of(ADDRESS));

    static MemorySegment rfq_last_error_message() {
        try {
            return (MemorySegment) rfq_last_error_message_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_numbers_free_handle = find("rfq_numbers_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_numbers_free(MemorySegment numbers) {
        try {
            rfq_numbers_free_handle.invokeExact(numbers);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_numbers_get_handle = find("rfq_numbers_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_numbers_get(MemorySegment numbers, MemorySegment values, MemorySegment length) {
        try {
            return (int) rfq_numbers_get_handle.invokeExact(numbers, values, length);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_conditional_handle = find("rfq_operation_conditional", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, JAVA_INT, ADDRESS));

    static int rfq_operation_conditional(MemorySegment body, MemorySegment labels, long labelCount, int operator, MemorySegment operation) {
        try {
            return (int) rfq_operation_conditional_handle.invokeExact(body, labels, labelCount, operator, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_conditional_reset_handle = find("rfq_operation_conditional_reset", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_conditional_reset(MemorySegment qubit, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, MemorySegment operation) {
        try {
            return (int) rfq_operation_conditional_reset_handle.invokeExact(qubit, acqLabel, averageSegmentRepetitions, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_drag_pulse_handle = find("rfq_operation_drag_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_drag_pulse(double amplitude, double beta, double duration, MemorySegment port, MemorySegment clock, MemorySegment sigma, double phase, MemorySegment operation) {
        try {
            return (int) rfq_operation_drag_pulse_handle.invokeExact(amplitude, beta, duration, port, clock, sigma, phase, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_free_handle = find("rfq_operation_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_operation_free(MemorySegment operation) {
        try {
            rfq_operation_free_handle.invokeExact(operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_gate_handle = find("rfq_operation_gate", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_operation_gate(int gate, MemorySegment qubits, long qubitCount, MemorySegment overrides, long overrideCount, MemorySegment operation) {
        try {
            return (int) rfq_operation_gate_handle.invokeExact(gate, qubits, qubitCount, overrides, overrideCount, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_gauss_pulse_handle = find("rfq_operation_gauss_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_gauss_pulse(double amplitude, double duration, MemorySegment port, MemorySegment clock, MemorySegment sigma, double phase, MemorySegment operation) {
        try {
            return (int) rfq_operation_gauss_pulse_handle.invokeExact(amplitude, duration, port, clock, sigma, phase, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_idle_pulse_handle = find("rfq_operation_idle_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_idle_pulse(double duration, MemorySegment operation) {
        try {
            return (int) rfq_operation_idle_pulse_handle.invokeExact(duration, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_iq_integration_handle = find("rfq_operation_iq_integration", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int rfq_operation_iq_integration(MemorySegment port, MemorySegment clock, MemorySegment duration, MemorySegment acqLabel, MemorySegment weightsA, MemorySegment weightsB, long weightsCount, MemorySegment averageSegmentRepetitions, MemorySegment operation) {
        try {
            return (int) rfq_operation_iq_integration_handle.invokeExact(port, clock, duration, acqLabel, weightsA, weightsB, weightsCount, averageSegmentRepetitions, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_loop_handle = find("rfq_operation_loop", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_operation_loop(MemorySegment body, int repetitions, int strategy, MemorySegment operation) {
        try {
            return (int) rfq_operation_loop_handle.invokeExact(body, repetitions, strategy, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_marker_pulse_handle = find("rfq_operation_marker_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_marker_pulse(double duration, MemorySegment port, MemorySegment clock, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
        try {
            return (int) rfq_operation_marker_pulse_handle.invokeExact(duration, port, clock, fineStartDelay, fineEndDelay, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_measure_handle = find("rfq_operation_measure", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_operation_measure(MemorySegment qubits, long qubitCount, MemorySegment acqLabel, MemorySegment acqProtocol, MemorySegment averageSegmentRepetitions, MemorySegment feedbackTriggerLabel, MemorySegment overrides, long overrideCount, MemorySegment operation) {
        try {
            return (int) rfq_operation_measure_handle.invokeExact(qubits, qubitCount, acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel, overrides, overrideCount, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_numerical_pulse_handle = find("rfq_operation_numerical_pulse", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_numerical_pulse(MemorySegment samples, MemorySegment tSamples, long count, MemorySegment port, MemorySegment clock, MemorySegment amplitude, int interpolation, double phase, MemorySegment operation) {
        try {
            return (int) rfq_operation_numerical_pulse_handle.invokeExact(samples, tSamples, count, port, clock, amplitude, interpolation, phase, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_ramp_pulse_handle = find("rfq_operation_ramp_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_ramp_pulse(double amplitude, double duration, MemorySegment port, MemorySegment clock, double phase, MemorySegment operation) {
        try {
            return (int) rfq_operation_ramp_pulse_handle.invokeExact(amplitude, duration, port, clock, phase, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_read_clock_phase_handle = find("rfq_operation_read_clock_phase", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_read_clock_phase(MemorySegment clock, MemorySegment reading, MemorySegment operation) {
        try {
            return (int) rfq_operation_read_clock_phase_handle.invokeExact(clock, reading, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_reset_clock_phase_handle = find("rfq_operation_reset_clock_phase", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_operation_reset_clock_phase(MemorySegment clock, MemorySegment operation) {
        try {
            return (int) rfq_operation_reset_clock_phase_handle.invokeExact(clock, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_rxy_handle = find("rfq_operation_rxy", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_operation_rxy(double theta, double phi, MemorySegment qubit, MemorySegment overrides, long overrideCount, MemorySegment operation) {
        try {
            return (int) rfq_operation_rxy_handle.invokeExact(theta, phi, qubit, overrides, overrideCount, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_rz_handle = find("rfq_operation_rz", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_operation_rz(double theta, MemorySegment qubit, MemorySegment overrides, long overrideCount, MemorySegment operation) {
        try {
            return (int) rfq_operation_rz_handle.invokeExact(theta, qubit, overrides, overrideCount, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_schedule_handle = find("rfq_operation_schedule", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_operation_schedule(MemorySegment schedule, MemorySegment operation) {
        try {
            return (int) rfq_operation_schedule_handle.invokeExact(schedule, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_set_clock_frequency_handle = find("rfq_operation_set_clock_frequency", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_set_clock_frequency(MemorySegment clock, MemorySegment frequency, MemorySegment operation) {
        try {
            return (int) rfq_operation_set_clock_frequency_handle.invokeExact(clock, frequency, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_set_clock_phase_handle = find("rfq_operation_set_clock_phase", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS));

    static int rfq_operation_set_clock_phase(double phase, MemorySegment clock, MemorySegment operation) {
        try {
            return (int) rfq_operation_set_clock_phase_handle.invokeExact(phase, clock, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_set_clock_phase_by_readings_handle = find("rfq_operation_set_clock_phase_by_readings", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_operation_set_clock_phase_by_readings(double phase, MemorySegment clock, MemorySegment names, MemorySegment factors, long count, MemorySegment operation) {
        try {
            return (int) rfq_operation_set_clock_phase_by_readings_handle.invokeExact(phase, clock, names, factors, count, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_shift_clock_phase_handle = find("rfq_operation_shift_clock_phase", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS));

    static int rfq_operation_shift_clock_phase(double phaseShift, MemorySegment clock, MemorySegment operation) {
        try {
            return (int) rfq_operation_shift_clock_phase_handle.invokeExact(phaseShift, clock, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_shift_clock_phase_by_readings_handle = find("rfq_operation_shift_clock_phase_by_readings", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_operation_shift_clock_phase_by_readings(double phaseShift, MemorySegment clock, MemorySegment names, MemorySegment factors, long count, MemorySegment operation) {
        try {
            return (int) rfq_operation_shift_clock_phase_by_readings_handle.invokeExact(phaseShift, clock, names, factors, count, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_soft_square_pulse_handle = find("rfq_operation_soft_square_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_soft_square_pulse(double amplitude, double duration, MemorySegment port, MemorySegment clock, double phase, MemorySegment operation) {
        try {
            return (int) rfq_operation_soft_square_pulse_handle.invokeExact(amplitude, duration, port, clock, phase, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_square_pulse_handle = find("rfq_operation_square_pulse", FunctionDescriptor.of(JAVA_INT, RfqComplex.LAYOUT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_square_pulse(MemorySegment amplitude, double duration, MemorySegment port, MemorySegment clock, double phase, MemorySegment operation) {
        try {
            return (int) rfq_operation_square_pulse_handle.invokeExact(amplitude, duration, port, clock, phase, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_stepped_handle = find("rfq_operation_stepped", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_stepped(MemorySegment operation, double step, MemorySegment stepped) {
        try {
            return (int) rfq_operation_stepped_handle.invokeExact(operation, step, stepped);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_stretch_delay_handle = find("rfq_operation_stretch_delay", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_operation_stretch_delay(double duration, MemorySegment names, MemorySegment factors, long count, MemorySegment operation) {
        try {
            return (int) rfq_operation_stretch_delay_handle.invokeExact(duration, names, factors, count, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_synchronize_handle = find("rfq_operation_synchronize", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int rfq_operation_synchronize(MemorySegment operation) {
        try {
            return (int) rfq_operation_synchronize_handle.invokeExact(operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_thresholded_iq_integration_handle = find("rfq_operation_thresholded_iq_integration", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_thresholded_iq_integration(MemorySegment port, MemorySegment clock, double duration, MemorySegment acqLabel, double acqRotation, double acqThreshold, MemorySegment averageSegmentRepetitions, MemorySegment feedbackTriggerLabel, MemorySegment operation) {
        try {
            return (int) rfq_operation_thresholded_iq_integration_handle.invokeExact(port, clock, duration, acqLabel, acqRotation, acqThreshold, averageSegmentRepetitions, feedbackTriggerLabel, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_thresholded_trigger_count_handle = find("rfq_operation_thresholded_trigger_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_thresholded_trigger_count(MemorySegment port, MemorySegment clock, double duration, int threshold, int feedbackTriggerCondition, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, MemorySegment feedbackTriggerLabel, MemorySegment operation) {
        try {
            return (int) rfq_operation_thresholded_trigger_count_handle.invokeExact(port, clock, duration, threshold, feedbackTriggerCondition, acqLabel, averageSegmentRepetitions, feedbackTriggerLabel, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_timestamp_handle = find("rfq_operation_timestamp", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_timestamp(MemorySegment port, MemorySegment clock, MemorySegment operation) {
        try {
            return (int) rfq_operation_timestamp_handle.invokeExact(port, clock, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_timetag_handle = find("rfq_operation_timetag", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_timetag(double duration, MemorySegment port, MemorySegment clock, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, int timeSource, int timeRef, MemorySegment timeRefPort, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
        try {
            return (int) rfq_operation_timetag_handle.invokeExact(duration, port, clock, acqLabel, averageSegmentRepetitions, timeSource, timeRef, timeRefPort, fineStartDelay, fineEndDelay, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_timetag_trace_handle = find("rfq_operation_timetag_trace", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_timetag_trace(double duration, MemorySegment port, MemorySegment clock, MemorySegment acqLabel, int timeRef, MemorySegment timeRefPort, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
        try {
            return (int) rfq_operation_timetag_trace_handle.invokeExact(duration, port, clock, acqLabel, timeRef, timeRefPort, fineStartDelay, fineEndDelay, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_trace_handle = find("rfq_operation_trace", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_trace(double duration, MemorySegment port, MemorySegment clock, MemorySegment acqLabel, MemorySegment operation) {
        try {
            return (int) rfq_operation_trace_handle.invokeExact(duration, port, clock, acqLabel, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_trigger_count_handle = find("rfq_operation_trigger_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_trigger_count(MemorySegment port, MemorySegment clock, double duration, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
        try {
            return (int) rfq_operation_trigger_count_handle.invokeExact(port, clock, duration, acqLabel, averageSegmentRepetitions, fineStartDelay, fineEndDelay, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_trigger_count_distribution_handle = find("rfq_operation_trigger_count_distribution", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

    static int rfq_operation_trigger_count_distribution(MemorySegment port, MemorySegment clock, double duration, MemorySegment acqLabel, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
        try {
            return (int) rfq_operation_trigger_count_distribution_handle.invokeExact(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_operation_voltage_offset_handle = find("rfq_operation_voltage_offset", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_operation_voltage_offset(double offsetPathI, double offsetPathQ, MemorySegment port, MemorySegment clock, MemorySegment operation) {
        try {
            return (int) rfq_operation_voltage_offset_handle.invokeExact(offsetPathI, offsetPathQ, port, clock, operation);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_outputs_free_handle = find("rfq_outputs_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_outputs_free(MemorySegment outputs) {
        try {
            rfq_outputs_free_handle.invokeExact(outputs);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_outputs_get_handle = find("rfq_outputs_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_outputs_get(MemorySegment outputs, long index, MemorySegment output) {
        try {
            return (int) rfq_outputs_get_handle.invokeExact(outputs, index, output);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_outputs_get_count_handle = find("rfq_outputs_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_outputs_get_count(MemorySegment outputs, MemorySegment count) {
        try {
            return (int) rfq_outputs_get_count_handle.invokeExact(outputs, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qasm_inspect_handle = find("rfq_qasm_inspect", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_qasm_inspect(MemorySegment qasm, MemorySegment options, MemorySegment json) {
        try {
            return (int) rfq_qasm_inspect_handle.invokeExact(qasm, options, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qasm_parse_handle = find("rfq_qasm_parse", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_qasm_parse(MemorySegment qasm, MemorySegment json) {
        try {
            return (int) rfq_qasm_parse_handle.invokeExact(qasm, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_arm_handle = find("rfq_qblox_arm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_qblox_arm(MemorySegment cluster, MemorySegment instructions) {
        try {
            return (int) rfq_qblox_arm_handle.invokeExact(cluster, instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_arm_sequencer_handle = find("rfq_qblox_arm_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

    static int rfq_qblox_arm_sequencer(MemorySegment cluster, int slot, int sequencer) {
        try {
            return (int) rfq_qblox_arm_sequencer_handle.invokeExact(cluster, slot, sequencer);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_check_error_queue_handle = find("rfq_qblox_check_error_queue", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int rfq_qblox_check_error_queue(MemorySegment cluster) {
        try {
            return (int) rfq_qblox_check_error_queue_handle.invokeExact(cluster);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_close_handle = find("rfq_qblox_close", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_qblox_close(MemorySegment cluster) {
        try {
            rfq_qblox_close_handle.invokeExact(cluster);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_compile_handle = find("rfq_qblox_compile", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_qblox_compile(MemorySegment schedule, MemorySegment hardware, MemorySegment compiled) {
        try {
            return (int) rfq_qblox_compile_handle.invokeExact(schedule, hardware, compiled);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_connect_handle = find("rfq_qblox_connect", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_qblox_connect(MemorySegment address, int timeoutMs, MemorySegment cluster) {
        try {
            return (int) rfq_qblox_connect_handle.invokeExact(address, timeoutMs, cluster);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_delete_acquisition_data_handle = find("rfq_qblox_delete_acquisition_data", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

    static int rfq_qblox_delete_acquisition_data(MemorySegment cluster, int slot, int sequencer) {
        try {
            return (int) rfq_qblox_delete_acquisition_data_handle.invokeExact(cluster, slot, sequencer);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_acquisition_channel_map_handle = find("rfq_qblox_get_acquisition_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_acquisition_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment channels) {
        try {
            return (int) rfq_qblox_get_acquisition_channel_map_handle.invokeExact(cluster, slot, sequencer, channels);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_acquisitions_handle = find("rfq_qblox_get_acquisitions", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_acquisitions(MemorySegment cluster, int slot, int sequencer, MemorySegment acquisitions) {
        try {
            return (int) rfq_qblox_get_acquisitions_handle.invokeExact(cluster, slot, sequencer, acquisitions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_channel_map_handle = find("rfq_qblox_get_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment channels) {
        try {
            return (int) rfq_qblox_get_channel_map_handle.invokeExact(cluster, slot, sequencer, channels);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_identity_handle = find("rfq_qblox_get_identity", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_qblox_get_identity(MemorySegment cluster, MemorySegment identity) {
        try {
            return (int) rfq_qblox_get_identity_handle.invokeExact(cluster, identity);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_io_channel_config_handle = find("rfq_qblox_get_io_channel_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_io_channel_config(MemorySegment cluster, int slot, int channel, MemorySegment json) {
        try {
            return (int) rfq_qblox_get_io_channel_config_handle.invokeExact(cluster, slot, channel, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_io_channel_scope_data_handle = find("rfq_qblox_get_io_channel_scope_data", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_io_channel_scope_data(MemorySegment cluster, int slot, int channel, MemorySegment json) {
        try {
            return (int) rfq_qblox_get_io_channel_scope_data_handle.invokeExact(cluster, slot, channel, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_module_handle = find("rfq_qblox_get_module", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_qblox_get_module(MemorySegment cluster, long index, MemorySegment module) {
        try {
            return (int) rfq_qblox_get_module_handle.invokeExact(cluster, index, module);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_module_count_handle = find("rfq_qblox_get_module_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_qblox_get_module_count(MemorySegment cluster, MemorySegment count) {
        try {
            return (int) rfq_qblox_get_module_count_handle.invokeExact(cluster, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_module_parameter_handle = find("rfq_qblox_get_module_parameter", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_module_parameter(MemorySegment cluster, int slot, int parameter, int index, MemorySegment value) {
        try {
            return (int) rfq_qblox_get_module_parameter_handle.invokeExact(cluster, slot, parameter, index, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_results_handle = find("rfq_qblox_get_results", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_qblox_get_results(MemorySegment cluster, MemorySegment instructions, MemorySegment results) {
        try {
            return (int) rfq_qblox_get_results_handle.invokeExact(cluster, instructions, results);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_scope_config_handle = find("rfq_qblox_get_scope_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_scope_config(MemorySegment cluster, int slot, MemorySegment json) {
        try {
            return (int) rfq_qblox_get_scope_config_handle.invokeExact(cluster, slot, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_sequencer_config_handle = find("rfq_qblox_get_sequencer_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_sequencer_config(MemorySegment cluster, int slot, int sequencer, MemorySegment json) {
        try {
            return (int) rfq_qblox_get_sequencer_config_handle.invokeExact(cluster, slot, sequencer, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_get_sequencer_status_handle = find("rfq_qblox_get_sequencer_status", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_get_sequencer_status(MemorySegment cluster, int slot, int sequencer, MemorySegment report) {
        try {
            return (int) rfq_qblox_get_sequencer_status_handle.invokeExact(cluster, slot, sequencer, report);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_join_bits_handle = find("rfq_qblox_join_bits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int rfq_qblox_join_bits(MemorySegment results, long count, MemorySegment register, MemorySegment numbers) {
        try {
            return (int) rfq_qblox_join_bits_handle.invokeExact(results, count, register, numbers);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_prepare_handle = find("rfq_qblox_prepare", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_qblox_prepare(MemorySegment cluster, MemorySegment instructions) {
        try {
            return (int) rfq_qblox_prepare_handle.invokeExact(cluster, instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_set_acquisition_channel_map_handle = find("rfq_qblox_set_acquisition_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_set_acquisition_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment map) {
        try {
            return (int) rfq_qblox_set_acquisition_channel_map_handle.invokeExact(cluster, slot, sequencer, map);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_set_channel_map_handle = find("rfq_qblox_set_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_set_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment map) {
        try {
            return (int) rfq_qblox_set_channel_map_handle.invokeExact(cluster, slot, sequencer, map);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_set_module_parameter_handle = find("rfq_qblox_set_module_parameter", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, JAVA_INT, JAVA_DOUBLE));

    static int rfq_qblox_set_module_parameter(MemorySegment cluster, int slot, int parameter, int index, double value) {
        try {
            return (int) rfq_qblox_set_module_parameter_handle.invokeExact(cluster, slot, parameter, index, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_set_reference_source_handle = find("rfq_qblox_set_reference_source", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BOOLEAN));

    static int rfq_qblox_set_reference_source(MemorySegment cluster, boolean isInternal) {
        try {
            return (int) rfq_qblox_set_reference_source_handle.invokeExact(cluster, isInternal);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_start_handle = find("rfq_qblox_start", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_qblox_start(MemorySegment cluster, MemorySegment instructions) {
        try {
            return (int) rfq_qblox_start_handle.invokeExact(cluster, instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_start_all_sequencers_handle = find("rfq_qblox_start_all_sequencers", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int rfq_qblox_start_all_sequencers(MemorySegment cluster) {
        try {
            return (int) rfq_qblox_start_all_sequencers_handle.invokeExact(cluster);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_start_sequencer_handle = find("rfq_qblox_start_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

    static int rfq_qblox_start_sequencer(MemorySegment cluster, int slot, int sequencer) {
        try {
            return (int) rfq_qblox_start_sequencer_handle.invokeExact(cluster, slot, sequencer);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_stop_all_sequencers_handle = find("rfq_qblox_stop_all_sequencers", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int rfq_qblox_stop_all_sequencers(MemorySegment cluster) {
        try {
            return (int) rfq_qblox_stop_all_sequencers_handle.invokeExact(cluster);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_stop_sequencer_handle = find("rfq_qblox_stop_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

    static int rfq_qblox_stop_sequencer(MemorySegment cluster, int slot, int sequencer) {
        try {
            return (int) rfq_qblox_stop_sequencer_handle.invokeExact(cluster, slot, sequencer);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_store_scope_acquisition_handle = find("rfq_qblox_store_scope_acquisition", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_store_scope_acquisition(MemorySegment cluster, int slot, int sequencer, MemorySegment name) {
        try {
            return (int) rfq_qblox_store_scope_acquisition_handle.invokeExact(cluster, slot, sequencer, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_update_io_channel_config_handle = find("rfq_qblox_update_io_channel_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_update_io_channel_config(MemorySegment cluster, int slot, int channel, MemorySegment changesJson) {
        try {
            return (int) rfq_qblox_update_io_channel_config_handle.invokeExact(cluster, slot, channel, changesJson);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_update_scope_config_handle = find("rfq_qblox_update_scope_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_qblox_update_scope_config(MemorySegment cluster, int slot, MemorySegment changesJson) {
        try {
            return (int) rfq_qblox_update_scope_config_handle.invokeExact(cluster, slot, changesJson);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_update_sequencer_config_handle = find("rfq_qblox_update_sequencer_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_update_sequencer_config(MemorySegment cluster, int slot, int sequencer, MemorySegment changesJson) {
        try {
            return (int) rfq_qblox_update_sequencer_config_handle.invokeExact(cluster, slot, sequencer, changesJson);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_upload_sequence_handle = find("rfq_qblox_upload_sequence", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_upload_sequence(MemorySegment cluster, int slot, int sequencer, MemorySegment sequence) {
        try {
            return (int) rfq_qblox_upload_sequence_handle.invokeExact(cluster, slot, sequencer, sequence);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_wait_done_handle = find("rfq_qblox_wait_done", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_INT));

    static int rfq_qblox_wait_done(MemorySegment cluster, MemorySegment instructions, int timeoutMs) {
        try {
            return (int) rfq_qblox_wait_done_handle.invokeExact(cluster, instructions, timeoutMs);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_qblox_wait_for_sequencer_handle = find("rfq_qblox_wait_for_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS));

    static int rfq_qblox_wait_for_sequencer(MemorySegment cluster, int slot, int sequencer, int timeoutMs, MemorySegment report) {
        try {
            return (int) rfq_qblox_wait_for_sequencer_handle.invokeExact(cluster, slot, sequencer, timeoutMs, report);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_ramp_control_free_handle = find("rfq_ramp_control_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_ramp_control_free(MemorySegment control) {
        try {
            rfq_ramp_control_free_handle.invokeExact(control);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_ramp_control_is_ramping_handle = find("rfq_ramp_control_is_ramping", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_ramp_control_is_ramping(MemorySegment control, MemorySegment isRamping) {
        try {
            return (int) rfq_ramp_control_is_ramping_handle.invokeExact(control, isRamping);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_ramp_control_stop_handle = find("rfq_ramp_control_stop", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int rfq_ramp_control_stop(MemorySegment control) {
        try {
            return (int) rfq_ramp_control_stop_handle.invokeExact(control);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_results_free_handle = find("rfq_results_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_results_free(MemorySegment results) {
        try {
            rfq_results_free_handle.invokeExact(results);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_results_get_handle = find("rfq_results_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_results_get(MemorySegment results, long index, MemorySegment result) {
        try {
            return (int) rfq_results_get_handle.invokeExact(results, index, result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_results_get_count_handle = find("rfq_results_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_results_get_count(MemorySegment results, MemorySegment count) {
        try {
            return (int) rfq_results_get_count_handle.invokeExact(results, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_builder_add_handle = find("rfq_schedule_builder_add", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG));

    static int rfq_schedule_builder_add(MemorySegment builder, MemorySegment operation, MemorySegment placement, MemorySegment constraints, long constraintCount) {
        try {
            return (int) rfq_schedule_builder_add_handle.invokeExact(builder, operation, placement, constraints, constraintCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_builder_build_handle = find("rfq_schedule_builder_build", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_schedule_builder_build(MemorySegment builder, MemorySegment schedule) {
        try {
            return (int) rfq_schedule_builder_build_handle.invokeExact(builder, schedule);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_builder_free_handle = find("rfq_schedule_builder_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_schedule_builder_free(MemorySegment builder) {
        try {
            rfq_schedule_builder_free_handle.invokeExact(builder);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_builder_new_handle = find("rfq_schedule_builder_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_schedule_builder_new(MemorySegment name, int repetitions, MemorySegment builder) {
        try {
            return (int) rfq_schedule_builder_new_handle.invokeExact(name, repetitions, builder);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_builder_set_clock_handle = find("rfq_schedule_builder_set_clock", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE));

    static int rfq_schedule_builder_set_clock(MemorySegment builder, MemorySegment clock, double frequency) {
        try {
            return (int) rfq_schedule_builder_set_clock_handle.invokeExact(builder, clock, frequency);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_builder_set_duration_handle = find("rfq_schedule_builder_set_duration", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int rfq_schedule_builder_set_duration(MemorySegment builder, double duration) {
        try {
            return (int) rfq_schedule_builder_set_duration_handle.invokeExact(builder, duration);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_free_handle = find("rfq_schedule_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_schedule_free(MemorySegment schedule) {
        try {
            rfq_schedule_free_handle.invokeExact(schedule);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_read_handle = find("rfq_schedule_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_schedule_read(MemorySegment text, int format, MemorySegment schedule) {
        try {
            return (int) rfq_schedule_read_handle.invokeExact(text, format, schedule);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_schedule_to_json_handle = find("rfq_schedule_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_schedule_to_json(MemorySegment schedule, MemorySegment json) {
        try {
            return (int) rfq_schedule_to_json_handle.invokeExact(schedule, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_sequence_free_handle = find("rfq_sequence_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_sequence_free(MemorySegment sequence) {
        try {
            rfq_sequence_free_handle.invokeExact(sequence);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_sequence_new_handle = find("rfq_sequence_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int rfq_sequence_new(MemorySegment program, MemorySegment waveforms, long waveformCount, MemorySegment weights, long weightCount, MemorySegment acquisitions, long acquisitionCount, MemorySegment sequence) {
        try {
            return (int) rfq_sequence_new_handle.invokeExact(program, waveforms, waveformCount, weights, weightCount, acquisitions, acquisitionCount, sequence);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_sequencer_report_free_handle = find("rfq_sequencer_report_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_sequencer_report_free(MemorySegment report) {
        try {
            rfq_sequencer_report_free_handle.invokeExact(report);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_sequencer_report_get_handle = find("rfq_sequencer_report_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_sequencer_report_get(MemorySegment report, MemorySegment status) {
        try {
            return (int) rfq_sequencer_report_get_handle.invokeExact(report, status);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_add_spi_module_handle = find("rfq_spi_rack_add_spi_module", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_INT));

    static int rfq_spi_rack_add_spi_module(MemorySegment rack, byte address, int moduleType) {
        try {
            return (int) rfq_spi_rack_add_spi_module_handle.invokeExact(rack, address, moduleType);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_clear_ramp_handle = find("rfq_spi_rack_clear_ramp", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE));

    static int rfq_spi_rack_clear_ramp(MemorySegment rack, byte module, byte dac) {
        try {
            return (int) rfq_spi_rack_clear_ramp_handle.invokeExact(rack, module, dac);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_close_handle = find("rfq_spi_rack_close", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_spi_rack_close(MemorySegment rack) {
        try {
            rfq_spi_rack_close_handle.invokeExact(rack);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_connect_handle = find("rfq_spi_rack_connect", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_spi_rack_connect(MemorySegment port, int timeoutMs, MemorySegment rack) {
        try {
            return (int) rfq_spi_rack_connect_handle.invokeExact(port, timeoutMs, rack);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_battery_voltages_handle = find("rfq_spi_rack_get_battery_voltages", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_spi_rack_get_battery_voltages(MemorySegment rack, MemorySegment positive, MemorySegment negative) {
        try {
            return (int) rfq_spi_rack_get_battery_voltages_handle.invokeExact(rack, positive, negative);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_current_handle = find("rfq_spi_rack_get_current", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

    static int rfq_spi_rack_get_current(MemorySegment rack, byte module, byte dac, MemorySegment current) {
        try {
            return (int) rfq_spi_rack_get_current_handle.invokeExact(rack, module, dac, current);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_firmware_version_handle = find("rfq_spi_rack_get_firmware_version", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_spi_rack_get_firmware_version(MemorySegment rack, MemorySegment text) {
        try {
            return (int) rfq_spi_rack_get_firmware_version_handle.invokeExact(rack, text);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_modules_handle = find("rfq_spi_rack_get_modules", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_spi_rack_get_modules(MemorySegment rack, MemorySegment modules) {
        try {
            return (int) rfq_spi_rack_get_modules_handle.invokeExact(rack, modules);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_ramp_handle = find("rfq_spi_rack_get_ramp", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS, ADDRESS));

    static int rfq_spi_rack_get_ramp(MemorySegment rack, byte module, byte dac, MemorySegment rate, MemorySegment maxStep) {
        try {
            return (int) rfq_spi_rack_get_ramp_handle.invokeExact(rack, module, dac, rate, maxStep);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_ramp_control_handle = find("rfq_spi_rack_get_ramp_control", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_spi_rack_get_ramp_control(MemorySegment rack, MemorySegment control) {
        try {
            return (int) rfq_spi_rack_get_ramp_control_handle.invokeExact(rack, control);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_span_handle = find("rfq_spi_rack_get_span", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

    static int rfq_spi_rack_get_span(MemorySegment rack, byte module, byte dac, MemorySegment span) {
        try {
            return (int) rfq_spi_rack_get_span_handle.invokeExact(rack, module, dac, span);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_stepsize_handle = find("rfq_spi_rack_get_stepsize", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

    static int rfq_spi_rack_get_stepsize(MemorySegment rack, byte module, byte dac, MemorySegment stepsize) {
        try {
            return (int) rfq_spi_rack_get_stepsize_handle.invokeExact(rack, module, dac, stepsize);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_temperature_handle = find("rfq_spi_rack_get_temperature", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_spi_rack_get_temperature(MemorySegment rack, MemorySegment temperature) {
        try {
            return (int) rfq_spi_rack_get_temperature_handle.invokeExact(rack, temperature);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_get_voltage_handle = find("rfq_spi_rack_get_voltage", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

    static int rfq_spi_rack_get_voltage(MemorySegment rack, byte module, byte dac, MemorySegment voltage) {
        try {
            return (int) rfq_spi_rack_get_voltage_handle.invokeExact(rack, module, dac, voltage);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_set_current_handle = find("rfq_spi_rack_set_current", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_DOUBLE));

    static int rfq_spi_rack_set_current(MemorySegment rack, byte module, byte dac, double current) {
        try {
            return (int) rfq_spi_rack_set_current_handle.invokeExact(rack, module, dac, current);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_set_dacs_zero_handle = find("rfq_spi_rack_set_dacs_zero", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int rfq_spi_rack_set_dacs_zero(MemorySegment rack) {
        try {
            return (int) rfq_spi_rack_set_dacs_zero_handle.invokeExact(rack);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_set_ramp_handle = find("rfq_spi_rack_set_ramp", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_DOUBLE, JAVA_DOUBLE));

    static int rfq_spi_rack_set_ramp(MemorySegment rack, byte module, byte dac, double rate, double maxStep) {
        try {
            return (int) rfq_spi_rack_set_ramp_handle.invokeExact(rack, module, dac, rate, maxStep);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_set_span_handle = find("rfq_spi_rack_set_span", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_INT));

    static int rfq_spi_rack_set_span(MemorySegment rack, byte module, byte dac, int span) {
        try {
            return (int) rfq_spi_rack_set_span_handle.invokeExact(rack, module, dac, span);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_spi_rack_set_voltage_handle = find("rfq_spi_rack_set_voltage", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_DOUBLE));

    static int rfq_spi_rack_set_voltage(MemorySegment rack, byte module, byte dac, double voltage) {
        try {
            return (int) rfq_spi_rack_set_voltage_handle.invokeExact(rack, module, dac, voltage);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_timed_schedule_free_handle = find("rfq_timed_schedule_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_timed_schedule_free(MemorySegment schedule) {
        try {
            rfq_timed_schedule_free_handle.invokeExact(schedule);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_timed_schedule_read_handle = find("rfq_timed_schedule_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_timed_schedule_read(MemorySegment text, int format, MemorySegment schedule) {
        try {
            return (int) rfq_timed_schedule_read_handle.invokeExact(text, format, schedule);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_timed_schedule_to_json_handle = find("rfq_timed_schedule_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_timed_schedule_to_json(MemorySegment schedule, MemorySegment json) {
        try {
            return (int) rfq_timed_schedule_to_json_handle.invokeExact(schedule, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }
}
