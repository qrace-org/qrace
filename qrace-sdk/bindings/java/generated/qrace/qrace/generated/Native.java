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

package qrace.generated;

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
     * The library: the file the system property `qrace.library` names, or else the one of the
     * library's name that the system finds.
     */
    private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(
        System.getProperty("qrace.library", System.mapLibraryName("qrace_ffi")), Arena.global());

    private Native() {
    }

    private static MethodHandle find(String name, FunctionDescriptor descriptor) {
        return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
    }

    private static final MethodHandle qrace_adder_handle = find("qrace_adder", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS));

    static int qrace_adder(long numStateQubits, MemorySegment circuit) {
        try {
            return (int) qrace_adder_handle.invokeExact(numStateQubits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_cancel_booking_handle = find("qrace_backend_cancel_booking", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_backend_cancel_booking(MemorySegment backend, MemorySegment bookingId) {
        try {
            return (int) qrace_backend_cancel_booking_handle.invokeExact(backend, bookingId);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_change_booking_handle = find("qrace_backend_change_booking", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE));

    static int qrace_backend_change_booking(MemorySegment backend, MemorySegment bookingId, double startsAt, double endsAt) {
        try {
            return (int) qrace_backend_change_booking_handle.invokeExact(backend, bookingId, startsAt, endsAt);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_create_booking_handle = find("qrace_backend_create_booking", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

    static int qrace_backend_create_booking(MemorySegment backend, double startsAt, double endsAt, MemorySegment bookingId) {
        try {
            return (int) qrace_backend_create_booking_handle.invokeExact(backend, startsAt, endsAt, bookingId);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_free_handle = find("qrace_backend_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_backend_free(MemorySegment backend) {
        try {
            qrace_backend_free_handle.invokeExact(backend);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_get_booking_rules_handle = find("qrace_backend_get_booking_rules", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_backend_get_booking_rules(MemorySegment backend, MemorySegment rules) {
        try {
            return (int) qrace_backend_get_booking_rules_handle.invokeExact(backend, rules);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_get_bookings_handle = find("qrace_backend_get_bookings", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_backend_get_bookings(MemorySegment backend, MemorySegment bookings) {
        try {
            return (int) qrace_backend_get_bookings_handle.invokeExact(backend, bookings);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_get_info_handle = find("qrace_backend_get_info", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_backend_get_info(MemorySegment backend, MemorySegment info) {
        try {
            return (int) qrace_backend_get_info_handle.invokeExact(backend, info);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_get_my_bookings_handle = find("qrace_backend_get_my_bookings", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_backend_get_my_bookings(MemorySegment backend, MemorySegment bookings) {
        try {
            return (int) qrace_backend_get_my_bookings_handle.invokeExact(backend, bookings);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_get_target_handle = find("qrace_backend_get_target", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_backend_get_target(MemorySegment backend, MemorySegment target) {
        try {
            return (int) qrace_backend_get_target_handle.invokeExact(backend, target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backend_run_handle = find("qrace_backend_run", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_backend_run(MemorySegment backend, MemorySegment circuits, MemorySegment options, MemorySegment job) {
        try {
            return (int) qrace_backend_run_handle.invokeExact(backend, circuits, options, job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backends_free_handle = find("qrace_backends_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_backends_free(MemorySegment backends) {
        try {
            qrace_backends_free_handle.invokeExact(backends);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backends_get_backend_handle = find("qrace_backends_get_backend", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_backends_get_backend(MemorySegment backends, long index, MemorySegment backend) {
        try {
            return (int) qrace_backends_get_backend_handle.invokeExact(backends, index, backend);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_backends_get_count_handle = find("qrace_backends_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_backends_get_count(MemorySegment backends, MemorySegment count) {
        try {
            return (int) qrace_backends_get_count_handle.invokeExact(backends, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_bookings_free_handle = find("qrace_bookings_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_bookings_free(MemorySegment bookings) {
        try {
            qrace_bookings_free_handle.invokeExact(bookings);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_bookings_get_booking_handle = find("qrace_bookings_get_booking", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_bookings_get_booking(MemorySegment bookings, long index, MemorySegment booking) {
        try {
            return (int) qrace_bookings_get_booking_handle.invokeExact(bookings, index, booking);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_bookings_get_count_handle = find("qrace_bookings_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_bookings_get_count(MemorySegment bookings, MemorySegment count) {
        try {
            return (int) qrace_bookings_get_count_handle.invokeExact(bookings, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_circuits_add_handle = find("qrace_circuits_add", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_circuits_add(MemorySegment circuits, MemorySegment circuit) {
        try {
            return (int) qrace_circuits_add_handle.invokeExact(circuits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_circuits_free_handle = find("qrace_circuits_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_circuits_free(MemorySegment circuits) {
        try {
            qrace_circuits_free_handle.invokeExact(circuits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_circuits_new_handle = find("qrace_circuits_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_circuits_new(MemorySegment circuits) {
        try {
            return (int) qrace_circuits_new_handle.invokeExact(circuits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_convert_qasm2_handle = find("qrace_convert_qasm2", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_convert_qasm2(MemorySegment qasm, MemorySegment converted) {
        try {
            return (int) qrace_convert_qasm2_handle.invokeExact(qasm, converted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_counts_free_handle = find("qrace_counts_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_counts_free(MemorySegment counts) {
        try {
            qrace_counts_free_handle.invokeExact(counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_counts_from_list_handle = find("qrace_counts_from_list", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_counts_from_list(MemorySegment keys, long keyCount, MemorySegment values, long valueCount, MemorySegment counts) {
        try {
            return (int) qrace_counts_from_list_handle.invokeExact(keys, keyCount, values, valueCount, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_counts_get_handle = find("qrace_counts_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_counts_get(MemorySegment counts, long index, MemorySegment entry) {
        try {
            return (int) qrace_counts_get_handle.invokeExact(counts, index, entry);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_counts_get_count_handle = find("qrace_counts_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_counts_get_count(MemorySegment counts, MemorySegment count) {
        try {
            return (int) qrace_counts_get_count_handle.invokeExact(counts, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_handle = find("qrace_draw", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_draw(MemorySegment circuit, MemorySegment options, MemorySegment drawing) {
        try {
            return (int) qrace_draw_handle.invokeExact(circuit, options, drawing);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_histogram_of_runs_svg_handle = find("qrace_draw_histogram_of_runs_svg", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_draw_histogram_of_runs_svg(MemorySegment runs, MemorySegment options, MemorySegment svg) {
        try {
            return (int) qrace_draw_histogram_of_runs_svg_handle.invokeExact(runs, options, svg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_histogram_svg_handle = find("qrace_draw_histogram_svg", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_draw_histogram_svg(MemorySegment counts, MemorySegment options, MemorySegment svg) {
        try {
            return (int) qrace_draw_histogram_svg_handle.invokeExact(counts, options, svg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_latex_handle = find("qrace_draw_latex", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_draw_latex(MemorySegment circuit, MemorySegment options, MemorySegment latex) {
        try {
            return (int) qrace_draw_latex_handle.invokeExact(circuit, options, latex);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_options_free_handle = find("qrace_draw_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_draw_options_free(MemorySegment options) {
        try {
            qrace_draw_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_options_new_handle = find("qrace_draw_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_draw_options_new(MemorySegment options) {
        try {
            return (int) qrace_draw_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_options_set_fold_handle = find("qrace_draw_options_set_fold", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int qrace_draw_options_set_fold(MemorySegment options, int fold) {
        try {
            return (int) qrace_draw_options_set_fold_handle.invokeExact(options, fold);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_draw_svg_handle = find("qrace_draw_svg", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_draw_svg(MemorySegment circuit, MemorySegment options, MemorySegment svg) {
        try {
            return (int) qrace_draw_svg_handle.invokeExact(circuit, options, svg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_efficient_su2_handle = find("qrace_efficient_su2", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, ADDRESS));

    static int qrace_efficient_su2(long numQubits, int entanglement, long reps, MemorySegment circuit) {
        try {
            return (int) qrace_efficient_su2_handle.invokeExact(numQubits, entanglement, reps, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_estimate_expectation_value_handle = find("qrace_estimate_expectation_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_estimate_expectation_value(MemorySegment circuit, MemorySegment observable, MemorySegment options, MemorySegment value) {
        try {
            return (int) qrace_estimate_expectation_value_handle.invokeExact(circuit, observable, options, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_fitted_circuit_free_handle = find("qrace_fitted_circuit_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_fitted_circuit_free(MemorySegment fitted) {
        try {
            qrace_fitted_circuit_free_handle.invokeExact(fitted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_fitted_circuit_get_circuit_handle = find("qrace_fitted_circuit_get_circuit", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_fitted_circuit_get_circuit(MemorySegment fitted, MemorySegment circuit) {
        try {
            return (int) qrace_fitted_circuit_get_circuit_handle.invokeExact(fitted, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_fitted_circuit_get_final_layout_handle = find("qrace_fitted_circuit_get_final_layout", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_fitted_circuit_get_final_layout(MemorySegment fitted, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) qrace_fitted_circuit_get_final_layout_handle.invokeExact(fitted, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_fitted_circuit_get_initial_layout_handle = find("qrace_fitted_circuit_get_initial_layout", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_fitted_circuit_get_initial_layout(MemorySegment fitted, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) qrace_fitted_circuit_get_initial_layout_handle.invokeExact(fitted, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_format_qasm_handle = find("qrace_format_qasm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_format_qasm(MemorySegment qasm, MemorySegment formatted) {
        try {
            return (int) qrace_format_qasm_handle.invokeExact(qasm, formatted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_free_string_handle = find("qrace_free_string", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_free_string(MemorySegment text) {
        try {
            qrace_free_string_handle.invokeExact(text);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_get_counts_of_shots_handle = find("qrace_get_counts_of_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_get_counts_of_shots(MemorySegment circuit, MemorySegment measured, MemorySegment counts) {
        try {
            return (int) qrace_get_counts_of_shots_handle.invokeExact(circuit, measured, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_get_expectation_value_handle = find("qrace_get_expectation_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_get_expectation_value(MemorySegment circuit, MemorySegment observable, MemorySegment value) {
        try {
            return (int) qrace_get_expectation_value_handle.invokeExact(circuit, observable, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_get_expectation_value_of_counts_handle = find("qrace_get_expectation_value_of_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_get_expectation_value_of_counts(MemorySegment counts, MemorySegment observable, MemorySegment value) {
        try {
            return (int) qrace_get_expectation_value_of_counts_handle.invokeExact(counts, observable, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_get_gradient_handle = find("qrace_get_gradient", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_get_gradient(MemorySegment circuit, MemorySegment names, long nameCount, MemorySegment values, long valueCount, MemorySegment observable, MemorySegment gradient) {
        try {
            return (int) qrace_get_gradient_handle.invokeExact(circuit, names, nameCount, values, valueCount, observable, gradient);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_get_statevector_handle = find("qrace_get_statevector", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_get_statevector(MemorySegment circuit, MemorySegment statevector) {
        try {
            return (int) qrace_get_statevector_handle.invokeExact(circuit, statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_get_version_handle = find("qrace_get_version", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_get_version(MemorySegment version) {
        try {
            return (int) qrace_get_version_handle.invokeExact(version);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_gradient_free_handle = find("qrace_gradient_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_gradient_free(MemorySegment gradient) {
        try {
            qrace_gradient_free_handle.invokeExact(gradient);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_gradient_get_values_handle = find("qrace_gradient_get_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_gradient_get_values(MemorySegment gradient, MemorySegment values, MemorySegment valueCount) {
        try {
            return (int) qrace_gradient_get_values_handle.invokeExact(gradient, values, valueCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_grover_operator_handle = find("qrace_grover_operator", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_grover_operator(MemorySegment oracle, MemorySegment statePreparation, MemorySegment circuit) {
        try {
            return (int) qrace_grover_operator_handle.invokeExact(oracle, statePreparation, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_grover_oracle_handle = find("qrace_grover_oracle", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_grover_oracle(MemorySegment markedStates, long markedStateCount, MemorySegment circuit) {
        try {
            return (int) qrace_grover_oracle_handle.invokeExact(markedStates, markedStateCount, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_options_free_handle = find("qrace_histogram_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_histogram_options_free(MemorySegment options) {
        try {
            qrace_histogram_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_options_new_handle = find("qrace_histogram_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_histogram_options_new(MemorySegment options) {
        try {
            return (int) qrace_histogram_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_options_set_scale_handle = find("qrace_histogram_options_set_scale", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_histogram_options_set_scale(MemorySegment options, double scale) {
        try {
            return (int) qrace_histogram_options_set_scale_handle.invokeExact(options, scale);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_options_set_should_show_probabilities_handle = find("qrace_histogram_options_set_should_show_probabilities", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BOOLEAN));

    static int qrace_histogram_options_set_should_show_probabilities(MemorySegment options, boolean shouldShowProbabilities) {
        try {
            return (int) qrace_histogram_options_set_should_show_probabilities_handle.invokeExact(options, shouldShowProbabilities);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_options_set_theme_handle = find("qrace_histogram_options_set_theme", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int qrace_histogram_options_set_theme(MemorySegment options, int theme) {
        try {
            return (int) qrace_histogram_options_set_theme_handle.invokeExact(options, theme);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_runs_add_handle = find("qrace_histogram_runs_add", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_histogram_runs_add(MemorySegment runs, MemorySegment name, MemorySegment counts) {
        try {
            return (int) qrace_histogram_runs_add_handle.invokeExact(runs, name, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_runs_free_handle = find("qrace_histogram_runs_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_histogram_runs_free(MemorySegment runs) {
        try {
            qrace_histogram_runs_free_handle.invokeExact(runs);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_histogram_runs_new_handle = find("qrace_histogram_runs_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_histogram_runs_new(MemorySegment runs) {
        try {
            return (int) qrace_histogram_runs_new_handle.invokeExact(runs);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_free_handle = find("qrace_instructions_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_instructions_free(MemorySegment instructions) {
        try {
            qrace_instructions_free_handle.invokeExact(instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_clbits_handle = find("qrace_instructions_get_clbits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_instructions_get_clbits(MemorySegment instructions, long index, MemorySegment clbits, MemorySegment clbitCount) {
        try {
            return (int) qrace_instructions_get_clbits_handle.invokeExact(instructions, index, clbits, clbitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_condition_clbits_handle = find("qrace_instructions_get_condition_clbits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_instructions_get_condition_clbits(MemorySegment instructions, long index, MemorySegment clbits, MemorySegment clbitCount) {
        try {
            return (int) qrace_instructions_get_condition_clbits_handle.invokeExact(instructions, index, clbits, clbitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_condition_values_handle = find("qrace_instructions_get_condition_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_instructions_get_condition_values(MemorySegment instructions, long index, MemorySegment values, MemorySegment valueCount) {
        try {
            return (int) qrace_instructions_get_condition_values_handle.invokeExact(instructions, index, values, valueCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_count_handle = find("qrace_instructions_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_instructions_get_count(MemorySegment instructions, MemorySegment count) {
        try {
            return (int) qrace_instructions_get_count_handle.invokeExact(instructions, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_else_block_handle = find("qrace_instructions_get_else_block", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_instructions_get_else_block(MemorySegment instructions, long index, MemorySegment block) {
        try {
            return (int) qrace_instructions_get_else_block_handle.invokeExact(instructions, index, block);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_if_block_handle = find("qrace_instructions_get_if_block", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_instructions_get_if_block(MemorySegment instructions, long index, MemorySegment block) {
        try {
            return (int) qrace_instructions_get_if_block_handle.invokeExact(instructions, index, block);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_name_handle = find("qrace_instructions_get_name", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_instructions_get_name(MemorySegment instructions, long index, MemorySegment name) {
        try {
            return (int) qrace_instructions_get_name_handle.invokeExact(instructions, index, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_params_handle = find("qrace_instructions_get_params", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_instructions_get_params(MemorySegment instructions, long index, MemorySegment params, MemorySegment paramCount) {
        try {
            return (int) qrace_instructions_get_params_handle.invokeExact(instructions, index, params, paramCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_instructions_get_qubits_handle = find("qrace_instructions_get_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_instructions_get_qubits(MemorySegment instructions, long index, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) qrace_instructions_get_qubits_handle.invokeExact(instructions, index, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_cancel_handle = find("qrace_job_cancel", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_job_cancel(MemorySegment job) {
        try {
            return (int) qrace_job_cancel_handle.invokeExact(job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_data_free_handle = find("qrace_job_data_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_job_data_free(MemorySegment data) {
        try {
            qrace_job_data_free_handle.invokeExact(data);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_data_get_info_handle = find("qrace_job_data_get_info", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_data_get_info(MemorySegment data, MemorySegment info) {
        try {
            return (int) qrace_job_data_get_info_handle.invokeExact(data, info);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_data_get_measurement_handle = find("qrace_job_data_get_measurement", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_job_data_get_measurement(MemorySegment data, long index, MemorySegment measurement) {
        try {
            return (int) qrace_job_data_get_measurement_handle.invokeExact(data, index, measurement);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_data_get_points_handle = find("qrace_job_data_get_points", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_job_data_get_points(MemorySegment data, long index, MemorySegment points, MemorySegment pointCount) {
        try {
            return (int) qrace_job_data_get_points_handle.invokeExact(data, index, points, pointCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_data_read_handle = find("qrace_job_data_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_data_read(MemorySegment path, MemorySegment data) {
        try {
            return (int) qrace_job_data_read_handle.invokeExact(path, data);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_free_handle = find("qrace_job_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_job_free(MemorySegment job) {
        try {
            qrace_job_free_handle.invokeExact(job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_get_data_handle = find("qrace_job_get_data", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_get_data(MemorySegment job, MemorySegment data) {
        try {
            return (int) qrace_job_get_data_handle.invokeExact(job, data);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_get_id_handle = find("qrace_job_get_id", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_get_id(MemorySegment job, MemorySegment jobId) {
        try {
            return (int) qrace_job_get_id_handle.invokeExact(job, jobId);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_get_result_handle = find("qrace_job_get_result", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_get_result(MemorySegment job, MemorySegment result) {
        try {
            return (int) qrace_job_get_result_handle.invokeExact(job, result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_get_status_handle = find("qrace_job_get_status", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_get_status(MemorySegment job, MemorySegment jobStatus) {
        try {
            return (int) qrace_job_get_status_handle.invokeExact(job, jobStatus);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_free_handle = find("qrace_job_result_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_job_result_free(MemorySegment result) {
        try {
            qrace_job_result_free_handle.invokeExact(result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_get_circuit_count_handle = find("qrace_job_result_get_circuit_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_result_get_circuit_count(MemorySegment result, MemorySegment count) {
        try {
            return (int) qrace_job_result_get_circuit_count_handle.invokeExact(result, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_get_counts_handle = find("qrace_job_result_get_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_job_result_get_counts(MemorySegment result, long index, MemorySegment counts) {
        try {
            return (int) qrace_job_result_get_counts_handle.invokeExact(result, index, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_get_meas_level_handle = find("qrace_job_result_get_meas_level", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_result_get_meas_level(MemorySegment result, MemorySegment measLevel) {
        try {
            return (int) qrace_job_result_get_meas_level_handle.invokeExact(result, measLevel);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_get_measured_bit_count_handle = find("qrace_job_result_get_measured_bit_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_job_result_get_measured_bit_count(MemorySegment result, long index, MemorySegment count) {
        try {
            return (int) qrace_job_result_get_measured_bit_count_handle.invokeExact(result, index, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_get_memory_handle = find("qrace_job_result_get_memory", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_job_result_get_memory(MemorySegment result, long index, MemorySegment memory) {
        try {
            return (int) qrace_job_result_get_memory_handle.invokeExact(result, index, memory);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_get_points_handle = find("qrace_job_result_get_points", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_job_result_get_points(MemorySegment result, long index, long measuredBit, MemorySegment points, MemorySegment pointCount) {
        try {
            return (int) qrace_job_result_get_points_handle.invokeExact(result, index, measuredBit, points, pointCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_result_get_shots_handle = find("qrace_job_result_get_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_result_get_shots(MemorySegment result, MemorySegment shots) {
        try {
            return (int) qrace_job_result_get_shots_handle.invokeExact(result, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_save_data_handle = find("qrace_job_save_data", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_job_save_data(MemorySegment job, MemorySegment path) {
        try {
            return (int) qrace_job_save_data_handle.invokeExact(job, path);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_job_wait_handle = find("qrace_job_wait", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS));

    static int qrace_job_wait(MemorySegment job, double timeout, MemorySegment jobStatus) {
        try {
            return (int) qrace_job_wait_handle.invokeExact(job, timeout, jobStatus);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_last_error_column_handle = find("qrace_last_error_column", FunctionDescriptor.of(JAVA_INT));

    static int qrace_last_error_column() {
        try {
            return (int) qrace_last_error_column_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_last_error_line_handle = find("qrace_last_error_line", FunctionDescriptor.of(JAVA_INT));

    static int qrace_last_error_line() {
        try {
            return (int) qrace_last_error_line_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_last_error_message_handle = find("qrace_last_error_message", FunctionDescriptor.of(ADDRESS));

    static MemorySegment qrace_last_error_message() {
        try {
            return (MemorySegment) qrace_last_error_message_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_latex_options_free_handle = find("qrace_latex_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_latex_options_free(MemorySegment options) {
        try {
            qrace_latex_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_latex_options_new_handle = find("qrace_latex_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_latex_options_new(MemorySegment options) {
        try {
            return (int) qrace_latex_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_latex_options_set_fold_handle = find("qrace_latex_options_set_fold", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int qrace_latex_options_set_fold(MemorySegment options, int fold) {
        try {
            return (int) qrace_latex_options_set_fold_handle.invokeExact(options, fold);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_measured_bits_free_handle = find("qrace_measured_bits_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_measured_bits_free(MemorySegment measured) {
        try {
            qrace_measured_bits_free_handle.invokeExact(measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_measured_bits_new_handle = find("qrace_measured_bits_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_measured_bits_new(MemorySegment measured) {
        try {
            return (int) qrace_measured_bits_new_handle.invokeExact(measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_measured_bits_set_handle = find("qrace_measured_bits_set", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG));

    static int qrace_measured_bits_set(MemorySegment measured, MemorySegment name, MemorySegment values, long valueCount) {
        try {
            return (int) qrace_measured_bits_set_handle.invokeExact(measured, name, values, valueCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_measured_state_free_handle = find("qrace_measured_state_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_measured_state_free(MemorySegment measured) {
        try {
            qrace_measured_state_free_handle.invokeExact(measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_measured_state_get_statevector_handle = find("qrace_measured_state_get_statevector", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_measured_state_get_statevector(MemorySegment measured, MemorySegment statevector) {
        try {
            return (int) qrace_measured_state_get_statevector_handle.invokeExact(measured, statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_measured_state_get_value_handle = find("qrace_measured_state_get_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_measured_state_get_value(MemorySegment measured, MemorySegment value) {
        try {
            return (int) qrace_measured_state_get_value_handle.invokeExact(measured, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_multiplier_handle = find("qrace_multiplier", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS));

    static int qrace_multiplier(long numStateQubits, MemorySegment circuit) {
        try {
            return (int) qrace_multiplier_handle.invokeExact(numStateQubits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_add_local_handle = find("qrace_noise_model_add_local", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_noise_model_add_local(MemorySegment noise, MemorySegment gate, MemorySegment qubits, long qubitCount, MemorySegment local) {
        try {
            return (int) qrace_noise_model_add_local_handle.invokeExact(noise, gate, qubits, qubitCount, local);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_free_handle = find("qrace_noise_model_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_noise_model_free(MemorySegment noise) {
        try {
            qrace_noise_model_free_handle.invokeExact(noise);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_new_handle = find("qrace_noise_model_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_noise_model_new(MemorySegment noise) {
        try {
            return (int) qrace_noise_model_new_handle.invokeExact(noise);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_bit_flip_handle = find("qrace_noise_model_set_bit_flip", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_noise_model_set_bit_flip(MemorySegment noise, double chance) {
        try {
            return (int) qrace_noise_model_set_bit_flip_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_depolarizing_handle = find("qrace_noise_model_set_depolarizing", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_noise_model_set_depolarizing(MemorySegment noise, double chance) {
        try {
            return (int) qrace_noise_model_set_depolarizing_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_depolarizing_pair_handle = find("qrace_noise_model_set_depolarizing_pair", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_noise_model_set_depolarizing_pair(MemorySegment noise, double chance) {
        try {
            return (int) qrace_noise_model_set_depolarizing_pair_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_depolarizing_two_qubit_handle = find("qrace_noise_model_set_depolarizing_two_qubit", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_noise_model_set_depolarizing_two_qubit(MemorySegment noise, double chance) {
        try {
            return (int) qrace_noise_model_set_depolarizing_two_qubit_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_phase_flip_handle = find("qrace_noise_model_set_phase_flip", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_noise_model_set_phase_flip(MemorySegment noise, double chance) {
        try {
            return (int) qrace_noise_model_set_phase_flip_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_readout_0_as_1_handle = find("qrace_noise_model_set_readout_0_as_1", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_noise_model_set_readout_0_as_1(MemorySegment noise, double chance) {
        try {
            return (int) qrace_noise_model_set_readout_0_as_1_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_readout_1_as_0_handle = find("qrace_noise_model_set_readout_1_as_0", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_noise_model_set_readout_1_as_0(MemorySegment noise, double chance) {
        try {
            return (int) qrace_noise_model_set_readout_1_as_0_handle.invokeExact(noise, chance);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_noise_model_set_relaxation_handle = find("qrace_noise_model_set_relaxation", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE));

    static int qrace_noise_model_set_relaxation(MemorySegment noise, double t1, double t2, double gateSeconds) {
        try {
            return (int) qrace_noise_model_set_relaxation_handle.invokeExact(noise, t1, t2, gateSeconds);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_optimal_num_iterations_handle = find("qrace_optimal_num_iterations", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS));

    static int qrace_optimal_num_iterations(long numSolutions, long numQubits, MemorySegment numIterations) {
        try {
            return (int) qrace_optimal_num_iterations_handle.invokeExact(numSolutions, numQubits, numIterations);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_phase_estimation_handle = find("qrace_phase_estimation", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_phase_estimation(long numEvaluationQubits, MemorySegment unitary, MemorySegment circuit) {
        try {
            return (int) qrace_phase_estimation_handle.invokeExact(numEvaluationQubits, unitary, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_prepare_state_handle = find("qrace_prepare_state", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_prepare_state(MemorySegment amplitudes, long amplitudeCount, MemorySegment circuit) {
        try {
            return (int) qrace_prepare_state_handle.invokeExact(amplitudes, amplitudeCount, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_projects_free_handle = find("qrace_projects_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_projects_free(MemorySegment projects) {
        try {
            qrace_projects_free_handle.invokeExact(projects);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_projects_get_count_handle = find("qrace_projects_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_projects_get_count(MemorySegment projects, MemorySegment count) {
        try {
            return (int) qrace_projects_get_count_handle.invokeExact(projects, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_projects_get_project_handle = find("qrace_projects_get_project", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_projects_get_project(MemorySegment projects, long index, MemorySegment project) {
        try {
            return (int) qrace_projects_get_project_handle.invokeExact(projects, index, project);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_create_time_request_handle = find("qrace_provider_create_time_request", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS));

    static int qrace_provider_create_time_request(MemorySegment provider, MemorySegment projectId, double qpuSeconds, MemorySegment reason, MemorySegment requestId) {
        try {
            return (int) qrace_provider_create_time_request_handle.invokeExact(provider, projectId, qpuSeconds, reason, requestId);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_free_handle = find("qrace_provider_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_provider_free(MemorySegment provider) {
        try {
            qrace_provider_free_handle.invokeExact(provider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_get_backend_handle = find("qrace_provider_get_backend", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_provider_get_backend(MemorySegment provider, MemorySegment name, MemorySegment backend) {
        try {
            return (int) qrace_provider_get_backend_handle.invokeExact(provider, name, backend);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_get_backends_handle = find("qrace_provider_get_backends", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_provider_get_backends(MemorySegment provider, MemorySegment backends) {
        try {
            return (int) qrace_provider_get_backends_handle.invokeExact(provider, backends);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_get_for_user_handle = find("qrace_provider_get_for_user", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_provider_get_for_user(MemorySegment provider, MemorySegment user, MemorySegment userProvider) {
        try {
            return (int) qrace_provider_get_for_user_handle.invokeExact(provider, user, userProvider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_get_job_handle = find("qrace_provider_get_job", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_provider_get_job(MemorySegment provider, MemorySegment jobId, MemorySegment job) {
        try {
            return (int) qrace_provider_get_job_handle.invokeExact(provider, jobId, job);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_get_projects_handle = find("qrace_provider_get_projects", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_provider_get_projects(MemorySegment provider, MemorySegment projects) {
        try {
            return (int) qrace_provider_get_projects_handle.invokeExact(provider, projects);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_get_requests_handle = find("qrace_provider_get_requests", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_provider_get_requests(MemorySegment provider, MemorySegment requests) {
        try {
            return (int) qrace_provider_get_requests_handle.invokeExact(provider, requests);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_new_handle = find("qrace_provider_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_provider_new(MemorySegment url, MemorySegment token, MemorySegment provider) {
        try {
            return (int) qrace_provider_new_handle.invokeExact(url, token, provider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_provider_new_with_key_handle = find("qrace_provider_new_with_key", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_provider_new_with_key(MemorySegment url, MemorySegment client, MemorySegment keyFile, MemorySegment provider) {
        try {
            return (int) qrace_provider_new_with_key_handle.invokeExact(url, client, keyFile, provider);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_qaoa_ansatz_handle = find("qrace_qaoa_ansatz", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_qaoa_ansatz(MemorySegment costOperator, long reps, MemorySegment circuit) {
        try {
            return (int) qrace_qaoa_ansatz_handle.invokeExact(costOperator, reps, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_qft_handle = find("qrace_qft", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS));

    static int qrace_qft(long numQubits, MemorySegment circuit) {
        try {
            return (int) qrace_qft_handle.invokeExact(numQubits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_add_classical_register_handle = find("qrace_quantum_circuit_add_classical_register", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_add_classical_register(MemorySegment circuit, long size, MemorySegment name) {
        try {
            return (int) qrace_quantum_circuit_add_classical_register_handle.invokeExact(circuit, size, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_add_quantum_register_handle = find("qrace_quantum_circuit_add_quantum_register", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_add_quantum_register(MemorySegment circuit, long size, MemorySegment name) {
        try {
            return (int) qrace_quantum_circuit_add_quantum_register_handle.invokeExact(circuit, size, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_append_handle = find("qrace_quantum_circuit_append", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

    static int qrace_quantum_circuit_append(MemorySegment circuit, MemorySegment name, MemorySegment params, long paramCount, MemorySegment qubits, long qubitCount) {
        try {
            return (int) qrace_quantum_circuit_append_handle.invokeExact(circuit, name, params, paramCount, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_append_expressions_handle = find("qrace_quantum_circuit_append_expressions", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

    static int qrace_quantum_circuit_append_expressions(MemorySegment circuit, MemorySegment name, MemorySegment params, long paramCount, MemorySegment qubits, long qubitCount) {
        try {
            return (int) qrace_quantum_circuit_append_expressions_handle.invokeExact(circuit, name, params, paramCount, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_assign_parameters_handle = find("qrace_quantum_circuit_assign_parameters", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_assign_parameters(MemorySegment circuit, MemorySegment names, long nameCount, MemorySegment values, long valueCount, MemorySegment assigned) {
        try {
            return (int) qrace_quantum_circuit_assign_parameters_handle.invokeExact(circuit, names, nameCount, values, valueCount, assigned);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_barrier_handle = find("qrace_quantum_circuit_barrier", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG));

    static int qrace_quantum_circuit_barrier(MemorySegment circuit, MemorySegment qubits, long qubitCount) {
        try {
            return (int) qrace_quantum_circuit_barrier_handle.invokeExact(circuit, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_compose_handle = find("qrace_quantum_circuit_compose", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_compose(MemorySegment circuit, MemorySegment other, MemorySegment qubits, long qubitCount, MemorySegment clbits, long clbitCount, MemorySegment composed) {
        try {
            return (int) qrace_quantum_circuit_compose_handle.invokeExact(circuit, other, qubits, qubitCount, clbits, clbitCount, composed);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_control_handle = find("qrace_quantum_circuit_control", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_control(MemorySegment circuit, long numCtrlQubits, MemorySegment controlled) {
        try {
            return (int) qrace_quantum_circuit_control_handle.invokeExact(circuit, numCtrlQubits, controlled);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_copy_handle = find("qrace_quantum_circuit_copy", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_copy(MemorySegment circuit, MemorySegment copy) {
        try {
            return (int) qrace_quantum_circuit_copy_handle.invokeExact(circuit, copy);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_count_ops_handle = find("qrace_quantum_circuit_count_ops", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_count_ops(MemorySegment circuit, MemorySegment counts) {
        try {
            return (int) qrace_quantum_circuit_count_ops_handle.invokeExact(circuit, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_delay_handle = find("qrace_quantum_circuit_delay", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_delay(MemorySegment circuit, double duration, MemorySegment qubits, long qubitCount, MemorySegment unit) {
        try {
            return (int) qrace_quantum_circuit_delay_handle.invokeExact(circuit, duration, qubits, qubitCount, unit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_depth_handle = find("qrace_quantum_circuit_depth", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_depth(MemorySegment circuit, MemorySegment depth) {
        try {
            return (int) qrace_quantum_circuit_depth_handle.invokeExact(circuit, depth);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_free_handle = find("qrace_quantum_circuit_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_quantum_circuit_free(MemorySegment circuit) {
        try {
            qrace_quantum_circuit_free_handle.invokeExact(circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_from_qasm_handle = find("qrace_quantum_circuit_from_qasm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_from_qasm(MemorySegment qasm, MemorySegment circuit) {
        try {
            return (int) qrace_quantum_circuit_from_qasm_handle.invokeExact(qasm, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_from_qasm_file_handle = find("qrace_quantum_circuit_from_qasm_file", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_from_qasm_file(MemorySegment path, MemorySegment circuit) {
        try {
            return (int) qrace_quantum_circuit_from_qasm_file_handle.invokeExact(path, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_get_creg_handle = find("qrace_quantum_circuit_get_creg", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_get_creg(MemorySegment circuit, long index, MemorySegment creg) {
        try {
            return (int) qrace_quantum_circuit_get_creg_handle.invokeExact(circuit, index, creg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_get_creg_count_handle = find("qrace_quantum_circuit_get_creg_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_get_creg_count(MemorySegment circuit, MemorySegment count) {
        try {
            return (int) qrace_quantum_circuit_get_creg_count_handle.invokeExact(circuit, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_get_instructions_handle = find("qrace_quantum_circuit_get_instructions", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_get_instructions(MemorySegment circuit, MemorySegment instructions) {
        try {
            return (int) qrace_quantum_circuit_get_instructions_handle.invokeExact(circuit, instructions);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_get_parameter_handle = find("qrace_quantum_circuit_get_parameter", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_get_parameter(MemorySegment circuit, long index, MemorySegment name) {
        try {
            return (int) qrace_quantum_circuit_get_parameter_handle.invokeExact(circuit, index, name);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_get_parameter_count_handle = find("qrace_quantum_circuit_get_parameter_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_get_parameter_count(MemorySegment circuit, MemorySegment count) {
        try {
            return (int) qrace_quantum_circuit_get_parameter_count_handle.invokeExact(circuit, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_get_qreg_handle = find("qrace_quantum_circuit_get_qreg", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_get_qreg(MemorySegment circuit, long index, MemorySegment qreg) {
        try {
            return (int) qrace_quantum_circuit_get_qreg_handle.invokeExact(circuit, index, qreg);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_get_qreg_count_handle = find("qrace_quantum_circuit_get_qreg_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_get_qreg_count(MemorySegment circuit, MemorySegment count) {
        try {
            return (int) qrace_quantum_circuit_get_qreg_count_handle.invokeExact(circuit, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_inverse_handle = find("qrace_quantum_circuit_inverse", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_inverse(MemorySegment circuit, MemorySegment inverse) {
        try {
            return (int) qrace_quantum_circuit_inverse_handle.invokeExact(circuit, inverse);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_measure_handle = find("qrace_quantum_circuit_measure", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, JAVA_LONG));

    static int qrace_quantum_circuit_measure(MemorySegment circuit, long qubit, long clbit) {
        try {
            return (int) qrace_quantum_circuit_measure_handle.invokeExact(circuit, qubit, clbit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_measure_all_handle = find("qrace_quantum_circuit_measure_all", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_quantum_circuit_measure_all(MemorySegment circuit) {
        try {
            return (int) qrace_quantum_circuit_measure_all_handle.invokeExact(circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_new_handle = find("qrace_quantum_circuit_new", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_LONG, ADDRESS));

    static int qrace_quantum_circuit_new(long numQubits, long numClbits, MemorySegment circuit) {
        try {
            return (int) qrace_quantum_circuit_new_handle.invokeExact(numQubits, numClbits, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_num_clbits_handle = find("qrace_quantum_circuit_num_clbits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_num_clbits(MemorySegment circuit, MemorySegment numClbits) {
        try {
            return (int) qrace_quantum_circuit_num_clbits_handle.invokeExact(circuit, numClbits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_num_qubits_handle = find("qrace_quantum_circuit_num_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_num_qubits(MemorySegment circuit, MemorySegment numQubits) {
        try {
            return (int) qrace_quantum_circuit_num_qubits_handle.invokeExact(circuit, numQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_power_handle = find("qrace_quantum_circuit_power", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int qrace_quantum_circuit_power(MemorySegment circuit, int exponent, MemorySegment power) {
        try {
            return (int) qrace_quantum_circuit_power_handle.invokeExact(circuit, exponent, power);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_reset_handle = find("qrace_quantum_circuit_reset", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int qrace_quantum_circuit_reset(MemorySegment circuit, long qubit) {
        try {
            return (int) qrace_quantum_circuit_reset_handle.invokeExact(circuit, qubit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_size_handle = find("qrace_quantum_circuit_size", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_size(MemorySegment circuit, MemorySegment size) {
        try {
            return (int) qrace_quantum_circuit_size_handle.invokeExact(circuit, size);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_quantum_circuit_to_qasm_handle = find("qrace_quantum_circuit_to_qasm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_quantum_circuit_to_qasm(MemorySegment circuit, MemorySegment qasm) {
        try {
            return (int) qrace_quantum_circuit_to_qasm_handle.invokeExact(circuit, qasm);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_real_amplitudes_handle = find("qrace_real_amplitudes", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, JAVA_INT, JAVA_LONG, ADDRESS));

    static int qrace_real_amplitudes(long numQubits, int entanglement, long reps, MemorySegment circuit) {
        try {
            return (int) qrace_real_amplitudes_handle.invokeExact(numQubits, entanglement, reps, circuit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_requests_free_handle = find("qrace_requests_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_requests_free(MemorySegment requests) {
        try {
            qrace_requests_free_handle.invokeExact(requests);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_requests_get_count_handle = find("qrace_requests_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_requests_get_count(MemorySegment requests, MemorySegment count) {
        try {
            return (int) qrace_requests_get_count_handle.invokeExact(requests, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_requests_get_request_handle = find("qrace_requests_get_request", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_requests_get_request(MemorySegment requests, long index, MemorySegment request) {
        try {
            return (int) qrace_requests_get_request_handle.invokeExact(requests, index, request);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_run_options_free_handle = find("qrace_run_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_run_options_free(MemorySegment options) {
        try {
            qrace_run_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_run_options_new_handle = find("qrace_run_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_run_options_new(MemorySegment options) {
        try {
            return (int) qrace_run_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_run_options_set_meas_level_handle = find("qrace_run_options_set_meas_level", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int qrace_run_options_set_meas_level(MemorySegment options, int measLevel) {
        try {
            return (int) qrace_run_options_set_meas_level_handle.invokeExact(options, measLevel);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_run_options_set_meas_return_handle = find("qrace_run_options_set_meas_return", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int qrace_run_options_set_meas_return(MemorySegment options, int measReturn) {
        try {
            return (int) qrace_run_options_set_meas_return_handle.invokeExact(options, measReturn);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_run_options_set_project_id_handle = find("qrace_run_options_set_project_id", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_run_options_set_project_id(MemorySegment options, MemorySegment projectId) {
        try {
            return (int) qrace_run_options_set_project_id_handle.invokeExact(options, projectId);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_run_options_set_shots_handle = find("qrace_run_options_set_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int qrace_run_options_set_shots(MemorySegment options, long shots) {
        try {
            return (int) qrace_run_options_set_shots_handle.invokeExact(options, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulate_handle = find("qrace_simulate", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_simulate(MemorySegment circuit, MemorySegment options, MemorySegment result) {
        try {
            return (int) qrace_simulate_handle.invokeExact(circuit, options, result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_options_free_handle = find("qrace_simulation_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_simulation_options_free(MemorySegment options) {
        try {
            qrace_simulation_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_options_new_handle = find("qrace_simulation_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_simulation_options_new(MemorySegment options) {
        try {
            return (int) qrace_simulation_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_options_set_max_qubits_handle = find("qrace_simulation_options_set_max_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int qrace_simulation_options_set_max_qubits(MemorySegment options, long maxQubits) {
        try {
            return (int) qrace_simulation_options_set_max_qubits_handle.invokeExact(options, maxQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_options_set_noise_handle = find("qrace_simulation_options_set_noise", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_simulation_options_set_noise(MemorySegment options, MemorySegment noise) {
        try {
            return (int) qrace_simulation_options_set_noise_handle.invokeExact(options, noise);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_options_set_seed_handle = find("qrace_simulation_options_set_seed", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int qrace_simulation_options_set_seed(MemorySegment options, long seed) {
        try {
            return (int) qrace_simulation_options_set_seed_handle.invokeExact(options, seed);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_options_set_shots_handle = find("qrace_simulation_options_set_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int qrace_simulation_options_set_shots(MemorySegment options, long shots) {
        try {
            return (int) qrace_simulation_options_set_shots_handle.invokeExact(options, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_result_free_handle = find("qrace_simulation_result_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_simulation_result_free(MemorySegment result) {
        try {
            qrace_simulation_result_free_handle.invokeExact(result);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_result_get_counts_handle = find("qrace_simulation_result_get_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_simulation_result_get_counts(MemorySegment result, MemorySegment counts) {
        try {
            return (int) qrace_simulation_result_get_counts_handle.invokeExact(result, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_result_get_seed_handle = find("qrace_simulation_result_get_seed", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_simulation_result_get_seed(MemorySegment result, MemorySegment seed) {
        try {
            return (int) qrace_simulation_result_get_seed_handle.invokeExact(result, seed);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_simulation_result_get_shots_handle = find("qrace_simulation_result_get_shots", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_simulation_result_get_shots(MemorySegment result, MemorySegment shots) {
        try {
            return (int) qrace_simulation_result_get_shots_handle.invokeExact(result, shots);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_sparse_pauli_op_copy_handle = find("qrace_sparse_pauli_op_copy", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_sparse_pauli_op_copy(MemorySegment observable, MemorySegment copy) {
        try {
            return (int) qrace_sparse_pauli_op_copy_handle.invokeExact(observable, copy);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_sparse_pauli_op_free_handle = find("qrace_sparse_pauli_op_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_sparse_pauli_op_free(MemorySegment observable) {
        try {
            qrace_sparse_pauli_op_free_handle.invokeExact(observable);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_sparse_pauli_op_from_list_handle = find("qrace_sparse_pauli_op_from_list", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_sparse_pauli_op_from_list(MemorySegment labels, long labelCount, MemorySegment coefficients, long coefficientCount, MemorySegment observable) {
        try {
            return (int) qrace_sparse_pauli_op_from_list_handle.invokeExact(labels, labelCount, coefficients, coefficientCount, observable);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_sparse_pauli_op_get_term_handle = find("qrace_sparse_pauli_op_get_term", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_sparse_pauli_op_get_term(MemorySegment observable, long index, MemorySegment term) {
        try {
            return (int) qrace_sparse_pauli_op_get_term_handle.invokeExact(observable, index, term);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_sparse_pauli_op_get_term_count_handle = find("qrace_sparse_pauli_op_get_term_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_sparse_pauli_op_get_term_count(MemorySegment observable, MemorySegment count) {
        try {
            return (int) qrace_sparse_pauli_op_get_term_count_handle.invokeExact(observable, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_sparse_pauli_op_num_qubits_handle = find("qrace_sparse_pauli_op_num_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_sparse_pauli_op_num_qubits(MemorySegment observable, MemorySegment numQubits) {
        try {
            return (int) qrace_sparse_pauli_op_num_qubits_handle.invokeExact(observable, numQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_evolve_handle = find("qrace_statevector_evolve", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_statevector_evolve(MemorySegment statevector, MemorySegment circuit, MemorySegment evolved) {
        try {
            return (int) qrace_statevector_evolve_handle.invokeExact(statevector, circuit, evolved);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_expectation_value_handle = find("qrace_statevector_expectation_value", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_statevector_expectation_value(MemorySegment statevector, MemorySegment observable, MemorySegment value) {
        try {
            return (int) qrace_statevector_expectation_value_handle.invokeExact(statevector, observable, value);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_free_handle = find("qrace_statevector_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_statevector_free(MemorySegment statevector) {
        try {
            qrace_statevector_free_handle.invokeExact(statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_from_label_handle = find("qrace_statevector_from_label", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_statevector_from_label(MemorySegment label, MemorySegment statevector) {
        try {
            return (int) qrace_statevector_from_label_handle.invokeExact(label, statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_get_amplitude_handle = find("qrace_statevector_get_amplitude", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_statevector_get_amplitude(MemorySegment statevector, long index, MemorySegment amplitude) {
        try {
            return (int) qrace_statevector_get_amplitude_handle.invokeExact(statevector, index, amplitude);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_get_amplitudes_handle = find("qrace_statevector_get_amplitudes", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_statevector_get_amplitudes(MemorySegment statevector, MemorySegment amplitudes, MemorySegment amplitudeCount) {
        try {
            return (int) qrace_statevector_get_amplitudes_handle.invokeExact(statevector, amplitudes, amplitudeCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_get_memory_size_handle = find("qrace_statevector_get_memory_size", FunctionDescriptor.of(JAVA_LONG, ADDRESS));

    static long qrace_statevector_get_memory_size(MemorySegment statevector) {
        try {
            return (long) qrace_statevector_get_memory_size_handle.invokeExact(statevector);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_get_probabilities_handle = find("qrace_statevector_get_probabilities", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_statevector_get_probabilities(MemorySegment statevector, MemorySegment probabilities, MemorySegment probabilitiesCount) {
        try {
            return (int) qrace_statevector_get_probabilities_handle.invokeExact(statevector, probabilities, probabilitiesCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_measure_handle = find("qrace_statevector_measure", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_statevector_measure(MemorySegment statevector, MemorySegment qubits, long qubitCount, MemorySegment seed, MemorySegment measured) {
        try {
            return (int) qrace_statevector_measure_handle.invokeExact(statevector, qubits, qubitCount, seed, measured);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_num_qubits_handle = find("qrace_statevector_num_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_statevector_num_qubits(MemorySegment statevector, MemorySegment numQubits) {
        try {
            return (int) qrace_statevector_num_qubits_handle.invokeExact(statevector, numQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_statevector_sample_counts_handle = find("qrace_statevector_sample_counts", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

    static int qrace_statevector_sample_counts(MemorySegment statevector, long shots, MemorySegment seed, MemorySegment counts) {
        try {
            return (int) qrace_statevector_sample_counts_handle.invokeExact(statevector, shots, seed, counts);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_svg_options_free_handle = find("qrace_svg_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_svg_options_free(MemorySegment options) {
        try {
            qrace_svg_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_svg_options_new_handle = find("qrace_svg_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_svg_options_new(MemorySegment options) {
        try {
            return (int) qrace_svg_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_svg_options_set_fold_handle = find("qrace_svg_options_set_fold", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int qrace_svg_options_set_fold(MemorySegment options, int fold) {
        try {
            return (int) qrace_svg_options_set_fold_handle.invokeExact(options, fold);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_svg_options_set_scale_handle = find("qrace_svg_options_set_scale", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_svg_options_set_scale(MemorySegment options, double scale) {
        try {
            return (int) qrace_svg_options_set_scale_handle.invokeExact(options, scale);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_svg_options_set_theme_handle = find("qrace_svg_options_set_theme", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

    static int qrace_svg_options_set_theme(MemorySegment options, int theme) {
        try {
            return (int) qrace_svg_options_set_theme_handle.invokeExact(options, theme);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_svg_options_set_width_handle = find("qrace_svg_options_set_width", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

    static int qrace_svg_options_set_width(MemorySegment options, double width) {
        try {
            return (int) qrace_svg_options_set_width_handle.invokeExact(options, width);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_target_copy_handle = find("qrace_target_copy", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_target_copy(MemorySegment target, MemorySegment copy) {
        try {
            return (int) qrace_target_copy_handle.invokeExact(target, copy);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_target_free_handle = find("qrace_target_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_target_free(MemorySegment target) {
        try {
            qrace_target_free_handle.invokeExact(target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_target_from_device_config_handle = find("qrace_target_from_device_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_target_from_device_config(MemorySegment text, MemorySegment target) {
        try {
            return (int) qrace_target_from_device_config_handle.invokeExact(text, target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_target_get_coupling_handle = find("qrace_target_get_coupling", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_target_get_coupling(MemorySegment target, long index, MemorySegment coupling) {
        try {
            return (int) qrace_target_get_coupling_handle.invokeExact(target, index, coupling);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_target_get_coupling_count_handle = find("qrace_target_get_coupling_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_target_get_coupling_count(MemorySegment target, MemorySegment count) {
        try {
            return (int) qrace_target_get_coupling_count_handle.invokeExact(target, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_target_get_qubits_handle = find("qrace_target_get_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_target_get_qubits(MemorySegment target, MemorySegment qubits, MemorySegment qubitCount) {
        try {
            return (int) qrace_target_get_qubits_handle.invokeExact(target, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_target_new_handle = find("qrace_target_new", FunctionDescriptor.of(JAVA_INT, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_target_new(long numQubits, MemorySegment couplings, long couplingCount, MemorySegment basisGates, long basisGateCount, MemorySegment target) {
        try {
            return (int) qrace_target_new_handle.invokeExact(numQubits, couplings, couplingCount, basisGates, basisGateCount, target);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_transpile_handle = find("qrace_transpile", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_transpile(MemorySegment circuit, MemorySegment target, MemorySegment options, MemorySegment fitted) {
        try {
            return (int) qrace_transpile_handle.invokeExact(circuit, target, options, fitted);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_transpile_options_free_handle = find("qrace_transpile_options_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_transpile_options_free(MemorySegment options) {
        try {
            qrace_transpile_options_free_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_transpile_options_new_handle = find("qrace_transpile_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_transpile_options_new(MemorySegment options) {
        try {
            return (int) qrace_transpile_options_new_handle.invokeExact(options);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_transpile_options_set_initial_layout_handle = find("qrace_transpile_options_set_initial_layout", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG));

    static int qrace_transpile_options_set_initial_layout(MemorySegment options, MemorySegment qubits, long qubitCount) {
        try {
            return (int) qrace_transpile_options_set_initial_layout_handle.invokeExact(options, qubits, qubitCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_transpile_options_set_optimization_level_handle = find("qrace_transpile_options_set_optimization_level", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE));

    static int qrace_transpile_options_set_optimization_level(MemorySegment options, byte level) {
        try {
            return (int) qrace_transpile_options_set_optimization_level_handle.invokeExact(options, level);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_transpile_options_set_should_reset_qubits_handle = find("qrace_transpile_options_set_should_reset_qubits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BOOLEAN));

    static int qrace_transpile_options_set_should_reset_qubits(MemorySegment options, boolean shouldResetQubits) {
        try {
            return (int) qrace_transpile_options_set_should_reset_qubits_handle.invokeExact(options, shouldResetQubits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }
}
