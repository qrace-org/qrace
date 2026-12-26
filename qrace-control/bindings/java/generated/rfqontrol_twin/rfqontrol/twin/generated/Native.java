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
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

package rfqontrol.twin.generated;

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
     * The library: the file the system property `rfqontrol.twin.library` names, or else the one of the
     * library's name that the system finds.
     */
    private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(
        System.getProperty("rfqontrol.twin.library", System.mapLibraryName("rfqontrol_twin_ffi")), Arena.global());

    private Native() {
    }

    private static MethodHandle find(String name, FunctionDescriptor descriptor) {
        return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
    }

    private static final MethodHandle rfq_twin_chip_free_handle = find("rfq_twin_chip_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_twin_chip_free(MemorySegment chip) {
        try {
            rfq_twin_chip_free_handle.invokeExact(chip);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_chip_get_values_handle = find("rfq_twin_chip_get_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_twin_chip_get_values(MemorySegment chip, MemorySegment values) {
        try {
            return (int) rfq_twin_chip_get_values_handle.invokeExact(chip, values);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_chip_new_handle = find("rfq_twin_chip_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_twin_chip_new(MemorySegment values, MemorySegment chip) {
        try {
            return (int) rfq_twin_chip_new_handle.invokeExact(values, chip);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_chip_read_handle = find("rfq_twin_chip_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_twin_chip_read(MemorySegment text, int format, MemorySegment chip) {
        try {
            return (int) rfq_twin_chip_read_handle.invokeExact(text, format, chip);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_chip_to_json_handle = find("rfq_twin_chip_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_twin_chip_to_json(MemorySegment chip, MemorySegment json) {
        try {
            return (int) rfq_twin_chip_to_json_handle.invokeExact(chip, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_free_string_handle = find("rfq_twin_free_string", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_twin_free_string(MemorySegment text) {
        try {
            rfq_twin_free_string_handle.invokeExact(text);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_get_addresses_handle = find("rfq_twin_get_addresses", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_twin_get_addresses(MemorySegment twin, MemorySegment addresses) {
        try {
            return (int) rfq_twin_get_addresses_handle.invokeExact(twin, addresses);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_last_error_message_handle = find("rfq_twin_last_error_message", FunctionDescriptor.of(ADDRESS));

    static MemorySegment rfq_twin_last_error_message() {
        try {
            return (MemorySegment) rfq_twin_last_error_message_handle.invokeExact();
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_start_handle = find("rfq_twin_start", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

    static int rfq_twin_start(MemorySegment chip, MemorySegment wiring, MemorySegment options, MemorySegment twin) {
        try {
            return (int) rfq_twin_start_handle.invokeExact(chip, wiring, options, twin);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_stop_handle = find("rfq_twin_stop", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_twin_stop(MemorySegment twin) {
        try {
            rfq_twin_stop_handle.invokeExact(twin);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_wiring_free_handle = find("rfq_twin_wiring_free", FunctionDescriptor.ofVoid(ADDRESS));

    static void rfq_twin_wiring_free(MemorySegment wiring) {
        try {
            rfq_twin_wiring_free_handle.invokeExact(wiring);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_wiring_get_values_handle = find("rfq_twin_wiring_get_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_twin_wiring_get_values(MemorySegment wiring, MemorySegment values) {
        try {
            return (int) rfq_twin_wiring_get_values_handle.invokeExact(wiring, values);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_wiring_new_handle = find("rfq_twin_wiring_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_twin_wiring_new(MemorySegment values, MemorySegment wiring) {
        try {
            return (int) rfq_twin_wiring_new_handle.invokeExact(values, wiring);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_wiring_read_handle = find("rfq_twin_wiring_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

    static int rfq_twin_wiring_read(MemorySegment text, int format, MemorySegment wiring) {
        try {
            return (int) rfq_twin_wiring_read_handle.invokeExact(text, format, wiring);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }

    private static final MethodHandle rfq_twin_wiring_to_json_handle = find("rfq_twin_wiring_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

    static int rfq_twin_wiring_to_json(MemorySegment wiring, MemorySegment json) {
        try {
            return (int) rfq_twin_wiring_to_json_handle.invokeExact(wiring, json);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException(error);
        }
    }
}
