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
// Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

package qrace.tuner.generated;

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
     * The library: the file the system property `qrace.tuner.library` names, or else the one of the
     * library's name that the system finds.
     */
    private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(
        System.getProperty("qrace.tuner.library", System.mapLibraryName("qrace_tuner_ffi")), Arena.global());

    private Native() {
    }

    private static MethodHandle find(String name, FunctionDescriptor descriptor) {
        return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
    }

    private static final MethodHandle qrace_tuner_analyse_handle = find("qrace_tuner_analyse", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_tuner_analyse(MemorySegment node, MemorySegment dataset, MemorySegment element, MemorySegment fits) {
        try {
            return (int) qrace_tuner_analyse_handle.invokeExact(node, dataset, element, fits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_close_handle = find("qrace_tuner_close", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_close(MemorySegment session) {
        try {
            qrace_tuner_close_handle.invokeExact(session);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_dataset_free_handle = find("qrace_tuner_dataset_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_dataset_free(MemorySegment dataset) {
        try {
            qrace_tuner_dataset_free_handle.invokeExact(dataset);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_dataset_get_attributes_handle = find("qrace_tuner_dataset_get_attributes", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_dataset_get_attributes(MemorySegment dataset, MemorySegment attributes) {
        try {
            return (int) qrace_tuner_dataset_get_attributes_handle.invokeExact(dataset, attributes);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_dataset_get_axis_handle = find("qrace_tuner_dataset_get_axis", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_tuner_dataset_get_axis(MemorySegment dataset, long index, MemorySegment axis) {
        try {
            return (int) qrace_tuner_dataset_get_axis_handle.invokeExact(dataset, index, axis);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_dataset_get_axis_count_handle = find("qrace_tuner_dataset_get_axis_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_dataset_get_axis_count(MemorySegment dataset, MemorySegment count) {
        try {
            return (int) qrace_tuner_dataset_get_axis_count_handle.invokeExact(dataset, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_dataset_get_variable_handle = find("qrace_tuner_dataset_get_variable", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_tuner_dataset_get_variable(MemorySegment dataset, long index, MemorySegment variable) {
        try {
            return (int) qrace_tuner_dataset_get_variable_handle.invokeExact(dataset, index, variable);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_dataset_get_variable_count_handle = find("qrace_tuner_dataset_get_variable_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_dataset_get_variable_count(MemorySegment dataset, MemorySegment count) {
        try {
            return (int) qrace_tuner_dataset_get_variable_count_handle.invokeExact(dataset, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_dataset_read_handle = find("qrace_tuner_dataset_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_dataset_read(MemorySegment path, MemorySegment dataset) {
        try {
            return (int) qrace_tuner_dataset_read_handle.invokeExact(path, dataset);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_device_config_free_handle = find("qrace_tuner_device_config_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_device_config_free(MemorySegment config) {
        try {
            qrace_tuner_device_config_free_handle.invokeExact(config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_device_config_read_handle = find("qrace_tuner_device_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int qrace_tuner_device_config_read(MemorySegment text, int format, MemorySegment config) {
        try {
            return (int) qrace_tuner_device_config_read_handle.invokeExact(text, format, config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_device_config_to_json_handle = find("qrace_tuner_device_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_device_config_to_json(MemorySegment config, MemorySegment json) {
        try {
            return (int) qrace_tuner_device_config_to_json_handle.invokeExact(config, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_device_state_free_handle = find("qrace_tuner_device_state_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_device_state_free(MemorySegment state) {
        try {
            qrace_tuner_device_state_free_handle.invokeExact(state);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_device_state_read_handle = find("qrace_tuner_device_state_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int qrace_tuner_device_state_read(MemorySegment text, int format, MemorySegment state) {
        try {
            return (int) qrace_tuner_device_state_read_handle.invokeExact(text, format, state);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_device_state_to_calibration_seed_handle = find("qrace_tuner_device_state_to_calibration_seed", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_device_state_to_calibration_seed(MemorySegment state, MemorySegment toml) {
        try {
            return (int) qrace_tuner_device_state_to_calibration_seed_handle.invokeExact(state, toml);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_device_state_to_json_handle = find("qrace_tuner_device_state_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_device_state_to_json(MemorySegment state, MemorySegment json) {
        try {
            return (int) qrace_tuner_device_state_to_json_handle.invokeExact(state, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_fits_free_handle = find("qrace_tuner_fits_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_fits_free(MemorySegment fits) {
        try {
            qrace_tuner_fits_free_handle.invokeExact(fits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_fits_get_handle = find("qrace_tuner_fits_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_tuner_fits_get(MemorySegment fits, long index, MemorySegment fit) {
        try {
            return (int) qrace_tuner_fits_get_handle.invokeExact(fits, index, fit);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_fits_get_count_handle = find("qrace_tuner_fits_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_fits_get_count(MemorySegment fits, MemorySegment count) {
        try {
            return (int) qrace_tuner_fits_get_count_handle.invokeExact(fits, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_free_string_handle = find("qrace_tuner_free_string", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_free_string(MemorySegment text) {
        try {
            qrace_tuner_free_string_handle.invokeExact(text);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_get_device_file_handle = find("qrace_tuner_get_device_file", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_get_device_file(MemorySegment session, MemorySegment openpulse) {
        try {
            return (int) qrace_tuner_get_device_file_handle.invokeExact(session, openpulse);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_get_device_state_handle = find("qrace_tuner_get_device_state", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_get_device_state(MemorySegment session, MemorySegment state) {
        try {
            return (int) qrace_tuner_get_device_state_handle.invokeExact(session, state);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_hardware_config_free_handle = find("qrace_tuner_hardware_config_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_hardware_config_free(MemorySegment config) {
        try {
            qrace_tuner_hardware_config_free_handle.invokeExact(config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_hardware_config_read_handle = find("qrace_tuner_hardware_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int qrace_tuner_hardware_config_read(MemorySegment text, int format, MemorySegment config) {
        try {
            return (int) qrace_tuner_hardware_config_read_handle.invokeExact(text, format, config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_hardware_config_to_json_handle = find("qrace_tuner_hardware_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_hardware_config_to_json(MemorySegment config, MemorySegment json) {
        try {
            return (int) qrace_tuner_hardware_config_to_json_handle.invokeExact(config, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_last_error_message_handle = find("qrace_tuner_last_error_message", FunctionDescriptor.of(ADDRESS));

    static MemorySegment qrace_tuner_last_error_message() {
        try {
            return (MemorySegment) qrace_tuner_last_error_message_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_limits_free_handle = find("qrace_tuner_limits_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_limits_free(MemorySegment limits) {
        try {
            qrace_tuner_limits_free_handle.invokeExact(limits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_limits_read_handle = find("qrace_tuner_limits_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int qrace_tuner_limits_read(MemorySegment text, int format, MemorySegment limits) {
        try {
            return (int) qrace_tuner_limits_read_handle.invokeExact(text, format, limits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_limits_to_json_handle = find("qrace_tuner_limits_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_limits_to_json(MemorySegment limits, MemorySegment json) {
        try {
            return (int) qrace_tuner_limits_to_json_handle.invokeExact(limits, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_node_config_free_handle = find("qrace_tuner_node_config_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_node_config_free(MemorySegment config) {
        try {
            qrace_tuner_node_config_free_handle.invokeExact(config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_node_config_read_handle = find("qrace_tuner_node_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int qrace_tuner_node_config_read(MemorySegment text, int format, MemorySegment config) {
        try {
            return (int) qrace_tuner_node_config_read_handle.invokeExact(text, format, config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_node_config_to_json_handle = find("qrace_tuner_node_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_node_config_to_json(MemorySegment config, MemorySegment json) {
        try {
            return (int) qrace_tuner_node_config_to_json_handle.invokeExact(config, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_open_handle = find("qrace_tuner_open", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_open(MemorySegment config, MemorySegment session) {
        try {
            return (int) qrace_tuner_open_handle.invokeExact(config, session);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_run_free_handle = find("qrace_tuner_run_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_run_free(MemorySegment run) {
        try {
            qrace_tuner_run_free_handle.invokeExact(run);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_run_get_handle = find("qrace_tuner_run_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_tuner_run_get(MemorySegment run, long index, MemorySegment outcome) {
        try {
            return (int) qrace_tuner_run_get_handle.invokeExact(run, index, outcome);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_run_get_count_handle = find("qrace_tuner_run_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_run_get_count(MemorySegment run, MemorySegment count) {
        try {
            return (int) qrace_tuner_run_get_count_handle.invokeExact(run, count);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_run_get_dataset_handle = find("qrace_tuner_run_get_dataset", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_run_get_dataset(MemorySegment run, MemorySegment dataset) {
        try {
            return (int) qrace_tuner_run_get_dataset_handle.invokeExact(run, dataset);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_run_get_fits_handle = find("qrace_tuner_run_get_fits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_tuner_run_get_fits(MemorySegment run, long index, MemorySegment fits) {
        try {
            return (int) qrace_tuner_run_get_fits_handle.invokeExact(run, index, fits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_run_get_node_handle = find("qrace_tuner_run_get_node", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_run_get_node(MemorySegment run, MemorySegment node) {
        try {
            return (int) qrace_tuner_run_get_node_handle.invokeExact(run, node);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_run_node_handle = find("qrace_tuner_run_node", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_tuner_run_node(MemorySegment session, MemorySegment node, MemorySegment run) {
        try {
            return (int) qrace_tuner_run_node_handle.invokeExact(session, node, run);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_add_cluster_handle = find("qrace_tuner_session_config_add_cluster", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_tuner_session_config_add_cluster(MemorySegment config, MemorySegment name, MemorySegment address) {
        try {
            return (int) qrace_tuner_session_config_add_cluster_handle.invokeExact(config, name, address);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_add_dependency_handle = find("qrace_tuner_session_config_add_dependency", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG));

    static int qrace_tuner_session_config_add_dependency(MemorySegment config, MemorySegment node, MemorySegment nodes, long nodeCount) {
        try {
            return (int) qrace_tuner_session_config_add_dependency_handle.invokeExact(config, node, nodes, nodeCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_free_handle = find("qrace_tuner_session_config_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_session_config_free(MemorySegment config) {
        try {
            qrace_tuner_session_config_free_handle.invokeExact(config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_new_handle = find("qrace_tuner_session_config_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_tuner_session_config_new(MemorySegment qubits, long qubitCount, MemorySegment deviceConfig, MemorySegment hardwareConfig, MemorySegment config) {
        try {
            return (int) qrace_tuner_session_config_new_handle.invokeExact(qubits, qubitCount, deviceConfig, hardwareConfig, config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_set_couplers_handle = find("qrace_tuner_session_config_set_couplers", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG));

    static int qrace_tuner_session_config_set_couplers(MemorySegment config, MemorySegment couplers, long couplerCount) {
        try {
            return (int) qrace_tuner_session_config_set_couplers_handle.invokeExact(config, couplers, couplerCount);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_set_limits_handle = find("qrace_tuner_session_config_set_limits", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_session_config_set_limits(MemorySegment config, MemorySegment limits) {
        try {
            return (int) qrace_tuner_session_config_set_limits_handle.invokeExact(config, limits);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_set_node_config_handle = find("qrace_tuner_session_config_set_node_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_session_config_set_node_config(MemorySegment config, MemorySegment nodeConfig) {
        try {
            return (int) qrace_tuner_session_config_set_node_config_handle.invokeExact(config, nodeConfig);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_set_output_handle = find("qrace_tuner_session_config_set_output", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_session_config_set_output(MemorySegment config, MemorySegment output) {
        try {
            return (int) qrace_tuner_session_config_set_output_handle.invokeExact(config, output);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_set_spi_handle = find("qrace_tuner_session_config_set_spi", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_tuner_session_config_set_spi(MemorySegment config, MemorySegment spiConfig, MemorySegment spiPort) {
        try {
            return (int) qrace_tuner_session_config_set_spi_handle.invokeExact(config, spiConfig, spiPort);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_set_start_handle = find("qrace_tuner_session_config_set_start", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_session_config_set_start(MemorySegment config, MemorySegment start) {
        try {
            return (int) qrace_tuner_session_config_set_start_handle.invokeExact(config, start);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_session_config_set_timeout_handle = find("qrace_tuner_session_config_set_timeout", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

    static int qrace_tuner_session_config_set_timeout(MemorySegment config, long timeoutMs) {
        try {
            return (int) qrace_tuner_session_config_set_timeout_handle.invokeExact(config, timeoutMs);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_spi_config_free_handle = find("qrace_tuner_spi_config_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_spi_config_free(MemorySegment config) {
        try {
            qrace_tuner_spi_config_free_handle.invokeExact(config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_spi_config_read_handle = find("qrace_tuner_spi_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int qrace_tuner_spi_config_read(MemorySegment text, int format, MemorySegment config) {
        try {
            return (int) qrace_tuner_spi_config_read_handle.invokeExact(text, format, config);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_spi_config_to_json_handle = find("qrace_tuner_spi_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_spi_config_to_json(MemorySegment config, MemorySegment json) {
        try {
            return (int) qrace_tuner_spi_config_to_json_handle.invokeExact(config, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_start_nodes_handle = find("qrace_tuner_start_nodes", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

    static int qrace_tuner_start_nodes(MemorySegment session, MemorySegment nodes, long nodeCount, MemorySegment tune) {
        try {
            return (int) qrace_tuner_start_nodes_handle.invokeExact(session, nodes, nodeCount, tune);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_start_tune_handle = find("qrace_tuner_start_tune", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

    static int qrace_tuner_start_tune(MemorySegment session, MemorySegment target, MemorySegment tune) {
        try {
            return (int) qrace_tuner_start_tune_handle.invokeExact(session, target, tune);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_stop_handle = find("qrace_tuner_stop", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_stop(MemorySegment session) {
        try {
            qrace_tuner_stop_handle.invokeExact(session);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_tune_advance_handle = find("qrace_tuner_tune_advance", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_tune_advance(MemorySegment tune, MemorySegment hasEvent) {
        try {
            return (int) qrace_tuner_tune_advance_handle.invokeExact(tune, hasEvent);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_tune_end_handle = find("qrace_tuner_tune_end", FunctionDescriptor.of(JAVA_INT, ADDRESS));

    static int qrace_tuner_tune_end(MemorySegment tune) {
        try {
            return (int) qrace_tuner_tune_end_handle.invokeExact(tune);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_tune_free_handle = find("qrace_tuner_tune_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void qrace_tuner_tune_free(MemorySegment tune) {
        try {
            qrace_tuner_tune_free_handle.invokeExact(tune);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_tune_get_event_handle = find("qrace_tuner_tune_get_event", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_tune_get_event(MemorySegment tune, MemorySegment event) {
        try {
            return (int) qrace_tuner_tune_get_event_handle.invokeExact(tune, event);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle qrace_tuner_tune_get_run_handle = find("qrace_tuner_tune_get_run", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int qrace_tuner_tune_get_run(MemorySegment tune, MemorySegment run) {
        try {
            return (int) qrace_tuner_tune_get_run_handle.invokeExact(tune, run);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }
}
