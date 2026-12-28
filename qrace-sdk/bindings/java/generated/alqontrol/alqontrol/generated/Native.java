// This code is part of alqontrol.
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
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

package alqontrol.generated;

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
     * The library: the file the system property `alqontrol.library` names, or else the one of the
     * library's name that the system finds.
     */
    private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(
        System.getProperty("alqontrol.library", System.mapLibraryName("alqontrol_ffi")), Arena.global());

    private Native() {
    }

    private static MethodHandle find(String name, FunctionDescriptor descriptor) {
        return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
    }

    private static final MethodHandle alq_adder_handle = find("alq_adder", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS));

    static int alq_adder(long numStateQubits, MemorySegment circuit) {
        try {
            return (int) alq_adder_handle.invokeExact(numStateQubits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_backend_free_handle = find("alq_backend_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_backend_free(MemorySegment backend) {
        try {
            alq_backend_free_handle.invokeExact(backend);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_backend_get_info_handle = find("alq_backend_get_info", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_backend_get_info(MemorySegment backend, MemorySegment info) {
        try {
            return (int) alq_backend_get_info_handle.invokeExact(backend, info);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_backend_get_target_handle = find("alq_backend_get_target", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_backend_get_target(MemorySegment backend, MemorySegment target) {
        try {
            return (int) alq_backend_get_target_handle.invokeExact(backend, target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_backend_run_handle = find("alq_backend_run", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int alq_backend_run(MemorySegment backend, MemorySegment circuits, MemorySegment options, MemorySegment job) {
        try {
            return (int) alq_backend_run_handle.invokeExact(backend, circuits, options, job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_backends_free_handle = find("alq_backends_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_backends_free(MemorySegment backends) {
        try {
            alq_backends_free_handle.invokeExact(backends);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_backends_get_backend_handle = find("alq_backends_get_backend", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_backends_get_backend(MemorySegment backends, long index, MemorySegment backend) {
        try {
            return (int) alq_backends_get_backend_handle.invokeExact(backends, index, backend);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_backends_get_count_handle = find("alq_backends_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_backends_get_count(MemorySegment backends, MemorySegment count) {
        try {
            return (int) alq_backends_get_count_handle.invokeExact(backends, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_circuits_add_handle = find("alq_circuits_add", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_circuits_add(MemorySegment circuits, MemorySegment circuit) {
        try {
            return (int) alq_circuits_add_handle.invokeExact(circuits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_circuits_free_handle = find("alq_circuits_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_circuits_free(MemorySegment circuits) {
        try {
            alq_circuits_free_handle.invokeExact(circuits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_circuits_new_handle = find("alq_circuits_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_circuits_new(MemorySegment circuits) {
        try {
            return (int) alq_circuits_new_handle.invokeExact(circuits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_convert_qasm2_handle = find("alq_convert_qasm2", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_convert_qasm2(MemorySegment qasm, MemorySegment converted) {
        try {
            return (int) alq_convert_qasm2_handle.invokeExact(qasm, converted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_counts_free_handle = find("alq_counts_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_counts_free(MemorySegment counts) {
        try {
            alq_counts_free_handle.invokeExact(counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_counts_from_list_handle = find("alq_counts_from_list", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_counts_from_list(MemorySegment keys, long keyCount, MemorySegment values, long valueCount, MemorySegment counts) {
        try {
            return (int) alq_counts_from_list_handle.invokeExact(keys, keyCount, values, valueCount, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_counts_get_handle = find("alq_counts_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_counts_get(MemorySegment counts, long index, MemorySegment entry) {
        try {
            return (int) alq_counts_get_handle.invokeExact(counts, index, entry);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_counts_get_count_handle = find("alq_counts_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_counts_get_count(MemorySegment counts, MemorySegment count) {
        try {
            return (int) alq_counts_get_count_handle.invokeExact(counts, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_draw_handle = find("alq_draw", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_draw(MemorySegment circuit, MemorySegment options, MemorySegment drawing) {
        try {
            return (int) alq_draw_handle.invokeExact(circuit, options, drawing);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_draw_histogram_svg_handle = find("alq_draw_histogram_svg", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_draw_histogram_svg(MemorySegment counts, MemorySegment options, MemorySegment svg) {
        try {
            return (int) alq_draw_histogram_svg_handle.invokeExact(counts, options, svg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_draw_latex_handle = find("alq_draw_latex", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_draw_latex(MemorySegment circuit, MemorySegment options, MemorySegment latex) {
        try {
            return (int) alq_draw_latex_handle.invokeExact(circuit, options, latex);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_draw_options_free_handle = find("alq_draw_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_draw_options_free(MemorySegment options) {
        try {
            alq_draw_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_draw_options_new_handle = find("alq_draw_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_draw_options_new(MemorySegment options) {
        try {
            return (int) alq_draw_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_draw_options_set_fold_handle = find("alq_draw_options_set_fold", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int alq_draw_options_set_fold(MemorySegment options, int fold) {
        try {
            return (int) alq_draw_options_set_fold_handle.invokeExact(options, fold);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_draw_svg_handle = find("alq_draw_svg", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_draw_svg(MemorySegment circuit, MemorySegment options, MemorySegment svg) {
        try {
            return (int) alq_draw_svg_handle.invokeExact(circuit, options, svg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_efficient_su2_handle = find("alq_efficient_su2", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, ADDRESS));

    static int alq_efficient_su2(long numQubits, int entanglement, long reps, MemorySegment circuit) {
        try {
            return (int) alq_efficient_su2_handle.invokeExact(numQubits, entanglement, reps, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_estimate_expectation_value_handle = find("alq_estimate_expectation_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int alq_estimate_expectation_value(MemorySegment circuit, MemorySegment observable, MemorySegment options, MemorySegment value) {
        try {
            return (int) alq_estimate_expectation_value_handle.invokeExact(circuit, observable, options, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_fitted_circuit_free_handle = find("alq_fitted_circuit_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_fitted_circuit_free(MemorySegment fitted) {
        try {
            alq_fitted_circuit_free_handle.invokeExact(fitted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_fitted_circuit_get_circuit_handle = find("alq_fitted_circuit_get_circuit", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_fitted_circuit_get_circuit(MemorySegment fitted, MemorySegment circuit) {
        try {
            return (int) alq_fitted_circuit_get_circuit_handle.invokeExact(fitted, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_fitted_circuit_get_final_layout_handle = find("alq_fitted_circuit_get_final_layout", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_fitted_circuit_get_final_layout(MemorySegment fitted, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) alq_fitted_circuit_get_final_layout_handle.invokeExact(fitted, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_fitted_circuit_get_initial_layout_handle = find("alq_fitted_circuit_get_initial_layout", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_fitted_circuit_get_initial_layout(MemorySegment fitted, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) alq_fitted_circuit_get_initial_layout_handle.invokeExact(fitted, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_format_qasm_handle = find("alq_format_qasm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_format_qasm(MemorySegment qasm, MemorySegment formatted) {
        try {
            return (int) alq_format_qasm_handle.invokeExact(qasm, formatted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_free_string_handle = find("alq_free_string", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_free_string(MemorySegment text) {
        try {
            alq_free_string_handle.invokeExact(text);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_get_counts_of_shots_handle = find("alq_get_counts_of_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_get_counts_of_shots(MemorySegment circuit, MemorySegment measured, MemorySegment counts) {
        try {
            return (int) alq_get_counts_of_shots_handle.invokeExact(circuit, measured, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_get_expectation_value_handle = find("alq_get_expectation_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_get_expectation_value(MemorySegment circuit, MemorySegment observable, MemorySegment value) {
        try {
            return (int) alq_get_expectation_value_handle.invokeExact(circuit, observable, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_get_expectation_value_of_counts_handle = find("alq_get_expectation_value_of_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_get_expectation_value_of_counts(MemorySegment counts, MemorySegment observable, MemorySegment value) {
        try {
            return (int) alq_get_expectation_value_of_counts_handle.invokeExact(counts, observable, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_get_gradient_handle = find("alq_get_gradient", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_get_gradient(MemorySegment circuit, MemorySegment names, long nameCount, MemorySegment values, long valueCount, MemorySegment observable, MemorySegment gradient) {
        try {
            return (int) alq_get_gradient_handle.invokeExact(circuit, names, nameCount, values, valueCount, observable, gradient);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_get_statevector_handle = find("alq_get_statevector", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_get_statevector(MemorySegment circuit, MemorySegment statevector) {
        try {
            return (int) alq_get_statevector_handle.invokeExact(circuit, statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_get_version_handle = find("alq_get_version", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_get_version(MemorySegment version) {
        try {
            return (int) alq_get_version_handle.invokeExact(version);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_gradient_free_handle = find("alq_gradient_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_gradient_free(MemorySegment gradient) {
        try {
            alq_gradient_free_handle.invokeExact(gradient);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_gradient_get_values_handle = find("alq_gradient_get_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_gradient_get_values(MemorySegment gradient, MemorySegment values, MemorySegment valueCount) {
        try {
            return (int) alq_gradient_get_values_handle.invokeExact(gradient, values, valueCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_grover_operator_handle = find("alq_grover_operator", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_grover_operator(MemorySegment oracle, MemorySegment statePreparation, MemorySegment circuit) {
        try {
            return (int) alq_grover_operator_handle.invokeExact(oracle, statePreparation, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_grover_oracle_handle = find("alq_grover_oracle", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_grover_oracle(MemorySegment markedStates, long markedStateCount, MemorySegment circuit) {
        try {
            return (int) alq_grover_oracle_handle.invokeExact(markedStates, markedStateCount, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_histogram_options_free_handle = find("alq_histogram_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_histogram_options_free(MemorySegment options) {
        try {
            alq_histogram_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_histogram_options_new_handle = find("alq_histogram_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_histogram_options_new(MemorySegment options) {
        try {
            return (int) alq_histogram_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_histogram_options_set_scale_handle = find("alq_histogram_options_set_scale", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_histogram_options_set_scale(MemorySegment options, double scale) {
        try {
            return (int) alq_histogram_options_set_scale_handle.invokeExact(options, scale);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_histogram_options_set_theme_handle = find("alq_histogram_options_set_theme", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int alq_histogram_options_set_theme(MemorySegment options, int theme) {
        try {
            return (int) alq_histogram_options_set_theme_handle.invokeExact(options, theme);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_free_handle = find("alq_instructions_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_instructions_free(MemorySegment instructions) {
        try {
            alq_instructions_free_handle.invokeExact(instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_clbits_handle = find("alq_instructions_get_clbits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_instructions_get_clbits(MemorySegment instructions, long index, MemorySegment clbits, MemorySegment clbitCount) {
        try {
            return (int) alq_instructions_get_clbits_handle.invokeExact(instructions, index, clbits, clbitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_condition_clbits_handle = find("alq_instructions_get_condition_clbits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_instructions_get_condition_clbits(MemorySegment instructions, long index, MemorySegment clbits, MemorySegment clbitCount) {
        try {
            return (int) alq_instructions_get_condition_clbits_handle.invokeExact(instructions, index, clbits, clbitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_condition_values_handle = find("alq_instructions_get_condition_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_instructions_get_condition_values(MemorySegment instructions, long index, MemorySegment values, MemorySegment valueCount) {
        try {
            return (int) alq_instructions_get_condition_values_handle.invokeExact(instructions, index, values, valueCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_count_handle = find("alq_instructions_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_instructions_get_count(MemorySegment instructions, MemorySegment count) {
        try {
            return (int) alq_instructions_get_count_handle.invokeExact(instructions, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_else_block_handle = find("alq_instructions_get_else_block", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_instructions_get_else_block(MemorySegment instructions, long index, MemorySegment block) {
        try {
            return (int) alq_instructions_get_else_block_handle.invokeExact(instructions, index, block);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_if_block_handle = find("alq_instructions_get_if_block", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_instructions_get_if_block(MemorySegment instructions, long index, MemorySegment block) {
        try {
            return (int) alq_instructions_get_if_block_handle.invokeExact(instructions, index, block);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_name_handle = find("alq_instructions_get_name", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_instructions_get_name(MemorySegment instructions, long index, MemorySegment name) {
        try {
            return (int) alq_instructions_get_name_handle.invokeExact(instructions, index, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_params_handle = find("alq_instructions_get_params", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_instructions_get_params(MemorySegment instructions, long index, MemorySegment params, MemorySegment paramCount) {
        try {
            return (int) alq_instructions_get_params_handle.invokeExact(instructions, index, params, paramCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_instructions_get_qubits_handle = find("alq_instructions_get_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_instructions_get_qubits(MemorySegment instructions, long index, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) alq_instructions_get_qubits_handle.invokeExact(instructions, index, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_cancel_handle = find("alq_job_cancel", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_job_cancel(MemorySegment job) {
        try {
            return (int) alq_job_cancel_handle.invokeExact(job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_free_handle = find("alq_job_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_job_free(MemorySegment job) {
        try {
            alq_job_free_handle.invokeExact(job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_get_id_handle = find("alq_job_get_id", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_job_get_id(MemorySegment job, MemorySegment jobId) {
        try {
            return (int) alq_job_get_id_handle.invokeExact(job, jobId);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_get_result_handle = find("alq_job_get_result", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_job_get_result(MemorySegment job, MemorySegment result) {
        try {
            return (int) alq_job_get_result_handle.invokeExact(job, result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_get_status_handle = find("alq_job_get_status", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_job_get_status(MemorySegment job, MemorySegment jobStatus) {
        try {
            return (int) alq_job_get_status_handle.invokeExact(job, jobStatus);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_result_free_handle = find("alq_job_result_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_job_result_free(MemorySegment result) {
        try {
            alq_job_result_free_handle.invokeExact(result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_result_get_circuit_count_handle = find("alq_job_result_get_circuit_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_job_result_get_circuit_count(MemorySegment result, MemorySegment count) {
        try {
            return (int) alq_job_result_get_circuit_count_handle.invokeExact(result, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_result_get_counts_handle = find("alq_job_result_get_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_job_result_get_counts(MemorySegment result, long index, MemorySegment counts) {
        try {
            return (int) alq_job_result_get_counts_handle.invokeExact(result, index, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_result_get_shots_handle = find("alq_job_result_get_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_job_result_get_shots(MemorySegment result, MemorySegment shots) {
        try {
            return (int) alq_job_result_get_shots_handle.invokeExact(result, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_job_wait_handle = find("alq_job_wait", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int alq_job_wait(MemorySegment job, double timeout, MemorySegment jobStatus) {
        try {
            return (int) alq_job_wait_handle.invokeExact(job, timeout, jobStatus);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_last_error_column_handle = find("alq_last_error_column", FunctionDescriptor.of(JAVA_INT));

    static int alq_last_error_column() {
        try {
            return (int) alq_last_error_column_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_last_error_line_handle = find("alq_last_error_line", FunctionDescriptor.of(JAVA_INT));

    static int alq_last_error_line() {
        try {
            return (int) alq_last_error_line_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_last_error_message_handle = find("alq_last_error_message", FunctionDescriptor.of(ADDRESS));

    static MemorySegment alq_last_error_message() {
        try {
            return (MemorySegment) alq_last_error_message_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_latex_options_free_handle = find("alq_latex_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_latex_options_free(MemorySegment options) {
        try {
            alq_latex_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_latex_options_new_handle = find("alq_latex_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_latex_options_new(MemorySegment options) {
        try {
            return (int) alq_latex_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_latex_options_set_fold_handle = find("alq_latex_options_set_fold", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int alq_latex_options_set_fold(MemorySegment options, int fold) {
        try {
            return (int) alq_latex_options_set_fold_handle.invokeExact(options, fold);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_measured_bits_free_handle = find("alq_measured_bits_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_measured_bits_free(MemorySegment measured) {
        try {
            alq_measured_bits_free_handle.invokeExact(measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_measured_bits_new_handle = find("alq_measured_bits_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_measured_bits_new(MemorySegment measured) {
        try {
            return (int) alq_measured_bits_new_handle.invokeExact(measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_measured_bits_set_handle = find("alq_measured_bits_set", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG));

    static int alq_measured_bits_set(MemorySegment measured, MemorySegment name, MemorySegment values, long valueCount) {
        try {
            return (int) alq_measured_bits_set_handle.invokeExact(measured, name, values, valueCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_measured_state_free_handle = find("alq_measured_state_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_measured_state_free(MemorySegment measured) {
        try {
            alq_measured_state_free_handle.invokeExact(measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_measured_state_get_statevector_handle = find("alq_measured_state_get_statevector", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_measured_state_get_statevector(MemorySegment measured, MemorySegment statevector) {
        try {
            return (int) alq_measured_state_get_statevector_handle.invokeExact(measured, statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_measured_state_get_value_handle = find("alq_measured_state_get_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_measured_state_get_value(MemorySegment measured, MemorySegment value) {
        try {
            return (int) alq_measured_state_get_value_handle.invokeExact(measured, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_multiplier_handle = find("alq_multiplier", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS));

    static int alq_multiplier(long numStateQubits, MemorySegment circuit) {
        try {
            return (int) alq_multiplier_handle.invokeExact(numStateQubits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_add_local_handle = find("alq_noise_model_add_local", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_noise_model_add_local(MemorySegment noise, MemorySegment gate, MemorySegment qubits, long qubitCount, MemorySegment local) {
        try {
            return (int) alq_noise_model_add_local_handle.invokeExact(noise, gate, qubits, qubitCount, local);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_free_handle = find("alq_noise_model_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_noise_model_free(MemorySegment noise) {
        try {
            alq_noise_model_free_handle.invokeExact(noise);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_new_handle = find("alq_noise_model_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_noise_model_new(MemorySegment noise) {
        try {
            return (int) alq_noise_model_new_handle.invokeExact(noise);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_bit_flip_handle = find("alq_noise_model_set_bit_flip", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_noise_model_set_bit_flip(MemorySegment noise, double chance) {
        try {
            return (int) alq_noise_model_set_bit_flip_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_depolarizing_handle = find("alq_noise_model_set_depolarizing", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_noise_model_set_depolarizing(MemorySegment noise, double chance) {
        try {
            return (int) alq_noise_model_set_depolarizing_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_depolarizing_pair_handle = find("alq_noise_model_set_depolarizing_pair", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_noise_model_set_depolarizing_pair(MemorySegment noise, double chance) {
        try {
            return (int) alq_noise_model_set_depolarizing_pair_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_depolarizing_two_qubit_handle = find("alq_noise_model_set_depolarizing_two_qubit", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_noise_model_set_depolarizing_two_qubit(MemorySegment noise, double chance) {
        try {
            return (int) alq_noise_model_set_depolarizing_two_qubit_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_phase_flip_handle = find("alq_noise_model_set_phase_flip", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_noise_model_set_phase_flip(MemorySegment noise, double chance) {
        try {
            return (int) alq_noise_model_set_phase_flip_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_readout_0_as_1_handle = find("alq_noise_model_set_readout_0_as_1", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_noise_model_set_readout_0_as_1(MemorySegment noise, double chance) {
        try {
            return (int) alq_noise_model_set_readout_0_as_1_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_readout_1_as_0_handle = find("alq_noise_model_set_readout_1_as_0", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_noise_model_set_readout_1_as_0(MemorySegment noise, double chance) {
        try {
            return (int) alq_noise_model_set_readout_1_as_0_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_noise_model_set_relaxation_handle = find("alq_noise_model_set_relaxation", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE));

    static int alq_noise_model_set_relaxation(MemorySegment noise, double t1, double t2, double gateSeconds) {
        try {
            return (int) alq_noise_model_set_relaxation_handle.invokeExact(noise, t1, t2, gateSeconds);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_optimal_num_iterations_handle = find("alq_optimal_num_iterations", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS));

    static int alq_optimal_num_iterations(long numSolutions, long numQubits, MemorySegment numIterations) {
        try {
            return (int) alq_optimal_num_iterations_handle.invokeExact(numSolutions, numQubits, numIterations);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_phase_estimation_handle = find("alq_phase_estimation", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_phase_estimation(long numEvaluationQubits, MemorySegment unitary, MemorySegment circuit) {
        try {
            return (int) alq_phase_estimation_handle.invokeExact(numEvaluationQubits, unitary, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_prepare_state_handle = find("alq_prepare_state", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_prepare_state(MemorySegment amplitudes, long amplitudeCount, MemorySegment circuit) {
        try {
            return (int) alq_prepare_state_handle.invokeExact(amplitudes, amplitudeCount, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_provider_free_handle = find("alq_provider_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_provider_free(MemorySegment provider) {
        try {
            alq_provider_free_handle.invokeExact(provider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_provider_get_backend_handle = find("alq_provider_get_backend", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_provider_get_backend(MemorySegment provider, MemorySegment name, MemorySegment backend) {
        try {
            return (int) alq_provider_get_backend_handle.invokeExact(provider, name, backend);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_provider_get_backends_handle = find("alq_provider_get_backends", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_provider_get_backends(MemorySegment provider, MemorySegment backends) {
        try {
            return (int) alq_provider_get_backends_handle.invokeExact(provider, backends);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_provider_get_for_user_handle = find("alq_provider_get_for_user", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_provider_get_for_user(MemorySegment provider, MemorySegment user, MemorySegment userProvider) {
        try {
            return (int) alq_provider_get_for_user_handle.invokeExact(provider, user, userProvider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_provider_get_job_handle = find("alq_provider_get_job", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_provider_get_job(MemorySegment provider, MemorySegment jobId, MemorySegment job) {
        try {
            return (int) alq_provider_get_job_handle.invokeExact(provider, jobId, job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_provider_new_handle = find("alq_provider_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_provider_new(MemorySegment url, MemorySegment token, MemorySegment provider) {
        try {
            return (int) alq_provider_new_handle.invokeExact(url, token, provider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_provider_new_with_key_handle = find("alq_provider_new_with_key", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int alq_provider_new_with_key(MemorySegment url, MemorySegment client, MemorySegment keyFile, MemorySegment provider) {
        try {
            return (int) alq_provider_new_with_key_handle.invokeExact(url, client, keyFile, provider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_qaoa_ansatz_handle = find("alq_qaoa_ansatz", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_qaoa_ansatz(MemorySegment costOperator, long reps, MemorySegment circuit) {
        try {
            return (int) alq_qaoa_ansatz_handle.invokeExact(costOperator, reps, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_qft_handle = find("alq_qft", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS));

    static int alq_qft(long numQubits, MemorySegment circuit) {
        try {
            return (int) alq_qft_handle.invokeExact(numQubits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_add_classical_register_handle = find("alq_quantum_circuit_add_classical_register", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_add_classical_register(MemorySegment circuit, long size, MemorySegment name) {
        try {
            return (int) alq_quantum_circuit_add_classical_register_handle.invokeExact(circuit, size, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_add_quantum_register_handle = find("alq_quantum_circuit_add_quantum_register", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_add_quantum_register(MemorySegment circuit, long size, MemorySegment name) {
        try {
            return (int) alq_quantum_circuit_add_quantum_register_handle.invokeExact(circuit, size, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_append_handle = find("alq_quantum_circuit_append", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

    static int alq_quantum_circuit_append(MemorySegment circuit, MemorySegment name, MemorySegment params, long paramCount, MemorySegment qubits, long qubitCount) {
        try {
            return (int) alq_quantum_circuit_append_handle.invokeExact(circuit, name, params, paramCount, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_append_expressions_handle = find("alq_quantum_circuit_append_expressions", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

    static int alq_quantum_circuit_append_expressions(MemorySegment circuit, MemorySegment name, MemorySegment params, long paramCount, MemorySegment qubits, long qubitCount) {
        try {
            return (int) alq_quantum_circuit_append_expressions_handle.invokeExact(circuit, name, params, paramCount, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_assign_parameters_handle = find("alq_quantum_circuit_assign_parameters", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_assign_parameters(MemorySegment circuit, MemorySegment names, long nameCount, MemorySegment values, long valueCount, MemorySegment assigned) {
        try {
            return (int) alq_quantum_circuit_assign_parameters_handle.invokeExact(circuit, names, nameCount, values, valueCount, assigned);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_barrier_handle = find("alq_quantum_circuit_barrier", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG));

    static int alq_quantum_circuit_barrier(MemorySegment circuit, MemorySegment qubits, long qubitCount) {
        try {
            return (int) alq_quantum_circuit_barrier_handle.invokeExact(circuit, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_compose_handle = find("alq_quantum_circuit_compose", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_compose(MemorySegment circuit, MemorySegment other, MemorySegment qubits, long qubitCount, MemorySegment clbits, long clbitCount, MemorySegment composed) {
        try {
            return (int) alq_quantum_circuit_compose_handle.invokeExact(circuit, other, qubits, qubitCount, clbits, clbitCount, composed);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_control_handle = find("alq_quantum_circuit_control", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_control(MemorySegment circuit, long numCtrlQubits, MemorySegment controlled) {
        try {
            return (int) alq_quantum_circuit_control_handle.invokeExact(circuit, numCtrlQubits, controlled);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_copy_handle = find("alq_quantum_circuit_copy", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_copy(MemorySegment circuit, MemorySegment copy) {
        try {
            return (int) alq_quantum_circuit_copy_handle.invokeExact(circuit, copy);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_count_ops_handle = find("alq_quantum_circuit_count_ops", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_count_ops(MemorySegment circuit, MemorySegment counts) {
        try {
            return (int) alq_quantum_circuit_count_ops_handle.invokeExact(circuit, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_delay_handle = find("alq_quantum_circuit_delay", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_delay(MemorySegment circuit, double duration, MemorySegment qubits, long qubitCount, MemorySegment unit) {
        try {
            return (int) alq_quantum_circuit_delay_handle.invokeExact(circuit, duration, qubits, qubitCount, unit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_depth_handle = find("alq_quantum_circuit_depth", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_depth(MemorySegment circuit, MemorySegment depth) {
        try {
            return (int) alq_quantum_circuit_depth_handle.invokeExact(circuit, depth);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_free_handle = find("alq_quantum_circuit_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_quantum_circuit_free(MemorySegment circuit) {
        try {
            alq_quantum_circuit_free_handle.invokeExact(circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_from_qasm_handle = find("alq_quantum_circuit_from_qasm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_from_qasm(MemorySegment qasm, MemorySegment circuit) {
        try {
            return (int) alq_quantum_circuit_from_qasm_handle.invokeExact(qasm, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_from_qasm_file_handle = find("alq_quantum_circuit_from_qasm_file", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_from_qasm_file(MemorySegment path, MemorySegment circuit) {
        try {
            return (int) alq_quantum_circuit_from_qasm_file_handle.invokeExact(path, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_get_creg_handle = find("alq_quantum_circuit_get_creg", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_get_creg(MemorySegment circuit, long index, MemorySegment creg) {
        try {
            return (int) alq_quantum_circuit_get_creg_handle.invokeExact(circuit, index, creg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_get_creg_count_handle = find("alq_quantum_circuit_get_creg_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_get_creg_count(MemorySegment circuit, MemorySegment count) {
        try {
            return (int) alq_quantum_circuit_get_creg_count_handle.invokeExact(circuit, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_get_instructions_handle = find("alq_quantum_circuit_get_instructions", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_get_instructions(MemorySegment circuit, MemorySegment instructions) {
        try {
            return (int) alq_quantum_circuit_get_instructions_handle.invokeExact(circuit, instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_get_parameter_handle = find("alq_quantum_circuit_get_parameter", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_get_parameter(MemorySegment circuit, long index, MemorySegment name) {
        try {
            return (int) alq_quantum_circuit_get_parameter_handle.invokeExact(circuit, index, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_get_parameter_count_handle = find("alq_quantum_circuit_get_parameter_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_get_parameter_count(MemorySegment circuit, MemorySegment count) {
        try {
            return (int) alq_quantum_circuit_get_parameter_count_handle.invokeExact(circuit, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_get_qreg_handle = find("alq_quantum_circuit_get_qreg", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_get_qreg(MemorySegment circuit, long index, MemorySegment qreg) {
        try {
            return (int) alq_quantum_circuit_get_qreg_handle.invokeExact(circuit, index, qreg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_get_qreg_count_handle = find("alq_quantum_circuit_get_qreg_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_get_qreg_count(MemorySegment circuit, MemorySegment count) {
        try {
            return (int) alq_quantum_circuit_get_qreg_count_handle.invokeExact(circuit, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_inverse_handle = find("alq_quantum_circuit_inverse", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_inverse(MemorySegment circuit, MemorySegment inverse) {
        try {
            return (int) alq_quantum_circuit_inverse_handle.invokeExact(circuit, inverse);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_measure_handle = find("alq_quantum_circuit_measure", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG));

    static int alq_quantum_circuit_measure(MemorySegment circuit, long qubit, long clbit) {
        try {
            return (int) alq_quantum_circuit_measure_handle.invokeExact(circuit, qubit, clbit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_measure_all_handle = find("alq_quantum_circuit_measure_all", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_quantum_circuit_measure_all(MemorySegment circuit) {
        try {
            return (int) alq_quantum_circuit_measure_all_handle.invokeExact(circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_new_handle = find("alq_quantum_circuit_new", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS));

    static int alq_quantum_circuit_new(long numQubits, long numClbits, MemorySegment circuit) {
        try {
            return (int) alq_quantum_circuit_new_handle.invokeExact(numQubits, numClbits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_num_clbits_handle = find("alq_quantum_circuit_num_clbits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_num_clbits(MemorySegment circuit, MemorySegment numClbits) {
        try {
            return (int) alq_quantum_circuit_num_clbits_handle.invokeExact(circuit, numClbits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_num_qubits_handle = find("alq_quantum_circuit_num_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_num_qubits(MemorySegment circuit, MemorySegment numQubits) {
        try {
            return (int) alq_quantum_circuit_num_qubits_handle.invokeExact(circuit, numQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_power_handle = find("alq_quantum_circuit_power", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int alq_quantum_circuit_power(MemorySegment circuit, int exponent, MemorySegment power) {
        try {
            return (int) alq_quantum_circuit_power_handle.invokeExact(circuit, exponent, power);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_reset_handle = find("alq_quantum_circuit_reset", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int alq_quantum_circuit_reset(MemorySegment circuit, long qubit) {
        try {
            return (int) alq_quantum_circuit_reset_handle.invokeExact(circuit, qubit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_size_handle = find("alq_quantum_circuit_size", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_size(MemorySegment circuit, MemorySegment size) {
        try {
            return (int) alq_quantum_circuit_size_handle.invokeExact(circuit, size);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_quantum_circuit_to_qasm_handle = find("alq_quantum_circuit_to_qasm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_quantum_circuit_to_qasm(MemorySegment circuit, MemorySegment qasm) {
        try {
            return (int) alq_quantum_circuit_to_qasm_handle.invokeExact(circuit, qasm);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_real_amplitudes_handle = find("alq_real_amplitudes", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, ADDRESS));

    static int alq_real_amplitudes(long numQubits, int entanglement, long reps, MemorySegment circuit) {
        try {
            return (int) alq_real_amplitudes_handle.invokeExact(numQubits, entanglement, reps, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_run_options_free_handle = find("alq_run_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_run_options_free(MemorySegment options) {
        try {
            alq_run_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_run_options_new_handle = find("alq_run_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_run_options_new(MemorySegment options) {
        try {
            return (int) alq_run_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_run_options_set_shots_handle = find("alq_run_options_set_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int alq_run_options_set_shots(MemorySegment options, long shots) {
        try {
            return (int) alq_run_options_set_shots_handle.invokeExact(options, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulate_handle = find("alq_simulate", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_simulate(MemorySegment circuit, MemorySegment options, MemorySegment result) {
        try {
            return (int) alq_simulate_handle.invokeExact(circuit, options, result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_options_free_handle = find("alq_simulation_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_simulation_options_free(MemorySegment options) {
        try {
            alq_simulation_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_options_new_handle = find("alq_simulation_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_simulation_options_new(MemorySegment options) {
        try {
            return (int) alq_simulation_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_options_set_max_qubits_handle = find("alq_simulation_options_set_max_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int alq_simulation_options_set_max_qubits(MemorySegment options, long maxQubits) {
        try {
            return (int) alq_simulation_options_set_max_qubits_handle.invokeExact(options, maxQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_options_set_noise_handle = find("alq_simulation_options_set_noise", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_simulation_options_set_noise(MemorySegment options, MemorySegment noise) {
        try {
            return (int) alq_simulation_options_set_noise_handle.invokeExact(options, noise);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_options_set_seed_handle = find("alq_simulation_options_set_seed", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int alq_simulation_options_set_seed(MemorySegment options, long seed) {
        try {
            return (int) alq_simulation_options_set_seed_handle.invokeExact(options, seed);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_options_set_shots_handle = find("alq_simulation_options_set_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int alq_simulation_options_set_shots(MemorySegment options, long shots) {
        try {
            return (int) alq_simulation_options_set_shots_handle.invokeExact(options, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_result_free_handle = find("alq_simulation_result_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_simulation_result_free(MemorySegment result) {
        try {
            alq_simulation_result_free_handle.invokeExact(result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_result_get_counts_handle = find("alq_simulation_result_get_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_simulation_result_get_counts(MemorySegment result, MemorySegment counts) {
        try {
            return (int) alq_simulation_result_get_counts_handle.invokeExact(result, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_result_get_seed_handle = find("alq_simulation_result_get_seed", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_simulation_result_get_seed(MemorySegment result, MemorySegment seed) {
        try {
            return (int) alq_simulation_result_get_seed_handle.invokeExact(result, seed);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_simulation_result_get_shots_handle = find("alq_simulation_result_get_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_simulation_result_get_shots(MemorySegment result, MemorySegment shots) {
        try {
            return (int) alq_simulation_result_get_shots_handle.invokeExact(result, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_sparse_pauli_op_copy_handle = find("alq_sparse_pauli_op_copy", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_sparse_pauli_op_copy(MemorySegment observable, MemorySegment copy) {
        try {
            return (int) alq_sparse_pauli_op_copy_handle.invokeExact(observable, copy);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_sparse_pauli_op_free_handle = find("alq_sparse_pauli_op_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_sparse_pauli_op_free(MemorySegment observable) {
        try {
            alq_sparse_pauli_op_free_handle.invokeExact(observable);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_sparse_pauli_op_from_list_handle = find("alq_sparse_pauli_op_from_list", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_sparse_pauli_op_from_list(MemorySegment labels, long labelCount, MemorySegment coefficients, long coefficientCount, MemorySegment observable) {
        try {
            return (int) alq_sparse_pauli_op_from_list_handle.invokeExact(labels, labelCount, coefficients, coefficientCount, observable);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_sparse_pauli_op_get_term_handle = find("alq_sparse_pauli_op_get_term", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_sparse_pauli_op_get_term(MemorySegment observable, long index, MemorySegment term) {
        try {
            return (int) alq_sparse_pauli_op_get_term_handle.invokeExact(observable, index, term);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_sparse_pauli_op_get_term_count_handle = find("alq_sparse_pauli_op_get_term_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_sparse_pauli_op_get_term_count(MemorySegment observable, MemorySegment count) {
        try {
            return (int) alq_sparse_pauli_op_get_term_count_handle.invokeExact(observable, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_sparse_pauli_op_num_qubits_handle = find("alq_sparse_pauli_op_num_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_sparse_pauli_op_num_qubits(MemorySegment observable, MemorySegment numQubits) {
        try {
            return (int) alq_sparse_pauli_op_num_qubits_handle.invokeExact(observable, numQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_evolve_handle = find("alq_statevector_evolve", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_statevector_evolve(MemorySegment statevector, MemorySegment circuit, MemorySegment evolved) {
        try {
            return (int) alq_statevector_evolve_handle.invokeExact(statevector, circuit, evolved);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_expectation_value_handle = find("alq_statevector_expectation_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_statevector_expectation_value(MemorySegment statevector, MemorySegment observable, MemorySegment value) {
        try {
            return (int) alq_statevector_expectation_value_handle.invokeExact(statevector, observable, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_free_handle = find("alq_statevector_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_statevector_free(MemorySegment statevector) {
        try {
            alq_statevector_free_handle.invokeExact(statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_from_label_handle = find("alq_statevector_from_label", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_statevector_from_label(MemorySegment label, MemorySegment statevector) {
        try {
            return (int) alq_statevector_from_label_handle.invokeExact(label, statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_get_amplitude_handle = find("alq_statevector_get_amplitude", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_statevector_get_amplitude(MemorySegment statevector, long index, MemorySegment amplitude) {
        try {
            return (int) alq_statevector_get_amplitude_handle.invokeExact(statevector, index, amplitude);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_get_amplitudes_handle = find("alq_statevector_get_amplitudes", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_statevector_get_amplitudes(MemorySegment statevector, MemorySegment amplitudes, MemorySegment amplitudeCount) {
        try {
            return (int) alq_statevector_get_amplitudes_handle.invokeExact(statevector, amplitudes, amplitudeCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_get_memory_size_handle = find("alq_statevector_get_memory_size", FunctionDescriptor.of(JAVA_LONG, ADDRESS));

    static long alq_statevector_get_memory_size(MemorySegment statevector) {
        try {
            return (long) alq_statevector_get_memory_size_handle.invokeExact(statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_get_probabilities_handle = find("alq_statevector_get_probabilities", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_statevector_get_probabilities(MemorySegment statevector, MemorySegment probabilities, MemorySegment probabilitiesCount) {
        try {
            return (int) alq_statevector_get_probabilities_handle.invokeExact(statevector, probabilities, probabilitiesCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_measure_handle = find("alq_statevector_measure", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_statevector_measure(MemorySegment statevector, MemorySegment qubits, long qubitCount, MemorySegment seed, MemorySegment measured) {
        try {
            return (int) alq_statevector_measure_handle.invokeExact(statevector, qubits, qubitCount, seed, measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_num_qubits_handle = find("alq_statevector_num_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_statevector_num_qubits(MemorySegment statevector, MemorySegment numQubits) {
        try {
            return (int) alq_statevector_num_qubits_handle.invokeExact(statevector, numQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_statevector_sample_counts_handle = find("alq_statevector_sample_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int alq_statevector_sample_counts(MemorySegment statevector, long shots, MemorySegment seed, MemorySegment counts) {
        try {
            return (int) alq_statevector_sample_counts_handle.invokeExact(statevector, shots, seed, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_svg_options_free_handle = find("alq_svg_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_svg_options_free(MemorySegment options) {
        try {
            alq_svg_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_svg_options_new_handle = find("alq_svg_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_svg_options_new(MemorySegment options) {
        try {
            return (int) alq_svg_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_svg_options_set_fold_handle = find("alq_svg_options_set_fold", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int alq_svg_options_set_fold(MemorySegment options, int fold) {
        try {
            return (int) alq_svg_options_set_fold_handle.invokeExact(options, fold);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_svg_options_set_scale_handle = find("alq_svg_options_set_scale", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int alq_svg_options_set_scale(MemorySegment options, double scale) {
        try {
            return (int) alq_svg_options_set_scale_handle.invokeExact(options, scale);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_svg_options_set_theme_handle = find("alq_svg_options_set_theme", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int alq_svg_options_set_theme(MemorySegment options, int theme) {
        try {
            return (int) alq_svg_options_set_theme_handle.invokeExact(options, theme);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_target_copy_handle = find("alq_target_copy", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_target_copy(MemorySegment target, MemorySegment copy) {
        try {
            return (int) alq_target_copy_handle.invokeExact(target, copy);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_target_free_handle = find("alq_target_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_target_free(MemorySegment target) {
        try {
            alq_target_free_handle.invokeExact(target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_target_from_device_config_handle = find("alq_target_from_device_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_target_from_device_config(MemorySegment text, MemorySegment target) {
        try {
            return (int) alq_target_from_device_config_handle.invokeExact(text, target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_target_get_coupling_handle = find("alq_target_get_coupling", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_target_get_coupling(MemorySegment target, long index, MemorySegment coupling) {
        try {
            return (int) alq_target_get_coupling_handle.invokeExact(target, index, coupling);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_target_get_coupling_count_handle = find("alq_target_get_coupling_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int alq_target_get_coupling_count(MemorySegment target, MemorySegment count) {
        try {
            return (int) alq_target_get_coupling_count_handle.invokeExact(target, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_target_get_qubits_handle = find("alq_target_get_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int alq_target_get_qubits(MemorySegment target, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) alq_target_get_qubits_handle.invokeExact(target, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_target_new_handle = find("alq_target_new", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int alq_target_new(long numQubits, MemorySegment couplings, long couplingCount, MemorySegment basisGates, long basisGateCount, MemorySegment target) {
        try {
            return (int) alq_target_new_handle.invokeExact(numQubits, couplings, couplingCount, basisGates, basisGateCount, target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_transpile_handle = find("alq_transpile", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int alq_transpile(MemorySegment circuit, MemorySegment target, MemorySegment options, MemorySegment fitted) {
        try {
            return (int) alq_transpile_handle.invokeExact(circuit, target, options, fitted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_transpile_options_free_handle = find("alq_transpile_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void alq_transpile_options_free(MemorySegment options) {
        try {
            alq_transpile_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_transpile_options_new_handle = find("alq_transpile_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int alq_transpile_options_new(MemorySegment options) {
        try {
            return (int) alq_transpile_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_transpile_options_set_initial_layout_handle = find("alq_transpile_options_set_initial_layout", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG));

    static int alq_transpile_options_set_initial_layout(MemorySegment options, MemorySegment qubits, long qubitCount) {
        try {
            return (int) alq_transpile_options_set_initial_layout_handle.invokeExact(options, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_transpile_options_set_optimization_level_handle = find("alq_transpile_options_set_optimization_level", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE));

    static int alq_transpile_options_set_optimization_level(MemorySegment options, byte level) {
        try {
            return (int) alq_transpile_options_set_optimization_level_handle.invokeExact(options, level);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle alq_transpile_options_set_should_reset_qubits_handle = find("alq_transpile_options_set_should_reset_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BOOLEAN));

    static int alq_transpile_options_set_should_reset_qubits(MemorySegment options, boolean shouldResetQubits) {
        try {
            return (int) alq_transpile_options_set_should_reset_qubits_handle.invokeExact(options, shouldResetQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }
}
