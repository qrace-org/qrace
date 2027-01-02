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

package qrace.control;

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
import java.lang.ref.Cleaner;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.concurrent.atomic.AtomicLong;
import java.util.concurrent.locks.ReentrantLock;

/** The generated layer of qrace_control, which only this package sees. */
final class QraceControlLayer {
    private QraceControlLayer() {}

    /** What the generated functions share: text, arrays and the handles a call holds. */
    @SuppressWarnings("restricted")
    static final class Memory {
        private Memory() {
        }

        /** The byte C reads as a number from 0 to 255. */
        static byte toU8(int value) {
            return (byte) checkRange(value, 0xFFL);
        }

        /** The two bytes C reads as a number from 0 to 65535. */
        static short toU16(int value) {
            return (short) checkRange(value, 0xFFFFL);
        }

        /** The four bytes C reads as a number from 0 to 4294967295. */
        static int toU32(long value) {
            return (int) checkRange(value, 0xFFFFFFFFL);
        }

        private static long checkRange(long value, long largest) {
            if (value < 0 || value > largest) {
                throw new IllegalArgumentException(value + " is not from 0 to " + largest);
            }
            return value;
        }

        /** A copy of the text that C reads, or null for none. It lives as long as the arena. */
        static MemorySegment text(Arena arena, String text) {
            return text == null ? MemorySegment.NULL : arena.allocateFrom(text);
        }

        /** The text C keeps at a pointer, or null for none. */
        static String readText(MemorySegment pointer) {
            return isNull(pointer) ? null : pointer.reinterpret(Long.MAX_VALUE).getString(0);
        }

        static boolean isNull(MemorySegment pointer) {
            return pointer.address() == 0;
        }

        /** Room for `count` values, or null for none: an empty array is passed as null. */
        static MemorySegment allocate(Arena arena, long size, long alignment, int count) {
            return count == 0 ? MemorySegment.NULL : arena.allocate(size * count, alignment);
        }

        /** The memory of `bytes` bytes that C keeps at a pointer. */
        static MemorySegment view(MemorySegment pointer, long bytes) {
            return bytes == 0 ? pointer : pointer.reinterpret(bytes);
        }

        /** How many values an array C gave holds: none if its pointer is null. */
        static int count(MemorySegment pointer, long count) {
            return isNull(pointer) ? 0 : Math.toIntExact(count);
        }

        /**
         * The one length of the arrays that share it. An empty array is left out, so only those
         * with values must be as long as each other.
         */
        static long length(String name, int... lengths) {
            int longest = 0;
            for (int length : lengths) {
                longest = Math.max(longest, length);
            }
            for (int length : lengths) {
                if (length != 0 && length != longest) {
                    throw new IllegalArgumentException(
                        "the arrays counted by " + name + " have " + length + " and " + longest + " values");
                }
            }
            return longest;
        }

        /** Refuses an array that does not fit the place C has for it. */
        static void checkSize(String name, int length, int size, boolean isExact) {
            if (length > size || (isExact && length != size)) {
                String wanted = isExact ? "exactly " : "at most ";
                throw new IllegalArgumentException(name + " takes " + wanted + size + " values, not " + length);
            }
        }

        /**
         * The handles a call holds, so that none is freed or used by another call while the library
         * reads it. The call waits for its turn with each in the order of their numbers, whatever
         * the order it was passed them in: two calls that took the same two handles in opposite
         * orders would wait for each other without end.
         */
        static final class Uses implements AutoCloseable {
            private final List<QraceControlHandle> held = new ArrayList<>();

            /** Holds every handle that is not null, or none if one of them is closed. */
            Uses(QraceControlHandle... handles) {
                List<QraceControlHandle> ordered = new ArrayList<>();
                for (QraceControlHandle handle : handles) {
                    if (handle != null) {
                        ordered.add(handle);
                    }
                }
                ordered.sort(Comparator.comparingLong(handle -> handle.number));
                try {
                    for (QraceControlHandle handle : ordered) {
                        handle.acquire();
                        held.add(handle);
                    }
                } catch (IllegalStateException error) {
                    close();
                    throw error;
                }
            }

            /** The pointer of a handle this holds; null for no handle. */
            MemorySegment getPointer(QraceControlHandle handle) {
                return handle == null ? MemorySegment.NULL : handle.getPointer();
            }

            @Override
            public void close() {
                for (QraceControlHandle handle : held) {
                    handle.release();
                }
            }
        }
    }

    /**
     * Something the library keeps and this side points to. It is freed when it is closed, or
     * when nothing holds it any more; closing it twice is safe, and one that is closed cannot be
     * passed to a function. One call uses it at a time, and a call on another thread waits its
     * turn, unless several may use it at once.
     */
    public abstract static class QraceControlHandle implements AutoCloseable {
        private static final Cleaner CLEANER = Cleaner.create();
        private static final AtomicLong LAST_NUMBER = new AtomicLong();

        private final State state;
        private final Cleaner.Cleanable cleanable;
        /** Held by the thread whose call is using the handle, or null if several may. */
        private final ReentrantLock turn;

        /**
         * What a call that takes several handles orders them by to wait for its turn with each: see
         * `Memory.Uses`. No two handles have one number, and it never changes.
         */
        final long number = LAST_NUMBER.incrementAndGet();

        /** What frees the handle a pointer is to. */
        interface Free {
            void free(MemorySegment pointer);
        }

        QraceControlHandle(MemorySegment pointer, Free free, boolean isShared) {
            turn = isShared ? null : new ReentrantLock();
            state = new State(pointer, free);
            cleanable = CLEANER.register(this, state);
        }

        public final boolean isClosed() {
            synchronized (state) {
                return state.isClosed;
            }
        }

        /** Frees the handle now, or when the calls that are using it have returned. */
        @Override
        public final void close() {
            synchronized (state) {
                state.isClosed = true;
                if (state.uses > 0) {
                    return;
                }
            }
            cleanable.clean();
        }

        /** Waits for the turn of one call to use the handle. Every `acquire` is followed by a `release`. */
        final void acquire() {
            if (turn != null) {
                turn.lock();
            }
            synchronized (state) {
                if (!state.isClosed) {
                    state.uses++;
                    return;
                }
            }
            endTurn();
            throw new IllegalStateException(getClass().getSimpleName() + " is closed");
        }

        /** The pointer, for a call between its `acquire` and its `release`. */
        final MemorySegment getPointer() {
            return state.pointer;
        }

        final void release() {
            endTurn();
            synchronized (state) {
                state.uses--;
                if (!state.isClosed || state.uses > 0) {
                    return;
                }
            }
            cleanable.clean();
        }

        private void endTurn() {
            if (turn != null) {
                turn.unlock();
            }
        }

        /**
         * What is left of a handle once nothing holds it. The cleaner keeps this and not the
         * handle, or the handle would never be let go of.
         */
        private static final class State implements Runnable {
            private final MemorySegment pointer;
            private final Free free;
            private boolean isClosed;
            private int uses;

            State(MemorySegment pointer, Free free) {
                this.pointer = pointer;
                this.free = free;
            }

            /** Run once at most: by `close`, or by the cleaner. */
            @Override
            public void run() {
                free.free(pointer);
            }
        }
    }

    /** The functions of the library, as C declares them. */
    @SuppressWarnings("restricted")
    static final class Native {
        private static final Linker LINKER = Linker.nativeLinker();

        /**
         * The library: the file the system property `qrace.control.library` names, or else the one of the
         * library's name that the system finds.
         */
        private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(
            System.getProperty("qrace.control.library", System.mapLibraryName("qrace_control_ffi")), Arena.global());

        private Native() {
        }

        private static MethodHandle find(String name, FunctionDescriptor descriptor) {
            return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
        }

        private static final MethodHandle qrace_control_acquisitions_free_handle = find("qrace_control_acquisitions_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_acquisitions_free(MemorySegment acquisitions) {
            try {
                qrace_control_acquisitions_free_handle.invokeExact(acquisitions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_acquisitions_get_handle = find("qrace_control_acquisitions_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_acquisitions_get(MemorySegment acquisitions, long index, MemorySegment acquisition) {
            try {
                return (int) qrace_control_acquisitions_get_handle.invokeExact(acquisitions, index, acquisition);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_acquisitions_get_count_handle = find("qrace_control_acquisitions_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_acquisitions_get_count(MemorySegment acquisitions, MemorySegment count) {
            try {
                return (int) qrace_control_acquisitions_get_count_handle.invokeExact(acquisitions, count);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_channels_free_handle = find("qrace_control_channels_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_channels_free(MemorySegment channels) {
            try {
                qrace_control_channels_free_handle.invokeExact(channels);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_channels_get_handle = find("qrace_control_channels_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_channels_get(MemorySegment channels, MemorySegment map) {
            try {
                return (int) qrace_control_channels_get_handle.invokeExact(channels, map);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_cluster_instructions_free_handle = find("qrace_control_cluster_instructions_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_cluster_instructions_free(MemorySegment instructions) {
            try {
                qrace_control_cluster_instructions_free_handle.invokeExact(instructions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_cluster_instructions_read_handle = find("qrace_control_cluster_instructions_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_cluster_instructions_read(MemorySegment text, int format, MemorySegment instructions) {
            try {
                return (int) qrace_control_cluster_instructions_read_handle.invokeExact(text, format, instructions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_cluster_instructions_to_json_handle = find("qrace_control_cluster_instructions_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_cluster_instructions_to_json(MemorySegment instructions, MemorySegment json) {
            try {
                return (int) qrace_control_cluster_instructions_to_json_handle.invokeExact(instructions, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compile_handle = find("qrace_control_compile", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_compile(MemorySegment qasm, MemorySegment device, MemorySegment hardware, int repetitions, MemorySegment options, MemorySegment compiled) {
            try {
                return (int) qrace_control_compile_handle.invokeExact(qasm, device, hardware, repetitions, options, compiled);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compile_to_device_handle = find("qrace_control_compile_to_device", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_compile_to_device(MemorySegment schedule, MemorySegment device, MemorySegment timed) {
            try {
                return (int) qrace_control_compile_to_device_handle.invokeExact(schedule, device, timed);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compiled_instructions_free_handle = find("qrace_control_compiled_instructions_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_compiled_instructions_free(MemorySegment compiled) {
            try {
                qrace_control_compiled_instructions_free_handle.invokeExact(compiled);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compiled_instructions_get_cluster_handle = find("qrace_control_compiled_instructions_get_cluster", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_compiled_instructions_get_cluster(MemorySegment compiled, MemorySegment name, MemorySegment instructions) {
            try {
                return (int) qrace_control_compiled_instructions_get_cluster_handle.invokeExact(compiled, name, instructions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compiled_instructions_get_generic_handle = find("qrace_control_compiled_instructions_get_generic", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

        static int qrace_control_compiled_instructions_get_generic(MemorySegment compiled, long index, MemorySegment name, MemorySegment value) {
            try {
                return (int) qrace_control_compiled_instructions_get_generic_handle.invokeExact(compiled, index, name, value);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compiled_instructions_get_generic_count_handle = find("qrace_control_compiled_instructions_get_generic_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_compiled_instructions_get_generic_count(MemorySegment compiled, MemorySegment count) {
            try {
                return (int) qrace_control_compiled_instructions_get_generic_count_handle.invokeExact(compiled, count);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compiled_instructions_get_name_handle = find("qrace_control_compiled_instructions_get_name", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_compiled_instructions_get_name(MemorySegment compiled, long index, MemorySegment name) {
            try {
                return (int) qrace_control_compiled_instructions_get_name_handle.invokeExact(compiled, index, name);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compiled_instructions_get_name_count_handle = find("qrace_control_compiled_instructions_get_name_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_compiled_instructions_get_name_count(MemorySegment compiled, MemorySegment count) {
            try {
                return (int) qrace_control_compiled_instructions_get_name_count_handle.invokeExact(compiled, count);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compiled_instructions_to_json_handle = find("qrace_control_compiled_instructions_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_compiled_instructions_to_json(MemorySegment compiled, MemorySegment json) {
            try {
                return (int) qrace_control_compiled_instructions_to_json_handle.invokeExact(compiled, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_compute_outputs_handle = find("qrace_control_compute_outputs", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, JAVA_INT, ADDRESS));

        static int qrace_control_compute_outputs(MemorySegment qasm, MemorySegment options, MemorySegment results, long count, int repetitions, MemorySegment outputs) {
            try {
                return (int) qrace_control_compute_outputs_handle.invokeExact(qasm, options, results, count, repetitions, outputs);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_add_bools_handle = find("qrace_control_conversion_options_add_bools", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

        static int qrace_control_conversion_options_add_bools(MemorySegment options, MemorySegment name, MemorySegment values, long count, MemorySegment dimensions, long dimensionCount) {
            try {
                return (int) qrace_control_conversion_options_add_bools_handle.invokeExact(options, name, values, count, dimensions, dimensionCount);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_add_floats_handle = find("qrace_control_conversion_options_add_floats", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

        static int qrace_control_conversion_options_add_floats(MemorySegment options, MemorySegment name, MemorySegment values, long count, MemorySegment dimensions, long dimensionCount) {
            try {
                return (int) qrace_control_conversion_options_add_floats_handle.invokeExact(options, name, values, count, dimensions, dimensionCount);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_add_include_handle = find("qrace_control_conversion_options_add_include", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_conversion_options_add_include(MemorySegment options, MemorySegment name, MemorySegment text) {
            try {
                return (int) qrace_control_conversion_options_add_include_handle.invokeExact(options, name, text);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_add_integers_handle = find("qrace_control_conversion_options_add_integers", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG));

        static int qrace_control_conversion_options_add_integers(MemorySegment options, MemorySegment name, MemorySegment values, long count, MemorySegment dimensions, long dimensionCount) {
            try {
                return (int) qrace_control_conversion_options_add_integers_handle.invokeExact(options, name, values, count, dimensions, dimensionCount);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_free_handle = find("qrace_control_conversion_options_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_conversion_options_free(MemorySegment options) {
            try {
                qrace_control_conversion_options_free_handle.invokeExact(options);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_new_handle = find("qrace_control_conversion_options_new", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_conversion_options_new(MemorySegment options) {
            try {
                return (int) qrace_control_conversion_options_new_handle.invokeExact(options);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_set_device_handle = find("qrace_control_conversion_options_set_device", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_conversion_options_set_device(MemorySegment options, MemorySegment device) {
            try {
                return (int) qrace_control_conversion_options_set_device_handle.invokeExact(options, device);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_set_loop_strategy_handle = find("qrace_control_conversion_options_set_loop_strategy", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT));

        static int qrace_control_conversion_options_set_loop_strategy(MemorySegment options, int strategy) {
            try {
                return (int) qrace_control_conversion_options_set_loop_strategy_handle.invokeExact(options, strategy);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_set_max_operations_handle = find("qrace_control_conversion_options_set_max_operations", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG));

        static int qrace_control_conversion_options_set_max_operations(MemorySegment options, long maxOperations) {
            try {
                return (int) qrace_control_conversion_options_set_max_operations_handle.invokeExact(options, maxOperations);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_conversion_options_set_time_step_handle = find("qrace_control_conversion_options_set_time_step", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

        static int qrace_control_conversion_options_set_time_step(MemorySegment options, double timeStep) {
            try {
                return (int) qrace_control_conversion_options_set_time_step_handle.invokeExact(options, timeStep);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_convert_to_schedule_handle = find("qrace_control_convert_to_schedule", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_convert_to_schedule(MemorySegment qasm, MemorySegment options, MemorySegment schedule) {
            try {
                return (int) qrace_control_convert_to_schedule_handle.invokeExact(qasm, options, schedule);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_device_config_free_handle = find("qrace_control_device_config_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_device_config_free(MemorySegment config) {
            try {
                qrace_control_device_config_free_handle.invokeExact(config);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_device_config_read_handle = find("qrace_control_device_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_device_config_read(MemorySegment text, int format, MemorySegment config) {
            try {
                return (int) qrace_control_device_config_read_handle.invokeExact(text, format, config);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_device_config_to_json_handle = find("qrace_control_device_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_device_config_to_json(MemorySegment config, MemorySegment json) {
            try {
                return (int) qrace_control_device_config_to_json_handle.invokeExact(config, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_free_string_handle = find("qrace_control_free_string", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_free_string(MemorySegment text) {
            try {
                qrace_control_free_string_handle.invokeExact(text);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_get_version_handle = find("qrace_control_get_version", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_get_version(MemorySegment version) {
            try {
                return (int) qrace_control_get_version_handle.invokeExact(version);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_hardware_config_free_handle = find("qrace_control_hardware_config_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_hardware_config_free(MemorySegment config) {
            try {
                qrace_control_hardware_config_free_handle.invokeExact(config);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_hardware_config_read_handle = find("qrace_control_hardware_config_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_hardware_config_read(MemorySegment text, int format, MemorySegment config) {
            try {
                return (int) qrace_control_hardware_config_read_handle.invokeExact(text, format, config);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_hardware_config_to_json_handle = find("qrace_control_hardware_config_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_hardware_config_to_json(MemorySegment config, MemorySegment json) {
            try {
                return (int) qrace_control_hardware_config_to_json_handle.invokeExact(config, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_last_error_column_handle = find("qrace_control_last_error_column", FunctionDescriptor.of(JAVA_INT));

        static int qrace_control_last_error_column() {
            try {
                return (int) qrace_control_last_error_column_handle.invokeExact();
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_last_error_detail_handle = find("qrace_control_last_error_detail", FunctionDescriptor.of(ADDRESS));

        static MemorySegment qrace_control_last_error_detail() {
            try {
                return (MemorySegment) qrace_control_last_error_detail_handle.invokeExact();
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_last_error_line_handle = find("qrace_control_last_error_line", FunctionDescriptor.of(JAVA_INT));

        static int qrace_control_last_error_line() {
            try {
                return (int) qrace_control_last_error_line_handle.invokeExact();
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_last_error_message_handle = find("qrace_control_last_error_message", FunctionDescriptor.of(ADDRESS));

        static MemorySegment qrace_control_last_error_message() {
            try {
                return (MemorySegment) qrace_control_last_error_message_handle.invokeExact();
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_numbers_free_handle = find("qrace_control_numbers_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_numbers_free(MemorySegment numbers) {
            try {
                qrace_control_numbers_free_handle.invokeExact(numbers);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_numbers_get_handle = find("qrace_control_numbers_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_numbers_get(MemorySegment numbers, MemorySegment values, MemorySegment length) {
            try {
                return (int) qrace_control_numbers_get_handle.invokeExact(numbers, values, length);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_conditional_handle = find("qrace_control_operation_conditional", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, JAVA_INT, ADDRESS));

        static int qrace_control_operation_conditional(MemorySegment body, MemorySegment labels, long labelCount, int operator, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_conditional_handle.invokeExact(body, labels, labelCount, operator, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_conditional_reset_handle = find("qrace_control_operation_conditional_reset", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_conditional_reset(MemorySegment qubit, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_conditional_reset_handle.invokeExact(qubit, acqLabel, averageSegmentRepetitions, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_drag_pulse_handle = find("qrace_control_operation_drag_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_drag_pulse(double amplitude, double beta, double duration, MemorySegment port, MemorySegment clock, MemorySegment sigma, double phase, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_drag_pulse_handle.invokeExact(amplitude, beta, duration, port, clock, sigma, phase, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_free_handle = find("qrace_control_operation_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_operation_free(MemorySegment operation) {
            try {
                qrace_control_operation_free_handle.invokeExact(operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_gate_handle = find("qrace_control_operation_gate", FunctionDescriptor.of(JAVA_INT, JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_operation_gate(int gate, MemorySegment qubits, long qubitCount, MemorySegment overrides, long overrideCount, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_gate_handle.invokeExact(gate, qubits, qubitCount, overrides, overrideCount, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_gauss_pulse_handle = find("qrace_control_operation_gauss_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_gauss_pulse(double amplitude, double duration, MemorySegment port, MemorySegment clock, MemorySegment sigma, double phase, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_gauss_pulse_handle.invokeExact(amplitude, duration, port, clock, sigma, phase, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_idle_pulse_handle = find("qrace_control_operation_idle_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_idle_pulse(double duration, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_idle_pulse_handle.invokeExact(duration, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_iq_integration_handle = find("qrace_control_operation_iq_integration", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

        static int qrace_control_operation_iq_integration(MemorySegment port, MemorySegment clock, MemorySegment duration, MemorySegment acqLabel, MemorySegment weightsA, MemorySegment weightsB, long weightsCount, MemorySegment averageSegmentRepetitions, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_iq_integration_handle.invokeExact(port, clock, duration, acqLabel, weightsA, weightsB, weightsCount, averageSegmentRepetitions, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_loop_handle = find("qrace_control_operation_loop", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_operation_loop(MemorySegment body, int repetitions, int strategy, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_loop_handle.invokeExact(body, repetitions, strategy, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_marker_pulse_handle = find("qrace_control_operation_marker_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_marker_pulse(double duration, MemorySegment port, MemorySegment clock, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_marker_pulse_handle.invokeExact(duration, port, clock, fineStartDelay, fineEndDelay, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_measure_handle = find("qrace_control_operation_measure", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_operation_measure(MemorySegment qubits, long qubitCount, MemorySegment acqLabel, MemorySegment acqProtocol, MemorySegment averageSegmentRepetitions, MemorySegment feedbackTriggerLabel, MemorySegment overrides, long overrideCount, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_measure_handle.invokeExact(qubits, qubitCount, acqLabel, acqProtocol, averageSegmentRepetitions, feedbackTriggerLabel, overrides, overrideCount, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_numerical_pulse_handle = find("qrace_control_operation_numerical_pulse", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_numerical_pulse(MemorySegment samples, MemorySegment tSamples, long count, MemorySegment port, MemorySegment clock, MemorySegment amplitude, int interpolation, double phase, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_numerical_pulse_handle.invokeExact(samples, tSamples, count, port, clock, amplitude, interpolation, phase, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_ramp_pulse_handle = find("qrace_control_operation_ramp_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_ramp_pulse(double amplitude, double duration, MemorySegment port, MemorySegment clock, double phase, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_ramp_pulse_handle.invokeExact(amplitude, duration, port, clock, phase, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_read_clock_phase_handle = find("qrace_control_operation_read_clock_phase", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_read_clock_phase(MemorySegment clock, MemorySegment reading, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_read_clock_phase_handle.invokeExact(clock, reading, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_reset_clock_phase_handle = find("qrace_control_operation_reset_clock_phase", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_operation_reset_clock_phase(MemorySegment clock, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_reset_clock_phase_handle.invokeExact(clock, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_rxy_handle = find("qrace_control_operation_rxy", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_operation_rxy(double theta, double phi, MemorySegment qubit, MemorySegment overrides, long overrideCount, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_rxy_handle.invokeExact(theta, phi, qubit, overrides, overrideCount, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_rz_handle = find("qrace_control_operation_rz", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_operation_rz(double theta, MemorySegment qubit, MemorySegment overrides, long overrideCount, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_rz_handle.invokeExact(theta, qubit, overrides, overrideCount, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_schedule_handle = find("qrace_control_operation_schedule", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_operation_schedule(MemorySegment schedule, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_schedule_handle.invokeExact(schedule, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_set_clock_frequency_handle = find("qrace_control_operation_set_clock_frequency", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_set_clock_frequency(MemorySegment clock, MemorySegment frequency, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_set_clock_frequency_handle.invokeExact(clock, frequency, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_set_clock_phase_handle = find("qrace_control_operation_set_clock_phase", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS));

        static int qrace_control_operation_set_clock_phase(double phase, MemorySegment clock, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_set_clock_phase_handle.invokeExact(phase, clock, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_set_clock_phase_by_readings_handle = find("qrace_control_operation_set_clock_phase_by_readings", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_operation_set_clock_phase_by_readings(double phase, MemorySegment clock, MemorySegment names, MemorySegment factors, long count, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_set_clock_phase_by_readings_handle.invokeExact(phase, clock, names, factors, count, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_shift_clock_phase_handle = find("qrace_control_operation_shift_clock_phase", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS));

        static int qrace_control_operation_shift_clock_phase(double phaseShift, MemorySegment clock, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_shift_clock_phase_handle.invokeExact(phaseShift, clock, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_shift_clock_phase_by_readings_handle = find("qrace_control_operation_shift_clock_phase_by_readings", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_operation_shift_clock_phase_by_readings(double phaseShift, MemorySegment clock, MemorySegment names, MemorySegment factors, long count, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_shift_clock_phase_by_readings_handle.invokeExact(phaseShift, clock, names, factors, count, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_soft_square_pulse_handle = find("qrace_control_operation_soft_square_pulse", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_soft_square_pulse(double amplitude, double duration, MemorySegment port, MemorySegment clock, double phase, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_soft_square_pulse_handle.invokeExact(amplitude, duration, port, clock, phase, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_square_pulse_handle = find("qrace_control_operation_square_pulse", FunctionDescriptor.of(JAVA_INT, QraceControlComplex.LAYOUT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_square_pulse(MemorySegment amplitude, double duration, MemorySegment port, MemorySegment clock, double phase, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_square_pulse_handle.invokeExact(amplitude, duration, port, clock, phase, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_stepped_handle = find("qrace_control_operation_stepped", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_stepped(MemorySegment operation, double step, MemorySegment stepped) {
            try {
                return (int) qrace_control_operation_stepped_handle.invokeExact(operation, step, stepped);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_stretch_delay_handle = find("qrace_control_operation_stretch_delay", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_operation_stretch_delay(double duration, MemorySegment names, MemorySegment factors, long count, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_stretch_delay_handle.invokeExact(duration, names, factors, count, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_synchronize_handle = find("qrace_control_operation_synchronize", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_operation_synchronize(MemorySegment operation) {
            try {
                return (int) qrace_control_operation_synchronize_handle.invokeExact(operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_thresholded_iq_integration_handle = find("qrace_control_operation_thresholded_iq_integration", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_thresholded_iq_integration(MemorySegment port, MemorySegment clock, double duration, MemorySegment acqLabel, double acqRotation, double acqThreshold, MemorySegment averageSegmentRepetitions, MemorySegment feedbackTriggerLabel, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_thresholded_iq_integration_handle.invokeExact(port, clock, duration, acqLabel, acqRotation, acqThreshold, averageSegmentRepetitions, feedbackTriggerLabel, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_thresholded_trigger_count_handle = find("qrace_control_operation_thresholded_trigger_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_INT, JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_thresholded_trigger_count(MemorySegment port, MemorySegment clock, double duration, int threshold, int feedbackTriggerCondition, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, MemorySegment feedbackTriggerLabel, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_thresholded_trigger_count_handle.invokeExact(port, clock, duration, threshold, feedbackTriggerCondition, acqLabel, averageSegmentRepetitions, feedbackTriggerLabel, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_timestamp_handle = find("qrace_control_operation_timestamp", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_timestamp(MemorySegment port, MemorySegment clock, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_timestamp_handle.invokeExact(port, clock, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_timetag_handle = find("qrace_control_operation_timetag", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_timetag(double duration, MemorySegment port, MemorySegment clock, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, int timeSource, int timeRef, MemorySegment timeRefPort, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_timetag_handle.invokeExact(duration, port, clock, acqLabel, averageSegmentRepetitions, timeSource, timeRef, timeRefPort, fineStartDelay, fineEndDelay, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_timetag_trace_handle = find("qrace_control_operation_timetag_trace", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, JAVA_INT, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_timetag_trace(double duration, MemorySegment port, MemorySegment clock, MemorySegment acqLabel, int timeRef, MemorySegment timeRefPort, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_timetag_trace_handle.invokeExact(duration, port, clock, acqLabel, timeRef, timeRefPort, fineStartDelay, fineEndDelay, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_trace_handle = find("qrace_control_operation_trace", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_trace(double duration, MemorySegment port, MemorySegment clock, MemorySegment acqLabel, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_trace_handle.invokeExact(duration, port, clock, acqLabel, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_trigger_count_handle = find("qrace_control_operation_trigger_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_trigger_count(MemorySegment port, MemorySegment clock, double duration, MemorySegment acqLabel, MemorySegment averageSegmentRepetitions, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_trigger_count_handle.invokeExact(port, clock, duration, acqLabel, averageSegmentRepetitions, fineStartDelay, fineEndDelay, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_trigger_count_distribution_handle = find("qrace_control_operation_trigger_count_distribution", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS));

        static int qrace_control_operation_trigger_count_distribution(MemorySegment port, MemorySegment clock, double duration, MemorySegment acqLabel, double fineStartDelay, double fineEndDelay, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_trigger_count_distribution_handle.invokeExact(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_operation_voltage_offset_handle = find("qrace_control_operation_voltage_offset", FunctionDescriptor.of(JAVA_INT, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_operation_voltage_offset(double offsetPathI, double offsetPathQ, MemorySegment port, MemorySegment clock, MemorySegment operation) {
            try {
                return (int) qrace_control_operation_voltage_offset_handle.invokeExact(offsetPathI, offsetPathQ, port, clock, operation);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_outputs_free_handle = find("qrace_control_outputs_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_outputs_free(MemorySegment outputs) {
            try {
                qrace_control_outputs_free_handle.invokeExact(outputs);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_outputs_get_handle = find("qrace_control_outputs_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_outputs_get(MemorySegment outputs, long index, MemorySegment output) {
            try {
                return (int) qrace_control_outputs_get_handle.invokeExact(outputs, index, output);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_outputs_get_count_handle = find("qrace_control_outputs_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_outputs_get_count(MemorySegment outputs, MemorySegment count) {
            try {
                return (int) qrace_control_outputs_get_count_handle.invokeExact(outputs, count);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qasm_inspect_handle = find("qrace_control_qasm_inspect", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_qasm_inspect(MemorySegment qasm, MemorySegment options, MemorySegment json) {
            try {
                return (int) qrace_control_qasm_inspect_handle.invokeExact(qasm, options, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qasm_parse_handle = find("qrace_control_qasm_parse", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_qasm_parse(MemorySegment qasm, MemorySegment json) {
            try {
                return (int) qrace_control_qasm_parse_handle.invokeExact(qasm, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_arm_handle = find("qrace_control_qblox_arm", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_qblox_arm(MemorySegment cluster, MemorySegment instructions) {
            try {
                return (int) qrace_control_qblox_arm_handle.invokeExact(cluster, instructions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_arm_sequencer_handle = find("qrace_control_qblox_arm_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

        static int qrace_control_qblox_arm_sequencer(MemorySegment cluster, int slot, int sequencer) {
            try {
                return (int) qrace_control_qblox_arm_sequencer_handle.invokeExact(cluster, slot, sequencer);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_check_error_queue_handle = find("qrace_control_qblox_check_error_queue", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_qblox_check_error_queue(MemorySegment cluster) {
            try {
                return (int) qrace_control_qblox_check_error_queue_handle.invokeExact(cluster);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_close_handle = find("qrace_control_qblox_close", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_qblox_close(MemorySegment cluster) {
            try {
                qrace_control_qblox_close_handle.invokeExact(cluster);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_compile_handle = find("qrace_control_qblox_compile", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_qblox_compile(MemorySegment schedule, MemorySegment hardware, MemorySegment compiled) {
            try {
                return (int) qrace_control_qblox_compile_handle.invokeExact(schedule, hardware, compiled);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_connect_handle = find("qrace_control_qblox_connect", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_connect(MemorySegment address, int timeoutMs, MemorySegment cluster) {
            try {
                return (int) qrace_control_qblox_connect_handle.invokeExact(address, timeoutMs, cluster);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_delete_acquisition_data_handle = find("qrace_control_qblox_delete_acquisition_data", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

        static int qrace_control_qblox_delete_acquisition_data(MemorySegment cluster, int slot, int sequencer) {
            try {
                return (int) qrace_control_qblox_delete_acquisition_data_handle.invokeExact(cluster, slot, sequencer);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_acquisition_channel_map_handle = find("qrace_control_qblox_get_acquisition_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_acquisition_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment channels) {
            try {
                return (int) qrace_control_qblox_get_acquisition_channel_map_handle.invokeExact(cluster, slot, sequencer, channels);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_acquisitions_handle = find("qrace_control_qblox_get_acquisitions", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_acquisitions(MemorySegment cluster, int slot, int sequencer, MemorySegment acquisitions) {
            try {
                return (int) qrace_control_qblox_get_acquisitions_handle.invokeExact(cluster, slot, sequencer, acquisitions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_channel_map_handle = find("qrace_control_qblox_get_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment channels) {
            try {
                return (int) qrace_control_qblox_get_channel_map_handle.invokeExact(cluster, slot, sequencer, channels);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_identity_handle = find("qrace_control_qblox_get_identity", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_qblox_get_identity(MemorySegment cluster, MemorySegment identity) {
            try {
                return (int) qrace_control_qblox_get_identity_handle.invokeExact(cluster, identity);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_io_channel_config_handle = find("qrace_control_qblox_get_io_channel_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_io_channel_config(MemorySegment cluster, int slot, int channel, MemorySegment json) {
            try {
                return (int) qrace_control_qblox_get_io_channel_config_handle.invokeExact(cluster, slot, channel, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_io_channel_scope_data_handle = find("qrace_control_qblox_get_io_channel_scope_data", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_io_channel_scope_data(MemorySegment cluster, int slot, int channel, MemorySegment json) {
            try {
                return (int) qrace_control_qblox_get_io_channel_scope_data_handle.invokeExact(cluster, slot, channel, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_module_handle = find("qrace_control_qblox_get_module", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_qblox_get_module(MemorySegment cluster, long index, MemorySegment module) {
            try {
                return (int) qrace_control_qblox_get_module_handle.invokeExact(cluster, index, module);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_module_count_handle = find("qrace_control_qblox_get_module_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_qblox_get_module_count(MemorySegment cluster, MemorySegment count) {
            try {
                return (int) qrace_control_qblox_get_module_count_handle.invokeExact(cluster, count);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_module_parameter_handle = find("qrace_control_qblox_get_module_parameter", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_module_parameter(MemorySegment cluster, int slot, int parameter, int index, MemorySegment value) {
            try {
                return (int) qrace_control_qblox_get_module_parameter_handle.invokeExact(cluster, slot, parameter, index, value);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_results_handle = find("qrace_control_qblox_get_results", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_qblox_get_results(MemorySegment cluster, MemorySegment instructions, MemorySegment results) {
            try {
                return (int) qrace_control_qblox_get_results_handle.invokeExact(cluster, instructions, results);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_run_control_handle = find("qrace_control_qblox_get_run_control", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_qblox_get_run_control(MemorySegment cluster, MemorySegment control) {
            try {
                return (int) qrace_control_qblox_get_run_control_handle.invokeExact(cluster, control);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_scope_config_handle = find("qrace_control_qblox_get_scope_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_scope_config(MemorySegment cluster, int slot, MemorySegment json) {
            try {
                return (int) qrace_control_qblox_get_scope_config_handle.invokeExact(cluster, slot, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_sequencer_config_handle = find("qrace_control_qblox_get_sequencer_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_sequencer_config(MemorySegment cluster, int slot, int sequencer, MemorySegment json) {
            try {
                return (int) qrace_control_qblox_get_sequencer_config_handle.invokeExact(cluster, slot, sequencer, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_get_sequencer_status_handle = find("qrace_control_qblox_get_sequencer_status", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_get_sequencer_status(MemorySegment cluster, int slot, int sequencer, MemorySegment report) {
            try {
                return (int) qrace_control_qblox_get_sequencer_status_handle.invokeExact(cluster, slot, sequencer, report);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_join_bits_handle = find("qrace_control_qblox_join_bits", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS));

        static int qrace_control_qblox_join_bits(MemorySegment results, long count, MemorySegment register, MemorySegment numbers) {
            try {
                return (int) qrace_control_qblox_join_bits_handle.invokeExact(results, count, register, numbers);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_prepare_handle = find("qrace_control_qblox_prepare", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_qblox_prepare(MemorySegment cluster, MemorySegment instructions) {
            try {
                return (int) qrace_control_qblox_prepare_handle.invokeExact(cluster, instructions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_set_acquisition_channel_map_handle = find("qrace_control_qblox_set_acquisition_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_set_acquisition_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment map) {
            try {
                return (int) qrace_control_qblox_set_acquisition_channel_map_handle.invokeExact(cluster, slot, sequencer, map);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_set_channel_map_handle = find("qrace_control_qblox_set_channel_map", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_set_channel_map(MemorySegment cluster, int slot, int sequencer, MemorySegment map) {
            try {
                return (int) qrace_control_qblox_set_channel_map_handle.invokeExact(cluster, slot, sequencer, map);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_set_module_parameter_handle = find("qrace_control_qblox_set_module_parameter", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, JAVA_INT, JAVA_DOUBLE));

        static int qrace_control_qblox_set_module_parameter(MemorySegment cluster, int slot, int parameter, int index, double value) {
            try {
                return (int) qrace_control_qblox_set_module_parameter_handle.invokeExact(cluster, slot, parameter, index, value);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_set_reference_source_handle = find("qrace_control_qblox_set_reference_source", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BOOLEAN));

        static int qrace_control_qblox_set_reference_source(MemorySegment cluster, boolean isInternal) {
            try {
                return (int) qrace_control_qblox_set_reference_source_handle.invokeExact(cluster, isInternal);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_start_handle = find("qrace_control_qblox_start", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_qblox_start(MemorySegment cluster, MemorySegment instructions) {
            try {
                return (int) qrace_control_qblox_start_handle.invokeExact(cluster, instructions);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_start_all_sequencers_handle = find("qrace_control_qblox_start_all_sequencers", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_qblox_start_all_sequencers(MemorySegment cluster) {
            try {
                return (int) qrace_control_qblox_start_all_sequencers_handle.invokeExact(cluster);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_start_sequencer_handle = find("qrace_control_qblox_start_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

        static int qrace_control_qblox_start_sequencer(MemorySegment cluster, int slot, int sequencer) {
            try {
                return (int) qrace_control_qblox_start_sequencer_handle.invokeExact(cluster, slot, sequencer);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_stop_all_sequencers_handle = find("qrace_control_qblox_stop_all_sequencers", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_qblox_stop_all_sequencers(MemorySegment cluster) {
            try {
                return (int) qrace_control_qblox_stop_all_sequencers_handle.invokeExact(cluster);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_stop_sequencer_handle = find("qrace_control_qblox_stop_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT));

        static int qrace_control_qblox_stop_sequencer(MemorySegment cluster, int slot, int sequencer) {
            try {
                return (int) qrace_control_qblox_stop_sequencer_handle.invokeExact(cluster, slot, sequencer);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_store_scope_acquisition_handle = find("qrace_control_qblox_store_scope_acquisition", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_store_scope_acquisition(MemorySegment cluster, int slot, int sequencer, MemorySegment name) {
            try {
                return (int) qrace_control_qblox_store_scope_acquisition_handle.invokeExact(cluster, slot, sequencer, name);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_update_io_channel_config_handle = find("qrace_control_qblox_update_io_channel_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_update_io_channel_config(MemorySegment cluster, int slot, int channel, MemorySegment changesJson) {
            try {
                return (int) qrace_control_qblox_update_io_channel_config_handle.invokeExact(cluster, slot, channel, changesJson);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_update_scope_config_handle = find("qrace_control_qblox_update_scope_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_update_scope_config(MemorySegment cluster, int slot, MemorySegment changesJson) {
            try {
                return (int) qrace_control_qblox_update_scope_config_handle.invokeExact(cluster, slot, changesJson);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_update_sequencer_config_handle = find("qrace_control_qblox_update_sequencer_config", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_update_sequencer_config(MemorySegment cluster, int slot, int sequencer, MemorySegment changesJson) {
            try {
                return (int) qrace_control_qblox_update_sequencer_config_handle.invokeExact(cluster, slot, sequencer, changesJson);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_upload_sequence_handle = find("qrace_control_qblox_upload_sequence", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_upload_sequence(MemorySegment cluster, int slot, int sequencer, MemorySegment sequence) {
            try {
                return (int) qrace_control_qblox_upload_sequence_handle.invokeExact(cluster, slot, sequencer, sequence);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_wait_done_handle = find("qrace_control_qblox_wait_done", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_INT));

        static int qrace_control_qblox_wait_done(MemorySegment cluster, MemorySegment instructions, int timeoutMs) {
            try {
                return (int) qrace_control_qblox_wait_done_handle.invokeExact(cluster, instructions, timeoutMs);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_qblox_wait_for_sequencer_handle = find("qrace_control_qblox_wait_for_sequencer", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, JAVA_INT, JAVA_INT, ADDRESS));

        static int qrace_control_qblox_wait_for_sequencer(MemorySegment cluster, int slot, int sequencer, int timeoutMs, MemorySegment report) {
            try {
                return (int) qrace_control_qblox_wait_for_sequencer_handle.invokeExact(cluster, slot, sequencer, timeoutMs, report);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_ramp_control_free_handle = find("qrace_control_ramp_control_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_ramp_control_free(MemorySegment control) {
            try {
                qrace_control_ramp_control_free_handle.invokeExact(control);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_ramp_control_is_ramping_handle = find("qrace_control_ramp_control_is_ramping", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_ramp_control_is_ramping(MemorySegment control, MemorySegment isRamping) {
            try {
                return (int) qrace_control_ramp_control_is_ramping_handle.invokeExact(control, isRamping);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_ramp_control_stop_handle = find("qrace_control_ramp_control_stop", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_ramp_control_stop(MemorySegment control) {
            try {
                return (int) qrace_control_ramp_control_stop_handle.invokeExact(control);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_results_free_handle = find("qrace_control_results_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_results_free(MemorySegment results) {
            try {
                qrace_control_results_free_handle.invokeExact(results);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_results_get_handle = find("qrace_control_results_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_results_get(MemorySegment results, long index, MemorySegment result) {
            try {
                return (int) qrace_control_results_get_handle.invokeExact(results, index, result);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_results_get_count_handle = find("qrace_control_results_get_count", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_results_get_count(MemorySegment results, MemorySegment count) {
            try {
                return (int) qrace_control_results_get_count_handle.invokeExact(results, count);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_run_control_free_handle = find("qrace_control_run_control_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_run_control_free(MemorySegment control) {
            try {
                qrace_control_run_control_free_handle.invokeExact(control);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_run_control_stop_handle = find("qrace_control_run_control_stop", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_run_control_stop(MemorySegment control) {
            try {
                return (int) qrace_control_run_control_stop_handle.invokeExact(control);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_builder_add_handle = find("qrace_control_schedule_builder_add", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, JAVA_LONG));

        static int qrace_control_schedule_builder_add(MemorySegment builder, MemorySegment operation, MemorySegment placement, MemorySegment constraints, long constraintCount) {
            try {
                return (int) qrace_control_schedule_builder_add_handle.invokeExact(builder, operation, placement, constraints, constraintCount);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_builder_build_handle = find("qrace_control_schedule_builder_build", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_schedule_builder_build(MemorySegment builder, MemorySegment schedule) {
            try {
                return (int) qrace_control_schedule_builder_build_handle.invokeExact(builder, schedule);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_builder_free_handle = find("qrace_control_schedule_builder_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_schedule_builder_free(MemorySegment builder) {
            try {
                qrace_control_schedule_builder_free_handle.invokeExact(builder);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_builder_new_handle = find("qrace_control_schedule_builder_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_schedule_builder_new(MemorySegment name, int repetitions, MemorySegment builder) {
            try {
                return (int) qrace_control_schedule_builder_new_handle.invokeExact(name, repetitions, builder);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_builder_set_clock_handle = find("qrace_control_schedule_builder_set_clock", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE));

        static int qrace_control_schedule_builder_set_clock(MemorySegment builder, MemorySegment clock, double frequency) {
            try {
                return (int) qrace_control_schedule_builder_set_clock_handle.invokeExact(builder, clock, frequency);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_builder_set_duration_handle = find("qrace_control_schedule_builder_set_duration", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_DOUBLE));

        static int qrace_control_schedule_builder_set_duration(MemorySegment builder, double duration) {
            try {
                return (int) qrace_control_schedule_builder_set_duration_handle.invokeExact(builder, duration);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_free_handle = find("qrace_control_schedule_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_schedule_free(MemorySegment schedule) {
            try {
                qrace_control_schedule_free_handle.invokeExact(schedule);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_read_handle = find("qrace_control_schedule_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_schedule_read(MemorySegment text, int format, MemorySegment schedule) {
            try {
                return (int) qrace_control_schedule_read_handle.invokeExact(text, format, schedule);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_to_json_handle = find("qrace_control_schedule_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_schedule_to_json(MemorySegment schedule, MemorySegment json) {
            try {
                return (int) qrace_control_schedule_to_json_handle.invokeExact(schedule, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_schedule_with_repetitions_handle = find("qrace_control_schedule_with_repetitions", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_schedule_with_repetitions(MemorySegment schedule, int repetitions, MemorySegment repeated) {
            try {
                return (int) qrace_control_schedule_with_repetitions_handle.invokeExact(schedule, repetitions, repeated);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_sequence_free_handle = find("qrace_control_sequence_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_sequence_free(MemorySegment sequence) {
            try {
                qrace_control_sequence_free_handle.invokeExact(sequence);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_sequence_new_handle = find("qrace_control_sequence_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS, JAVA_LONG, ADDRESS));

        static int qrace_control_sequence_new(MemorySegment program, MemorySegment waveforms, long waveformCount, MemorySegment weights, long weightCount, MemorySegment acquisitions, long acquisitionCount, MemorySegment sequence) {
            try {
                return (int) qrace_control_sequence_new_handle.invokeExact(program, waveforms, waveformCount, weights, weightCount, acquisitions, acquisitionCount, sequence);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_sequence_read_handle = find("qrace_control_sequence_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_sequence_read(MemorySegment text, int format, MemorySegment sequence) {
            try {
                return (int) qrace_control_sequence_read_handle.invokeExact(text, format, sequence);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_sequencer_report_free_handle = find("qrace_control_sequencer_report_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_sequencer_report_free(MemorySegment report) {
            try {
                qrace_control_sequencer_report_free_handle.invokeExact(report);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_sequencer_report_get_handle = find("qrace_control_sequencer_report_get", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_sequencer_report_get(MemorySegment report, MemorySegment status) {
            try {
                return (int) qrace_control_sequencer_report_get_handle.invokeExact(report, status);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_add_couplers_handle = find("qrace_control_spi_rack_add_couplers", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_add_couplers(MemorySegment rack, MemorySegment spiConfig) {
            try {
                return (int) qrace_control_spi_rack_add_couplers_handle.invokeExact(rack, spiConfig);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_add_spi_module_handle = find("qrace_control_spi_rack_add_spi_module", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_INT));

        static int qrace_control_spi_rack_add_spi_module(MemorySegment rack, byte address, int moduleType) {
            try {
                return (int) qrace_control_spi_rack_add_spi_module_handle.invokeExact(rack, address, moduleType);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_clear_ramp_handle = find("qrace_control_spi_rack_clear_ramp", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE));

        static int qrace_control_spi_rack_clear_ramp(MemorySegment rack, byte module, byte dac) {
            try {
                return (int) qrace_control_spi_rack_clear_ramp_handle.invokeExact(rack, module, dac);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_close_handle = find("qrace_control_spi_rack_close", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_spi_rack_close(MemorySegment rack) {
            try {
                qrace_control_spi_rack_close_handle.invokeExact(rack);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_connect_handle = find("qrace_control_spi_rack_connect", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_spi_rack_connect(MemorySegment port, int timeoutMs, MemorySegment rack) {
            try {
                return (int) qrace_control_spi_rack_connect_handle.invokeExact(port, timeoutMs, rack);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_battery_voltages_handle = find("qrace_control_spi_rack_get_battery_voltages", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_get_battery_voltages(MemorySegment rack, MemorySegment positive, MemorySegment negative) {
            try {
                return (int) qrace_control_spi_rack_get_battery_voltages_handle.invokeExact(rack, positive, negative);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_coupler_current_handle = find("qrace_control_spi_rack_get_coupler_current", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_get_coupler_current(MemorySegment rack, MemorySegment coupler, MemorySegment current) {
            try {
                return (int) qrace_control_spi_rack_get_coupler_current_handle.invokeExact(rack, coupler, current);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_current_handle = find("qrace_control_spi_rack_get_current", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

        static int qrace_control_spi_rack_get_current(MemorySegment rack, byte module, byte dac, MemorySegment current) {
            try {
                return (int) qrace_control_spi_rack_get_current_handle.invokeExact(rack, module, dac, current);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_firmware_version_handle = find("qrace_control_spi_rack_get_firmware_version", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_get_firmware_version(MemorySegment rack, MemorySegment text) {
            try {
                return (int) qrace_control_spi_rack_get_firmware_version_handle.invokeExact(rack, text);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_modules_handle = find("qrace_control_spi_rack_get_modules", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_get_modules(MemorySegment rack, MemorySegment modules) {
            try {
                return (int) qrace_control_spi_rack_get_modules_handle.invokeExact(rack, modules);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_ramp_handle = find("qrace_control_spi_rack_get_ramp", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_get_ramp(MemorySegment rack, byte module, byte dac, MemorySegment rate, MemorySegment maxStep) {
            try {
                return (int) qrace_control_spi_rack_get_ramp_handle.invokeExact(rack, module, dac, rate, maxStep);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_ramp_control_handle = find("qrace_control_spi_rack_get_ramp_control", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_get_ramp_control(MemorySegment rack, MemorySegment control) {
            try {
                return (int) qrace_control_spi_rack_get_ramp_control_handle.invokeExact(rack, control);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_span_handle = find("qrace_control_spi_rack_get_span", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

        static int qrace_control_spi_rack_get_span(MemorySegment rack, byte module, byte dac, MemorySegment span) {
            try {
                return (int) qrace_control_spi_rack_get_span_handle.invokeExact(rack, module, dac, span);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_stepsize_handle = find("qrace_control_spi_rack_get_stepsize", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

        static int qrace_control_spi_rack_get_stepsize(MemorySegment rack, byte module, byte dac, MemorySegment stepsize) {
            try {
                return (int) qrace_control_spi_rack_get_stepsize_handle.invokeExact(rack, module, dac, stepsize);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_temperature_handle = find("qrace_control_spi_rack_get_temperature", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_spi_rack_get_temperature(MemorySegment rack, MemorySegment temperature) {
            try {
                return (int) qrace_control_spi_rack_get_temperature_handle.invokeExact(rack, temperature);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_get_voltage_handle = find("qrace_control_spi_rack_get_voltage", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, ADDRESS));

        static int qrace_control_spi_rack_get_voltage(MemorySegment rack, byte module, byte dac, MemorySegment voltage) {
            try {
                return (int) qrace_control_spi_rack_get_voltage_handle.invokeExact(rack, module, dac, voltage);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_set_coupler_current_handle = find("qrace_control_spi_rack_set_coupler_current", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_DOUBLE));

        static int qrace_control_spi_rack_set_coupler_current(MemorySegment rack, MemorySegment coupler, double current) {
            try {
                return (int) qrace_control_spi_rack_set_coupler_current_handle.invokeExact(rack, coupler, current);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_set_current_handle = find("qrace_control_spi_rack_set_current", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_DOUBLE));

        static int qrace_control_spi_rack_set_current(MemorySegment rack, byte module, byte dac, double current) {
            try {
                return (int) qrace_control_spi_rack_set_current_handle.invokeExact(rack, module, dac, current);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_set_dacs_zero_handle = find("qrace_control_spi_rack_set_dacs_zero", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_control_spi_rack_set_dacs_zero(MemorySegment rack) {
            try {
                return (int) qrace_control_spi_rack_set_dacs_zero_handle.invokeExact(rack);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_set_ramp_handle = find("qrace_control_spi_rack_set_ramp", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_DOUBLE, JAVA_DOUBLE));

        static int qrace_control_spi_rack_set_ramp(MemorySegment rack, byte module, byte dac, double rate, double maxStep) {
            try {
                return (int) qrace_control_spi_rack_set_ramp_handle.invokeExact(rack, module, dac, rate, maxStep);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_set_span_handle = find("qrace_control_spi_rack_set_span", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_INT));

        static int qrace_control_spi_rack_set_span(MemorySegment rack, byte module, byte dac, int span) {
            try {
                return (int) qrace_control_spi_rack_set_span_handle.invokeExact(rack, module, dac, span);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_spi_rack_set_voltage_handle = find("qrace_control_spi_rack_set_voltage", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_BYTE, JAVA_BYTE, JAVA_DOUBLE));

        static int qrace_control_spi_rack_set_voltage(MemorySegment rack, byte module, byte dac, double voltage) {
            try {
                return (int) qrace_control_spi_rack_set_voltage_handle.invokeExact(rack, module, dac, voltage);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_timed_schedule_free_handle = find("qrace_control_timed_schedule_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_control_timed_schedule_free(MemorySegment schedule) {
            try {
                qrace_control_timed_schedule_free_handle.invokeExact(schedule);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_timed_schedule_read_handle = find("qrace_control_timed_schedule_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_control_timed_schedule_read(MemorySegment text, int format, MemorySegment schedule) {
            try {
                return (int) qrace_control_timed_schedule_read_handle.invokeExact(text, format, schedule);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_control_timed_schedule_to_json_handle = find("qrace_control_timed_schedule_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_control_timed_schedule_to_json(MemorySegment schedule, MemorySegment json) {
            try {
                return (int) qrace_control_timed_schedule_to_json_handle.invokeExact(schedule, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }
    }

    /** The functions of qrace_control_ffi, version 2027.1.8. */
    public static final class QraceControlApi {
        /** The version of the library this was generated from. */
        public static final String VERSION = "2027.1.8";

        /**
         * The most modules an SPI rack holds: they are at the addresses 1 to 15.
         */
        public static final int SPI_MAX_MODULES = 15;

        private QraceControlApi() {
        }

        /**
         * Writes to `*acquisition` the acquisition at `index`, from 0, in the order of the names as
         * strings. Its pointers are valid until the acquisitions are freed.
         */
        public static QraceControlAcquisition acquisitionsGet(QraceControlAcquisitions acquisitions, long index) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(acquisitions)) {
                MemorySegment acquisitionsNative = uses.getPointer(acquisitions);
                MemorySegment acquisitionNative = arena.allocate(QraceControlAcquisition.SIZE, QraceControlAcquisition.ALIGNMENT);
                check(Native.qrace_control_acquisitions_get(acquisitionsNative, index, acquisitionNative));
                return QraceControlAcquisition.read(acquisitionNative, 0);
            }
        }

        /**
         * Writes to `*count` how many acquisitions there are.
         */
        public static long acquisitionsGetCount(QraceControlAcquisitions acquisitions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(acquisitions)) {
                MemorySegment acquisitionsNative = uses.getPointer(acquisitions);
                MemorySegment countNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_acquisitions_get_count(acquisitionsNative, countNative));
                return countNative.get(JAVA_LONG, 0);
            }
        }

        /**
         * Writes to `*map` the channel map a handle holds. Its pointers are valid until the handle is
         * freed.
         */
        public static QraceControlChannelMap channelsGet(QraceControlChannels channels) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(channels)) {
                MemorySegment channelsNative = uses.getPointer(channels);
                MemorySegment mapNative = arena.allocate(QraceControlChannelMap.SIZE, QraceControlChannelMap.ALIGNMENT);
                check(Native.qrace_control_channels_get(channelsNative, mapNative));
                return QraceControlChannelMap.read(mapNative, 0);
            }
        }

        /**
         * Reads one cluster's instructions from JSON, as `qrace_control_cluster_instructions_to_json` writes them.
         * An attribute they do not have, or one of the wrong type, is `QRACE_CONTROL_INVALID_INPUT`. Free them with
         * `qrace_control_cluster_instructions_free`.
         */
        public static QraceControlClusterInstructions clusterInstructionsRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment instructionsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_cluster_instructions_read(Memory.text(arena, text), format.value, instructionsNative));
                return new QraceControlClusterInstructions(instructionsNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes one cluster's instructions to `*json`. Free it with `qrace_control_free_string`.
         */
        public static String clusterInstructionsToJson(QraceControlClusterInstructions instructions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(instructions)) {
                MemorySegment instructionsNative = uses.getPointer(instructions);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_cluster_instructions_to_json(instructionsNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Compiles an OpenQASM 3 program to instructions, to be run `repetitions` times.
         *
         * `options` is null, or as for `qrace_control_convert_to_schedule`. On success `*compiled` is a handle to
         * free with `qrace_control_compiled_instructions_free`; on failure it is null.
         */
        public static QraceControlCompiledInstructions compile(String qasm, QraceControlDeviceConfig device, QraceControlHardwareConfig hardware, long repetitions, QraceControlConversionOptions options) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(device, hardware, options)) {
                MemorySegment deviceNative = uses.getPointer(device);
                MemorySegment hardwareNative = uses.getPointer(hardware);
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment compiledNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compile(Memory.text(arena, qasm), deviceNative, hardwareNative, Memory.toU32(repetitions), optionsNative, compiledNative));
                return new QraceControlCompiledInstructions(compiledNative.get(ADDRESS, 0));
            }
        }

        /**
         * Compiles a schedule of gates and pulse-level operations to a timed schedule, which
         * `qrace_control_qblox_compile` takes.
         *
         * On success `*timed` is a handle to free with `qrace_control_timed_schedule_free`; on failure it is null.
         */
        public static QraceControlTimedSchedule compileToDevice(QraceControlSchedule schedule, QraceControlDeviceConfig device) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule, device)) {
                MemorySegment scheduleNative = uses.getPointer(schedule);
                MemorySegment deviceNative = uses.getPointer(device);
                MemorySegment timedNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compile_to_device(scheduleNative, deviceNative, timedNative));
                return new QraceControlTimedSchedule(timedNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*instructions` a handle of the instructions of the cluster `name`, which
         * `qrace_control_qblox_prepare` takes. Free it with `qrace_control_cluster_instructions_free`. Fails with
         * `QRACE_CONTROL_INVALID_INPUT`, and writes null, if no such cluster was compiled for.
         */
        public static QraceControlClusterInstructions compiledInstructionsGetCluster(QraceControlCompiledInstructions compiled, String name) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
                MemorySegment compiledNative = uses.getPointer(compiled);
                MemorySegment instructionsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compiled_instructions_get_cluster(compiledNative, Memory.text(arena, name), instructionsNative));
                return new QraceControlClusterInstructions(instructionsNative.get(ADDRESS, 0));
            }
        }

        /** What {@link #compiledInstructionsGetGeneric} returns. */
        public record CompiledInstructionsGetGenericResult(String name, double value) {
        }

        /**
         * Writes the setting at `index`, from 0, of the local oscillators outside the clusters: to
         * `*name` what is set, `lo0.frequency`, in hertz, or `lo0.power`, and to `*value` what to set it
         * to. The string is valid until the instructions are freed.
         */
        public static CompiledInstructionsGetGenericResult compiledInstructionsGetGeneric(QraceControlCompiledInstructions compiled, long index) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
                MemorySegment compiledNative = uses.getPointer(compiled);
                MemorySegment nameNative = arena.allocate(8L, 8L);
                MemorySegment valueNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compiled_instructions_get_generic(compiledNative, index, nameNative, valueNative));
                return new CompiledInstructionsGetGenericResult(Memory.readText(nameNative.get(ADDRESS, 0)), valueNative.get(JAVA_DOUBLE, 0));
            }
        }

        /**
         * Writes to `*count` how many settings there are of the local oscillators outside the clusters.
         */
        public static long compiledInstructionsGetGenericCount(QraceControlCompiledInstructions compiled) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
                MemorySegment compiledNative = uses.getPointer(compiled);
                MemorySegment countNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compiled_instructions_get_generic_count(compiledNative, countNative));
                return countNative.get(JAVA_LONG, 0);
            }
        }

        /**
         * Writes to `*name` the name of the cluster at `index`, from 0, which
         * `qrace_control_compiled_instructions_get_cluster` takes. The string is valid until the instructions are
         * freed.
         */
        public static String compiledInstructionsGetName(QraceControlCompiledInstructions compiled, long index) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
                MemorySegment compiledNative = uses.getPointer(compiled);
                MemorySegment nameNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compiled_instructions_get_name(compiledNative, index, nameNative));
                return Memory.readText(nameNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*count` how many clusters were compiled for.
         */
        public static long compiledInstructionsGetNameCount(QraceControlCompiledInstructions compiled) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
                MemorySegment compiledNative = uses.getPointer(compiled);
                MemorySegment countNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compiled_instructions_get_name_count(compiledNative, countNative));
                return countNative.get(JAVA_LONG, 0);
            }
        }

        /**
         * Writes compiled instructions to `*json`: an object from cluster name to that cluster's
         * instructions, and beside them, under `generic`, what to set the local oscillators outside the
         * clusters to, if any. Free it with `qrace_control_free_string`.
         */
        public static String compiledInstructionsToJson(QraceControlCompiledInstructions compiled) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(compiled)) {
                MemorySegment compiledNative = uses.getPointer(compiled);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compiled_instructions_to_json(compiledNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Works out the `output` variables of an OpenQASM 3 program from what a run of it measured.
         *
         * `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
         * them, of all the clusters that ran the program; `repetitions` is what it was compiled for,
         * and `options` is null or those it was compiled with. On success `*outputs` is a handle to
         * free with `qrace_control_outputs_free`; on failure it is null.
         */
        public static QraceControlOutputs computeOutputs(String qasm, QraceControlConversionOptions options, QraceControlAcquisitionResult[] results, long repetitions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment resultsNative = Memory.allocate(arena, QraceControlAcquisitionResult.SIZE, QraceControlAcquisitionResult.ALIGNMENT, results.length);
                for (int i = 0; i < results.length; i++) {
                    results[i].write(resultsNative, i * QraceControlAcquisitionResult.SIZE, arena);
                }
                long countNative = Memory.length("count", results.length);
                MemorySegment outputsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_compute_outputs(Memory.text(arena, qasm), optionsNative, resultsNative, countNative, Memory.toU32(repetitions), outputsNative));
                return new QraceControlOutputs(outputsNative.get(ADDRESS, 0));
            }
        }

        /**
         * Gives an `input` of the program that is a `bool`, or an array of them.
         *
         * With no dimensions, `dimension_count` 0, the input is the one value of `values`. Else it is an
         * array of those dimensions, each at least 1, whose values are given one after the other, the
         * last dimension varying fastest, and `count` of them is the product of the dimensions. A name
         * that was given before is `QRACE_CONTROL_INVALID_INPUT`.
         */
        public static void conversionOptionsAddBools(QraceControlConversionOptions options, String name, boolean[] values, long[] dimensions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment valuesNative = Memory.allocate(arena, 1L, 1L, values.length);
                for (int i = 0; i < values.length; i++) {
                    valuesNative.set(JAVA_BOOLEAN, i * 1L, values[i]);
                }
                long countNative = Memory.length("count", values.length);
                MemorySegment dimensionsNative = Memory.allocate(arena, 8L, 8L, dimensions.length);
                for (int i = 0; i < dimensions.length; i++) {
                    dimensionsNative.set(JAVA_LONG, i * 8L, dimensions[i]);
                }
                long dimensionCountNative = Memory.length("dimension_count", dimensions.length);
                check(Native.qrace_control_conversion_options_add_bools(optionsNative, Memory.text(arena, name), valuesNative, countNative, dimensionsNative, dimensionCountNative));
            }
        }

        /**
         * Gives an `input` of the program that is a number, a duration in seconds among them, or an
         * array of them, as `qrace_control_conversion_options_add_bools` does a `bool`. A value that is not finite
         * is `QRACE_CONTROL_INVALID_INPUT`.
         */
        public static void conversionOptionsAddFloats(QraceControlConversionOptions options, String name, double[] values, long[] dimensions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
                for (int i = 0; i < values.length; i++) {
                    valuesNative.set(JAVA_DOUBLE, i * 8L, values[i]);
                }
                long countNative = Memory.length("count", values.length);
                MemorySegment dimensionsNative = Memory.allocate(arena, 8L, 8L, dimensions.length);
                for (int i = 0; i < dimensions.length; i++) {
                    dimensionsNative.set(JAVA_LONG, i * 8L, dimensions[i]);
                }
                long dimensionCountNative = Memory.length("dimension_count", dimensions.length);
                check(Native.qrace_control_conversion_options_add_floats(optionsNative, Memory.text(arena, name), valuesNative, countNative, dimensionsNative, dimensionCountNative));
            }
        }

        /**
         * Gives the text of a file the program includes, by the name it is included as. A name that was
         * given before is `QRACE_CONTROL_INVALID_INPUT`.
         */
        public static void conversionOptionsAddInclude(QraceControlConversionOptions options, String name, String text) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                check(Native.qrace_control_conversion_options_add_include(optionsNative, Memory.text(arena, name), Memory.text(arena, text)));
            }
        }

        /**
         * Gives an `input` of the program that is a whole number, or an array of them, as
         * `qrace_control_conversion_options_add_bools` does a `bool`.
         */
        public static void conversionOptionsAddIntegers(QraceControlConversionOptions options, String name, long[] values, long[] dimensions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, values.length);
                for (int i = 0; i < values.length; i++) {
                    valuesNative.set(JAVA_LONG, i * 8L, values[i]);
                }
                long countNative = Memory.length("count", values.length);
                MemorySegment dimensionsNative = Memory.allocate(arena, 8L, 8L, dimensions.length);
                for (int i = 0; i < dimensions.length; i++) {
                    dimensionsNative.set(JAVA_LONG, i * 8L, dimensions[i]);
                }
                long dimensionCountNative = Memory.length("dimension_count", dimensions.length);
                check(Native.qrace_control_conversion_options_add_integers(optionsNative, Memory.text(arena, name), valuesNative, countNative, dimensionsNative, dimensionCountNative));
            }
        }

        /**
         * Makes conversion options with nothing in them, to be given what a program takes with the
         * functions below. On success `*options` is a handle to free with `qrace_control_conversion_options_free`;
         * on failure it is null.
         */
        public static QraceControlConversionOptions conversionOptionsNew() {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment optionsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_conversion_options_new(optionsNative));
                return new QraceControlConversionOptions(optionsNative.get(ADDRESS, 0));
            }
        }

        /**
         * Gives the device the program is for, which says how long its gates take: a `durationof` or a
         * `stretch` of them needs it, to be converted or to have its outputs worked out. `qrace_control_compile`
         * uses the device it compiles for, whatever is given here. The options keep a copy.
         */
        public static void conversionOptionsSetDevice(QraceControlConversionOptions options, QraceControlDeviceConfig device) {
            try (Memory.Uses uses = new Memory.Uses(options, device)) {
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment deviceNative = uses.getPointer(device);
                check(Native.qrace_control_conversion_options_set_device(optionsNative, deviceNative));
            }
        }

        /**
         * Says how a `for` over a range is converted whose passes differ only in what a loop of the
         * instrument can step: `strategy` is a `QraceControlLoopStrategy`. It is such a loop unless the
         * strategy is `QRACE_CONTROL_LOOP_STRATEGY_UNROLLED`, which writes every loop out, pass after pass.
         */
        public static void conversionOptionsSetLoopStrategy(QraceControlConversionOptions options, long strategy) {
            try (Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                check(Native.qrace_control_conversion_options_set_loop_strategy(optionsNative, Memory.toU32(strategy)));
            }
        }

        /**
         * Sets the most operations the schedule may have; a program that needs more is
         * `QRACE_CONTROL_STATUS_UNSUPPORTED`.
         */
        public static void conversionOptionsSetMaxOperations(QraceControlConversionOptions options, long maxOperations) {
            try (Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                check(Native.qrace_control_conversion_options_set_max_operations(optionsNative, maxOperations));
            }
        }

        /**
         * Says how long `1dt` is, in seconds. What is not above 0 is refused by what converts with the
         * options.
         */
        public static void conversionOptionsSetTimeStep(QraceControlConversionOptions options, double timeStep) {
            try (Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                check(Native.qrace_control_conversion_options_set_time_step(optionsNative, timeStep));
            }
        }

        /**
         * Converts an OpenQASM 3 program to a schedule of gates that is run once, which
         * `qrace_control_compile_to_device` takes.
         *
         * `options` is null, or the values of the program's inputs and the files it includes. On success
         * `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
         */
        public static QraceControlSchedule convertToSchedule(String qasm, QraceControlConversionOptions options) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment scheduleNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_convert_to_schedule(Memory.text(arena, qasm), optionsNative, scheduleNative));
                return new QraceControlSchedule(scheduleNative.get(ADDRESS, 0));
            }
        }

        /**
         * Reads a device configuration from JSON or YAML text, as `qrace_control_hardware_config_read` reads a
         * hardware configuration. Free it with `qrace_control_device_config_free`.
         */
        public static QraceControlDeviceConfig deviceConfigRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment configNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_device_config_read(Memory.text(arena, text), format.value, configNative));
                return new QraceControlDeviceConfig(configNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes a device configuration to `*json`. Free it with `qrace_control_free_string`.
         */
        public static String deviceConfigToJson(QraceControlDeviceConfig config) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
                MemorySegment configNative = uses.getPointer(config);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_device_config_to_json(configNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes the version of the library that is loaded to `*version`, as `2027.1.8`. It may be
         * another than the one a program was compiled with. Free it with `qrace_control_free_string`.
         */
        public static String getVersion() {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment versionNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_get_version(versionNative));
                return takeText(versionNative.get(ADDRESS, 0));
            }
        }

        /**
         * Reads a hardware configuration from JSON or YAML text.
         *
         * On success `*config` is a handle to free with `qrace_control_hardware_config_free`; on failure it is
         * null. A configuration with an attribute it should not have, one of the wrong type or one out of
         * its range is `QRACE_CONTROL_INVALID_INPUT`.
         */
        public static QraceControlHardwareConfig hardwareConfigRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment configNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_hardware_config_read(Memory.text(arena, text), format.value, configNative));
                return new QraceControlHardwareConfig(configNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes a hardware configuration to `*json`. Free it with `qrace_control_free_string`.
         */
        public static String hardwareConfigToJson(QraceControlHardwareConfig config) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(config)) {
                MemorySegment configNative = uses.getPointer(config);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_hardware_config_to_json(configNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*values` the numbers, and to `*length` how many there are. The array is valid until
         * the numbers are freed, and null if there are none.
         */
        public static long[] numbersGet(QraceControlNumbers numbers) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(numbers)) {
                MemorySegment numbersNative = uses.getPointer(numbers);
                MemorySegment valuesNative = arena.allocate(8L, 8L);
                MemorySegment lengthNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_numbers_get(numbersNative, valuesNative, lengthNative));
                long[] valuesNativeRead = new long[Memory.count(valuesNative.get(ADDRESS, 0), lengthNative.get(JAVA_LONG, 0))];
                MemorySegment valuesNativeReadView = Memory.view(valuesNative.get(ADDRESS, 0), valuesNativeRead.length * 8L);
                for (int i = 0; i < valuesNativeRead.length; i++) {
                    valuesNativeRead[i] = valuesNativeReadView.get(JAVA_LONG, i * 8L);
                }
                return valuesNativeRead;
            }
        }

        /**
         * Makes an operation that does `body` only if the measurements with the `labels`, one at least,
         * came to 1 as `operator`, a `QraceControlTriggerOperator`, says: with one label, if its last
         * measurement came to 1. The body is copied.
         */
        public static QraceControlOperation operationConditional(QraceControlOperation body, String[] labels, long operator) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(body)) {
                MemorySegment bodyNative = uses.getPointer(body);
                MemorySegment labelsNative = Memory.allocate(arena, 8L, 8L, labels.length);
                for (int i = 0; i < labels.length; i++) {
                    labelsNative.set(ADDRESS, i * 8L, Memory.text(arena, labels[i]));
                }
                long labelCountNative = Memory.length("label_count", labels.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_conditional(bodyNative, labelsNative, labelCountNative, Memory.toU32(operator), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a measurement of a qubit that, if it is found in 1, turns it to 0 with an `X`.
         * `acq_label` and `average_segment_repetitions` are as for `qrace_control_operation_measure`.
         */
        public static QraceControlOperation operationConditionalReset(String qubit, String acqLabel, Boolean averageSegmentRepetitions) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
                if (averageSegmentRepetitions != null) {
                    averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                    averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_conditional_reset(Memory.text(arena, qubit), Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a Gaussian with its derivative on the other quadrature. `sigma` is an eighth of the
         * duration if it is null. The clock is not optional.
         */
        public static QraceControlOperation operationDragPulse(double amplitude, double beta, double duration, String port, String clock, Double sigma, double phase) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment sigmaNative = MemorySegment.NULL;
                if (sigma != null) {
                    sigmaNative = arena.allocate(8L, 8L);
                    sigmaNative.set(JAVA_DOUBLE, 0, sigma);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_drag_pulse(amplitude, beta, duration, Memory.text(arena, port), Memory.text(arena, clock), sigmaNative, phase, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a gate that is no more than its qubits: `qubits` are one for
         * a gate on one qubit, the control and the target for `QRACE_CONTROL_GATE_CZ` and `QRACE_CONTROL_GATE_CNOT`, and
         * one or more for `QRACE_CONTROL_GATE_H` and `QRACE_CONTROL_GATE_RESET`. `overrides` replace values of the device
         * configuration for this gate.
         *
         * On success `*operation` is a handle to free with `qrace_control_operation_free`; on failure it is null.
         * Each function that makes an operation does so, and fails with `QRACE_CONTROL_INVALID_INPUT` for a value
         * the operation cannot have.
         */
        public static QraceControlOperation operationGate(QraceControlGate gate, String[] qubits, QraceControlDeviceOverride[] overrides) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
                for (int i = 0; i < qubits.length; i++) {
                    qubitsNative.set(ADDRESS, i * 8L, Memory.text(arena, qubits[i]));
                }
                long qubitCountNative = Memory.length("qubit_count", qubits.length);
                MemorySegment overridesNative = Memory.allocate(arena, QraceControlDeviceOverride.SIZE, QraceControlDeviceOverride.ALIGNMENT, overrides.length);
                for (int i = 0; i < overrides.length; i++) {
                    overrides[i].write(overridesNative, i * QraceControlDeviceOverride.SIZE, arena);
                }
                long overrideCountNative = Memory.length("override_count", overrides.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_gate(gate.value, qubitsNative, qubitCountNative, overridesNative, overrideCountNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a Gaussian. `sigma` is an eighth of the duration if it is null.
         */
        public static QraceControlOperation operationGaussPulse(double amplitude, double duration, String port, String clock, Double sigma, double phase) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment sigmaNative = MemorySegment.NULL;
                if (sigma != null) {
                    sigmaNative = arena.allocate(8L, 8L);
                    sigmaNative.set(JAVA_DOUBLE, 0, sigma);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_gauss_pulse(amplitude, duration, Memory.text(arena, port), Memory.text(arena, clock), sigmaNative, phase, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes nothing, for `duration` seconds.
         */
        public static QraceControlOperation operationIdlePulse(double duration) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_idle_pulse(duration, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes an integration of the input against weights: real ones for each path, spread evenly
         * over `duration`, or a square window if they are null. A null `duration` is a nanosecond per
         * weight. Its repetitions are averaged unless `average_segment_repetitions` points to false.
         */
        public static QraceControlOperation operationIqIntegration(String port, String clock, Double duration, String acqLabel, double[] weightsA, double[] weightsB, Boolean averageSegmentRepetitions) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment durationNative = MemorySegment.NULL;
                if (duration != null) {
                    durationNative = arena.allocate(8L, 8L);
                    durationNative.set(JAVA_DOUBLE, 0, duration);
                }
                MemorySegment weightsANative = Memory.allocate(arena, 8L, 8L, weightsA.length);
                for (int i = 0; i < weightsA.length; i++) {
                    weightsANative.set(JAVA_DOUBLE, i * 8L, weightsA[i]);
                }
                MemorySegment weightsBNative = Memory.allocate(arena, 8L, 8L, weightsB.length);
                for (int i = 0; i < weightsB.length; i++) {
                    weightsBNative.set(JAVA_DOUBLE, i * 8L, weightsB[i]);
                }
                long weightsCountNative = Memory.length("weights_count", weightsA.length, weightsB.length);
                MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
                if (averageSegmentRepetitions != null) {
                    averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                    averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_iq_integration(Memory.text(arena, port), Memory.text(arena, clock), durationNative, Memory.text(arena, acqLabel), weightsANative, weightsBNative, weightsCountNative, averageSegmentRepetitionsNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes an operation that does `body` `repetitions` times, one after the other, as `strategy`,
         * a `QraceControlLoopStrategy`, says. The body is copied.
         */
        public static QraceControlOperation operationLoop(QraceControlOperation body, long repetitions, long strategy) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(body)) {
                MemorySegment bodyNative = uses.getPointer(body);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_loop(bodyNative, Memory.toU32(repetitions), Memory.toU32(strategy), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a digital output high for a while.
         */
        public static QraceControlOperation operationMarkerPulse(double duration, String port, String clock, double fineStartDelay, double fineEndDelay) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_marker_pulse(duration, Memory.text(arena, port), Memory.text(arena, clock), fineStartDelay, fineEndDelay, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a measurement of qubits. The result is returned under `acq_label`, the device's if it is
         * null, by the protocol `acq_protocol`, such as `ThresholdedAcquisition`, `SSBIntegrationComplex`
         * if it is null. Its repetitions are averaged unless `average_segment_repetitions` points to
         * false. `feedback_trigger_label` is the name its result is sent under to a conditional
         * operation, or null.
         */
        public static QraceControlOperation operationMeasure(String[] qubits, String acqLabel, String acqProtocol, Boolean averageSegmentRepetitions, String feedbackTriggerLabel, QraceControlDeviceOverride[] overrides) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment qubitsNative = Memory.allocate(arena, 8L, 8L, qubits.length);
                for (int i = 0; i < qubits.length; i++) {
                    qubitsNative.set(ADDRESS, i * 8L, Memory.text(arena, qubits[i]));
                }
                long qubitCountNative = Memory.length("qubit_count", qubits.length);
                MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
                if (averageSegmentRepetitions != null) {
                    averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                    averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
                }
                MemorySegment overridesNative = Memory.allocate(arena, QraceControlDeviceOverride.SIZE, QraceControlDeviceOverride.ALIGNMENT, overrides.length);
                for (int i = 0; i < overrides.length; i++) {
                    overrides[i].write(overridesNative, i * QraceControlDeviceOverride.SIZE, arena);
                }
                long overrideCountNative = Memory.length("override_count", overrides.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_measure(qubitsNative, qubitCountNative, Memory.text(arena, acqLabel), Memory.text(arena, acqProtocol), averageSegmentRepetitionsNative, Memory.text(arena, feedbackTriggerLabel), overridesNative, overrideCountNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a pulse of `count` samples, each at its time in `t_samples` from the start of the
         * pulse, interpolated onto the instrument's time grid as `interpolation`, a
         * `QraceControlInterpolation`, says. `amplitude` scales them; null is 1.
         */
        public static QraceControlOperation operationNumericalPulse(QraceControlComplex[] samples, double[] tSamples, String port, String clock, QraceControlComplex amplitude, long interpolation, double phase) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment samplesNative = Memory.allocate(arena, QraceControlComplex.SIZE, QraceControlComplex.ALIGNMENT, samples.length);
                for (int i = 0; i < samples.length; i++) {
                    samples[i].write(samplesNative, i * QraceControlComplex.SIZE, arena);
                }
                MemorySegment tSamplesNative = Memory.allocate(arena, 8L, 8L, tSamples.length);
                for (int i = 0; i < tSamples.length; i++) {
                    tSamplesNative.set(JAVA_DOUBLE, i * 8L, tSamples[i]);
                }
                long countNative = Memory.length("count", samples.length, tSamples.length);
                MemorySegment amplitudeNative = MemorySegment.NULL;
                if (amplitude != null) {
                    amplitudeNative = arena.allocate(QraceControlComplex.SIZE, QraceControlComplex.ALIGNMENT);
                    amplitude.write(amplitudeNative, 0, arena);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_numerical_pulse(samplesNative, tSamplesNative, countNative, Memory.text(arena, port), Memory.text(arena, clock), amplitudeNative, Memory.toU32(interpolation), phase, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a line from zero to the amplitude.
         */
        public static QraceControlOperation operationRampPulse(double amplitude, double duration, String port, String clock, double phase) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_ramp_pulse(amplitude, duration, Memory.text(arena, port), Memory.text(arena, clock), phase, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a reading of the phase a clock has by then, under a name.
         */
        public static QraceControlOperation operationReadClockPhase(String clock, String reading) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_read_clock_phase(Memory.text(arena, clock), Memory.text(arena, reading), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a reset of the phase of a clock to 0.
         */
        public static QraceControlOperation operationResetClockPhase(String clock) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_reset_clock_phase(Memory.text(arena, clock), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a rotation by `theta` about the axis in the equator at the angle `phi` from x.
         */
        public static QraceControlOperation operationRxy(double theta, double phi, String qubit, QraceControlDeviceOverride[] overrides) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment overridesNative = Memory.allocate(arena, QraceControlDeviceOverride.SIZE, QraceControlDeviceOverride.ALIGNMENT, overrides.length);
                for (int i = 0; i < overrides.length; i++) {
                    overrides[i].write(overridesNative, i * QraceControlDeviceOverride.SIZE, arena);
                }
                long overrideCountNative = Memory.length("override_count", overrides.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_rxy(theta, phi, Memory.text(arena, qubit), overridesNative, overrideCountNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a rotation by `theta` about z.
         */
        public static QraceControlOperation operationRz(double theta, String qubit, QraceControlDeviceOverride[] overrides) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment overridesNative = Memory.allocate(arena, QraceControlDeviceOverride.SIZE, QraceControlDeviceOverride.ALIGNMENT, overrides.length);
                for (int i = 0; i < overrides.length; i++) {
                    overrides[i].write(overridesNative, i * QraceControlDeviceOverride.SIZE, arena);
                }
                long overrideCountNative = Memory.length("override_count", overrides.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_rz(theta, Memory.text(arena, qubit), overridesNative, overrideCountNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a schedule an operation of another, done as one. It is copied.
         */
        public static QraceControlOperation operationSchedule(QraceControlSchedule schedule) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule)) {
                MemorySegment scheduleNative = uses.getPointer(schedule);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_schedule(scheduleNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a setting of the frequency of a clock; a null `frequency` returns it to its own.
         */
        public static QraceControlOperation operationSetClockFrequency(String clock, Double frequency) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment frequencyNative = MemorySegment.NULL;
                if (frequency != null) {
                    frequencyNative = arena.allocate(8L, 8L);
                    frequencyNative.set(JAVA_DOUBLE, 0, frequency);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_set_clock_frequency(Memory.text(arena, clock), frequencyNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a setting of the phase of a clock, whatever it was shifted by before.
         */
        public static QraceControlOperation operationSetClockPhase(double phase, String clock) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_set_clock_phase(phase, Memory.text(arena, clock), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a setting of the phase of a clock to `phase` degrees and each of the `count`
         * readings times its factor.
         */
        public static QraceControlOperation operationSetClockPhaseByReadings(double phase, String clock, String[] names, double[] factors) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
                for (int i = 0; i < names.length; i++) {
                    namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
                }
                MemorySegment factorsNative = Memory.allocate(arena, 8L, 8L, factors.length);
                for (int i = 0; i < factors.length; i++) {
                    factorsNative.set(JAVA_DOUBLE, i * 8L, factors[i]);
                }
                long countNative = Memory.length("count", names.length, factors.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_set_clock_phase_by_readings(phase, Memory.text(arena, clock), namesNative, factorsNative, countNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a shift of the phase of a clock.
         */
        public static QraceControlOperation operationShiftClockPhase(double phaseShift, String clock) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_shift_clock_phase(phaseShift, Memory.text(arena, clock), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a shift of the phase of a clock by `phase_shift` degrees and by each of the `count`
         * readings times its factor.
         */
        public static QraceControlOperation operationShiftClockPhaseByReadings(double phaseShift, String clock, String[] names, double[] factors) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
                for (int i = 0; i < names.length; i++) {
                    namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
                }
                MemorySegment factorsNative = Memory.allocate(arena, 8L, 8L, factors.length);
                for (int i = 0; i < factors.length; i++) {
                    factorsNative.set(JAVA_DOUBLE, i * 8L, factors[i]);
                }
                long countNative = Memory.length("count", names.length, factors.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_shift_clock_phase_by_readings(phaseShift, Memory.text(arena, clock), namesNative, factorsNative, countNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a square with Hann-shaped edges.
         */
        public static QraceControlOperation operationSoftSquarePulse(double amplitude, double duration, String port, String clock, double phase) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_soft_square_pulse(amplitude, duration, Memory.text(arena, port), Memory.text(arena, clock), phase, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a pulse of a constant amplitude. A null `clock` is `cl0.baseband`, as for each pulse
         * that has a default clock.
         */
        public static QraceControlOperation operationSquarePulse(QraceControlComplex amplitude, double duration, String port, String clock, double phase) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment amplitudeNative = arena.allocate(QraceControlComplex.SIZE, QraceControlComplex.ALIGNMENT);
                amplitude.write(amplitudeNative, 0, arena);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_square_pulse(amplitudeNative, duration, Memory.text(arena, port), Memory.text(arena, clock), phase, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a pulse of which a parameter steps each pass of the loop it is in: what `operation`
         * is given in the first pass, and `step` more in each pass after it. The parameter is the
         * amplitude of a pulse, the frequency of a `SetClockFrequency` in Hz, the shift of a
         * `ShiftClockPhase` in degrees, or the duration of an `IdlePulse` in seconds. `operation` is
         * copied.
         */
        public static QraceControlOperation operationStepped(QraceControlOperation operation, double step) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(operation)) {
                MemorySegment operationNative = uses.getPointer(operation);
                MemorySegment steppedNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_stepped(operationNative, step, steppedNative));
                return new QraceControlOperation(steppedNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a wait of `duration` seconds and of each of the `count` stretches times its factor,
         * which compiling for a device solves.
         */
        public static QraceControlOperation operationStretchDelay(double duration, String[] names, double[] factors) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment namesNative = Memory.allocate(arena, 8L, 8L, names.length);
                for (int i = 0; i < names.length; i++) {
                    namesNative.set(ADDRESS, i * 8L, Memory.text(arena, names[i]));
                }
                MemorySegment factorsNative = Memory.allocate(arena, 8L, 8L, factors.length);
                for (int i = 0; i < factors.length; i++) {
                    factorsNative.set(JAVA_DOUBLE, i * 8L, factors[i]);
                }
                long countNative = Memory.length("count", names.length, factors.length);
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_stretch_delay(duration, namesNative, factorsNative, countNative, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a point where lines meet, which the lines with a stretch end at.
         */
        public static QraceControlOperation operationSynchronize() {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_synchronize(operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes an integration of the input whose result, rotated by `acq_rotation` degrees, is
         * compared with `acq_threshold`. `feedback_trigger_label` is the name the result is sent under
         * to a conditional operation, or null.
         */
        public static QraceControlOperation operationThresholdedIqIntegration(String port, String clock, double duration, String acqLabel, double acqRotation, double acqThreshold, Boolean averageSegmentRepetitions, String feedbackTriggerLabel) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
                if (averageSegmentRepetitions != null) {
                    averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                    averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_thresholded_iq_integration(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.text(arena, acqLabel), acqRotation, acqThreshold, averageSegmentRepetitionsNative, Memory.text(arena, feedbackTriggerLabel), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a count of the triggers on an input compared with `threshold`: 1 for the counts
         * `feedback_trigger_condition`, a `QraceControlTriggerCondition`, names.
         */
        public static QraceControlOperation operationThresholdedTriggerCount(String port, String clock, double duration, long threshold, long feedbackTriggerCondition, String acqLabel, Boolean averageSegmentRepetitions, String feedbackTriggerLabel) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
                if (averageSegmentRepetitions != null) {
                    averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                    averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_thresholded_trigger_count(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.toU32(threshold), Memory.toU32(feedbackTriggerCondition), Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, Memory.text(arena, feedbackTriggerLabel), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes the mark of the instant that time tags with `QRACE_CONTROL_TIME_REF_TIMESTAMP` are counted from.
         */
        public static QraceControlOperation operationTimestamp(String port, String clock) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_timestamp(Memory.text(arena, port), Memory.text(arena, clock), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a record of the time of one trigger on an input: the one `time_source`, a
         * `QraceControlTimeSource`, names, counted from what `time_ref`, a `QraceControlTimeRef`, names. A null clock is
         * `digital`, as for each operation on a digital port. `time_ref_port` is the port whose first
         * trigger the time is counted from with `QRACE_CONTROL_TIME_REF_PORT`, and null otherwise.
         */
        public static QraceControlOperation operationTimetag(double duration, String port, String clock, String acqLabel, Boolean averageSegmentRepetitions, long timeSource, long timeRef, String timeRefPort, double fineStartDelay, double fineEndDelay) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
                if (averageSegmentRepetitions != null) {
                    averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                    averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_timetag(duration, Memory.text(arena, port), Memory.text(arena, clock), Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, Memory.toU32(timeSource), Memory.toU32(timeRef), Memory.text(arena, timeRefPort), fineStartDelay, fineEndDelay, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a record of the times of all the triggers on an input, as `qrace_control_operation_timetag`
         * counts them.
         */
        public static QraceControlOperation operationTimetagTrace(double duration, String port, String clock, String acqLabel, long timeRef, String timeRefPort, double fineStartDelay, double fineEndDelay) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_timetag_trace(duration, Memory.text(arena, port), Memory.text(arena, clock), Memory.text(arena, acqLabel), Memory.toU32(timeRef), Memory.text(arena, timeRefPort), fineStartDelay, fineEndDelay, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a recording of the raw input.
         */
        public static QraceControlOperation operationTrace(double duration, String port, String clock, String acqLabel) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_trace(duration, Memory.text(arena, port), Memory.text(arena, clock), Memory.text(arena, acqLabel), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a count of the triggers on an input. The window opens `fine_start_delay` seconds after
         * the operation starts and closes `fine_end_delay` seconds after it ends, finer than a
         * nanosecond.
         */
        public static QraceControlOperation operationTriggerCount(String port, String clock, double duration, String acqLabel, Boolean averageSegmentRepetitions, double fineStartDelay, double fineEndDelay) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment averageSegmentRepetitionsNative = MemorySegment.NULL;
                if (averageSegmentRepetitions != null) {
                    averageSegmentRepetitionsNative = arena.allocate(1L, 1L);
                    averageSegmentRepetitionsNative.set(JAVA_BOOLEAN, 0, averageSegmentRepetitions);
                }
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_trigger_count(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.text(arena, acqLabel), averageSegmentRepetitionsNative, fineStartDelay, fineEndDelay, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a count of the triggers on an input that keeps how many repetitions had each count.
         */
        public static QraceControlOperation operationTriggerCountDistribution(String port, String clock, double duration, String acqLabel, double fineStartDelay, double fineEndDelay) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_trigger_count_distribution(Memory.text(arena, port), Memory.text(arena, clock), duration, Memory.text(arena, acqLabel), fineStartDelay, fineEndDelay, operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a constant output level, which holds until it is set again.
         */
        public static QraceControlOperation operationVoltageOffset(double offsetPathI, double offsetPathQ, String port, String clock) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment operationNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_operation_voltage_offset(offsetPathI, offsetPathQ, Memory.text(arena, port), Memory.text(arena, clock), operationNative));
                return new QraceControlOperation(operationNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*output` the output at `index`, from 0; they are in the order of their names as
         * strings. Its pointers are valid until the outputs are freed.
         */
        public static QraceControlOutput outputsGet(QraceControlOutputs outputs, long index) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(outputs)) {
                MemorySegment outputsNative = uses.getPointer(outputs);
                MemorySegment outputNative = arena.allocate(QraceControlOutput.SIZE, QraceControlOutput.ALIGNMENT);
                check(Native.qrace_control_outputs_get(outputsNative, index, outputNative));
                return QraceControlOutput.read(outputNative, 0);
            }
        }

        /**
         * Writes to `*count` how many outputs there are.
         */
        public static long outputsGetCount(QraceControlOutputs outputs) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(outputs)) {
                MemorySegment outputsNative = uses.getPointer(outputs);
                MemorySegment countNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_outputs_get_count(outputsNative, countNative));
                return countNative.get(JAVA_LONG, 0);
            }
        }

        /**
         * Reads what a program, and the files it includes, declare, without converting it.
         *
         * `options` is null, or gives the files the program includes. `*json` becomes an object of
         * `qubit_registers` and `bit_registers` (each `name`, `size`, `is_global`),
         * `highest_hardware_qubit` (a number or null), `calibrations` (`name`, `qubits`,
         * `argument_count`, `has_result`), `externs` (`name`, `argument_count`) and `frames` (names).
         * Free it with
         * `qrace_control_free_string`.
         */
        public static String qasmInspect(String qasm, QraceControlConversionOptions options) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(options)) {
                MemorySegment optionsNative = uses.getPointer(options);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qasm_inspect(Memory.text(arena, qasm), optionsNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Parses an OpenQASM 3 program.
         *
         * `*json` becomes the syntax tree, in the shape of the Python package `openqasm3`: each node
         * an object with its type under `node`. Free it with `qrace_control_free_string`.
         */
        public static String qasmParse(String qasm) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qasm_parse(Memory.text(arena, qasm), jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Arms the sequencers of prepared instructions, to be started by
         * `qrace_control_qblox_start_all_sequencers`. Anything still running on the cluster is stopped first,
         * and what the sequencers acquired before is cleared. Clusters joined by SYNQ play together
         * when each is armed before any is started.
         */
        public static void qbloxArm(QraceControlQbloxCluster cluster, QraceControlClusterInstructions instructions) {
            try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment instructionsNative = uses.getPointer(instructions);
                check(Native.qrace_control_qblox_arm(clusterNative, instructionsNative));
            }
        }

        /**
         * Readies a sequencer to start. What it acquired before is kept until `delete_acquisition_data`.
         */
        public static void qbloxArmSequencer(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_arm_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
            }
        }

        /**
         * Empties the cluster's error queue. Fails with `QRACE_CONTROL_INSTRUMENT_ERROR` if it held anything.
         */
        public static void qbloxCheckErrorQueue(QraceControlQbloxCluster cluster) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_check_error_queue(clusterNative));
            }
        }

        /**
         * Compiles a timed schedule for the Qblox clusters of a hardware configuration.
         *
         * On success `*compiled` is a handle to free with `qrace_control_compiled_instructions_free`; on failure it
         * is null. `qrace_control_compiled_instructions_get_cluster` gives the instructions of each cluster.
         */
        public static QraceControlCompiledInstructions qbloxCompile(QraceControlTimedSchedule schedule, QraceControlHardwareConfig hardware) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule, hardware)) {
                MemorySegment scheduleNative = uses.getPointer(schedule);
                MemorySegment hardwareNative = uses.getPointer(hardware);
                MemorySegment compiledNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_compile(scheduleNative, hardwareNative, compiledNative));
                return new QraceControlCompiledInstructions(compiledNative.get(ADDRESS, 0));
            }
        }

        /**
         * Connects to the cluster at `address`: a host, or a `host:port` (the port defaults to 5025).
         *
         * `timeout_ms` bounds the connection attempt and every later exchange with the cluster.
         * On success `*cluster` is a handle to close with `qrace_control_qblox_close`; on failure it is null.
         */
        public static QraceControlQbloxCluster qbloxConnect(String address, long timeoutMs) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment clusterNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_connect(Memory.text(arena, address), Memory.toU32(timeoutMs), clusterNative));
                return new QraceControlQbloxCluster(clusterNative.get(ADDRESS, 0));
            }
        }

        /**
         * Clears what a sequencer acquired, keeping its acquisitions.
         */
        public static void qbloxDeleteAcquisitionData(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_delete_acquisition_data(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
            }
        }

        /**
         * Writes to `*channels` the inputs a sequencer's acquisition paths are connected to, as
         * `qrace_control_qblox_get_channel_map` does for outputs. Readout modules only.
         */
        public static QraceControlChannels qbloxGetAcquisitionChannelMap(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment channelsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_acquisition_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), channelsNative));
                return new QraceControlChannels(channelsNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*acquisitions` a handle of everything a sequencer acquired, by acquisition name,
         * which `qrace_control_acquisitions_get_count` and `qrace_control_acquisitions_get` read as arrays. Free it with
         * `qrace_control_acquisitions_free`; on failure it is null.
         */
        public static QraceControlAcquisitions qbloxGetAcquisitions(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment acquisitionsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_acquisitions(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), acquisitionsNative));
                return new QraceControlAcquisitions(acquisitionsNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*channels` a handle of the outputs a sequencer's paths are connected to, which
         * `qrace_control_channels_get` reads. Free it with `qrace_control_channels_free`; on failure it is null.
         */
        public static QraceControlChannels qbloxGetChannelMap(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment channelsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), channelsNative));
                return new QraceControlChannels(channelsNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*identity` what the cluster said it is when it was connected to. Its strings are
         * valid until the cluster is closed.
         */
        public static QraceControlIdentity qbloxGetIdentity(QraceControlQbloxCluster cluster) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment identityNative = arena.allocate(QraceControlIdentity.SIZE, QraceControlIdentity.ALIGNMENT);
                check(Native.qrace_control_qblox_get_identity(clusterNative, identityNative));
                return QraceControlIdentity.read(identityNative, 0);
            }
        }

        /**
         * Writes to `*json` the configuration of a channel of a QTM. Free it with `qrace_control_free_string`.
         * Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that is not a QTM.
         */
        public static String qbloxGetIoChannelConfig(QraceControlQbloxCluster cluster, long slot, long channel) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_io_channel_config(clusterNative, Memory.toU32(slot), Memory.toU32(channel), jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*json` what the scope of a channel of a QTM recorded since it was last read: a
         * JSON list of its level each nanosecond, or of `[kind, time]` for each event, as the
         * channel's `scope_mode` says. Free it with `qrace_control_free_string`.
         */
        public static String qbloxGetIoChannelScopeData(QraceControlQbloxCluster cluster, long slot, long channel) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_io_channel_scope_data(clusterNative, Memory.toU32(slot), Memory.toU32(channel), jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*module` the module at `index`, from 0, in the order of the slots. Its strings are
         * valid until the cluster is closed.
         */
        public static QraceControlModule qbloxGetModule(QraceControlQbloxCluster cluster, long index) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment moduleNative = arena.allocate(QraceControlModule.SIZE, QraceControlModule.ALIGNMENT);
                check(Native.qrace_control_qblox_get_module(clusterNative, index, moduleNative));
                return QraceControlModule.read(moduleNative, 0);
            }
        }

        /**
         * Writes to `*count` how many modules were in the cluster when it was connected to.
         */
        public static long qbloxGetModuleCount(QraceControlQbloxCluster cluster) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment countNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_module_count(clusterNative, countNative));
                return countNative.get(JAVA_LONG, 0);
            }
        }

        /**
         * Writes a setting of a module to `*value`. The parameters are those of
         * `qrace_control_qblox_set_module_parameter`.
         */
        public static double qbloxGetModuleParameter(QraceControlQbloxCluster cluster, long slot, QraceControlModuleParameter parameter, long index) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment valueNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_module_parameter(clusterNative, Memory.toU32(slot), parameter.value, Memory.toU32(index), valueNative));
                return valueNative.get(JAVA_DOUBLE, 0);
            }
        }

        /**
         * Writes to `*results` a handle of what a run of the instructions measured, by acquisition
         * label, which `qrace_control_results_get_count` and `qrace_control_results_get` read as arrays. Call it after
         * `qrace_control_qblox_wait_done`. Free it with `qrace_control_results_free`; on failure it is null.
         */
        public static QraceControlResults qbloxGetResults(QraceControlQbloxCluster cluster, QraceControlClusterInstructions instructions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment instructionsNative = uses.getPointer(instructions);
                MemorySegment resultsNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_results(clusterNative, instructionsNative, resultsNative));
                return new QraceControlResults(resultsNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*control` a handle to what stops the run of the cluster. Free it with
         * `qrace_control_run_control_free`; on failure it is null.
         *
         * Ask for it before the run is waited for: the cluster is used by one thread at a time. The
         * control is then used from another thread.
         */
        public static QraceControlRunControl qbloxGetRunControl(QraceControlQbloxCluster cluster) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment controlNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_run_control(clusterNative, controlNative));
                return new QraceControlRunControl(controlNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*json` the configuration of a readout module's scope, which records raw input.
         * Free it with `qrace_control_free_string`. Fails with `QRACE_CONTROL_INVALID_INPUT` on a module that does not
         * acquire.
         */
        public static String qbloxGetScopeConfig(QraceControlQbloxCluster cluster, long slot) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_scope_config(clusterNative, Memory.toU32(slot), jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes the whole configuration of a sequencer to `*json`, as the cluster keeps it. Free it
         * with `qrace_control_free_string`.
         */
        public static String qbloxGetSequencerConfig(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_sequencer_config(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*report` a handle of a sequencer's status, state and flags, which
         * `qrace_control_sequencer_report_get` reads. Free it with `qrace_control_sequencer_report_free`; on failure it is
         * null.
         */
        public static QraceControlSequencerReport qbloxGetSequencerStatus(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment reportNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_get_sequencer_status(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), reportNative));
                return new QraceControlSequencerReport(reportNative.get(ADDRESS, 0));
            }
        }

        /**
         * Joins the bits of a register into one number for each repetition: bit `k` of the number is
         * what `register[k]` was measured as.
         *
         * `results` are `count` acquisition labels and what they measured, as `qrace_control_results_get` writes
         * them; arrays a kind of values does not use may be null. `register` is the name of a register of
         * bits, or of one bit. On success `*numbers` is a handle, which `qrace_control_numbers_get` reads, to free
         * with `qrace_control_numbers_free`; on failure it is null. A result whose enums are none of theirs, whose
         * kind of values its protocol and bin mode do not have, or whose label is given twice is
         * `QRACE_CONTROL_INVALID_INPUT`, as is what is not a bit of the register.
         */
        public static QraceControlNumbers qbloxJoinBits(QraceControlAcquisitionResult[] results, String register) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment resultsNative = Memory.allocate(arena, QraceControlAcquisitionResult.SIZE, QraceControlAcquisitionResult.ALIGNMENT, results.length);
                for (int i = 0; i < results.length; i++) {
                    results[i].write(resultsNative, i * QraceControlAcquisitionResult.SIZE, arena);
                }
                long countNative = Memory.length("count", results.length);
                MemorySegment numbersNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_join_bits(resultsNative, countNative, Memory.text(arena, register), numbersNative));
                return new QraceControlNumbers(numbersNative.get(ADDRESS, 0));
            }
        }

        /**
         * Sets the cluster up to run one cluster's instructions: its settings, and each sequencer's
         * program, waveforms, weights and acquisitions.
         */
        public static void qbloxPrepare(QraceControlQbloxCluster cluster, QraceControlClusterInstructions instructions) {
            try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment instructionsNative = uses.getPointer(instructions);
                check(Native.qrace_control_qblox_prepare(clusterNative, instructionsNative));
            }
        }

        /**
         * Connects a sequencer's acquisition paths to the module's inputs. Readout modules only.
         */
        public static void qbloxSetAcquisitionChannelMap(QraceControlQbloxCluster cluster, long slot, long sequencer, QraceControlChannelMap map) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment mapNative = arena.allocate(QraceControlChannelMap.SIZE, QraceControlChannelMap.ALIGNMENT);
                map.write(mapNative, 0, arena);
                check(Native.qrace_control_qblox_set_acquisition_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), mapNative));
            }
        }

        /**
         * Connects a sequencer's paths to the module's outputs; a map of two empty lists disconnects it.
         */
        public static void qbloxSetChannelMap(QraceControlQbloxCluster cluster, long slot, long sequencer, QraceControlChannelMap map) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment mapNative = arena.allocate(QraceControlChannelMap.SIZE, QraceControlChannelMap.ALIGNMENT);
                map.write(mapNative, 0, arena);
                check(Native.qrace_control_qblox_set_channel_map(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), mapNative));
            }
        }

        /**
         * Sets a setting of a module that is one number. `index` says which output, input or oscillator
         * of the module.
         */
        public static void qbloxSetModuleParameter(QraceControlQbloxCluster cluster, long slot, QraceControlModuleParameter parameter, long index, double value) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_set_module_parameter(clusterNative, Memory.toU32(slot), parameter.value, Memory.toU32(index), value));
            }
        }

        /**
         * Takes the 10 MHz reference from the cluster's own clock, or from its reference input.
         */
        public static void qbloxSetReferenceSource(QraceControlQbloxCluster cluster, boolean isInternal) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_set_reference_source(clusterNative, isInternal));
            }
        }

        /**
         * Starts the sequencers of prepared instructions together: `qrace_control_qblox_arm`, then
         * `qrace_control_qblox_start_all_sequencers`.
         */
        public static void qbloxStart(QraceControlQbloxCluster cluster, QraceControlClusterInstructions instructions) {
            try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment instructionsNative = uses.getPointer(instructions);
                check(Native.qrace_control_qblox_start(clusterNative, instructionsNative));
            }
        }

        /**
         * Starts every armed sequencer of every module together.
         */
        public static void qbloxStartAllSequencers(QraceControlQbloxCluster cluster) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_start_all_sequencers(clusterNative));
            }
        }

        /**
         * Starts an armed sequencer.
         */
        public static void qbloxStartSequencer(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_start_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
            }
        }

        /**
         * Stops every sequencer of every module, armed ones included.
         */
        public static void qbloxStopAllSequencers(QraceControlQbloxCluster cluster) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_stop_all_sequencers(clusterNative));
            }
        }

        /**
         * Stops a sequencer.
         */
        public static void qbloxStopSequencer(QraceControlQbloxCluster cluster, long slot, long sequencer) {
            try (Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_stop_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer)));
            }
        }

        /**
         * Moves the trace the module's scope recorded into the acquisition `name` of a sequencer, where
         * `qrace_control_qblox_get_acquisitions` finds it.
         */
        public static void qbloxStoreScopeAcquisition(QraceControlQbloxCluster cluster, long slot, long sequencer, String name) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_store_scope_acquisition(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), Memory.text(arena, name)));
            }
        }

        /**
         * Sets some values of the configuration of a channel of a QTM and leaves the rest as it is.
         * `changes_json` is a JSON object from the name of a value, such as `out_mode`, to what to
         * set it to. Fails with `QRACE_CONTROL_INVALID_INPUT` if the configuration has no such value.
         */
        public static void qbloxUpdateIoChannelConfig(QraceControlQbloxCluster cluster, long slot, long channel, String changesJson) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_update_io_channel_config(clusterNative, Memory.toU32(slot), Memory.toU32(channel), Memory.text(arena, changesJson)));
            }
        }

        /**
         * Sets some values of a scope's configuration, as `qrace_control_qblox_update_sequencer_config` does
         * for a sequencer.
         */
        public static void qbloxUpdateScopeConfig(QraceControlQbloxCluster cluster, long slot, String changesJson) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_update_scope_config(clusterNative, Memory.toU32(slot), Memory.text(arena, changesJson)));
            }
        }

        /**
         * Sets some values of a sequencer's configuration and leaves the rest as it is.
         *
         * `changes_json` is an object: each key is a JSON pointer into the configuration, such as
         * `/awg/0/nco/freq_hz`, and its value is what to put there. Fails with `QRACE_CONTROL_INVALID_INPUT` if
         * the configuration has no such value.
         */
        public static void qbloxUpdateSequencerConfig(QraceControlQbloxCluster cluster, long slot, long sequencer, String changesJson) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                check(Native.qrace_control_qblox_update_sequencer_config(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), Memory.text(arena, changesJson)));
            }
        }

        /**
         * Replaces the sequence of a sequencer.
         */
        public static void qbloxUploadSequence(QraceControlQbloxCluster cluster, long slot, long sequencer, QraceControlSequence sequence) {
            try (Memory.Uses uses = new Memory.Uses(cluster, sequence)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment sequenceNative = uses.getPointer(sequence);
                check(Native.qrace_control_qblox_upload_sequence(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), sequenceNative));
            }
        }

        /**
         * Waits until every sequencer of the instructions has stopped. Fails with `QRACE_CONTROL_TIMEOUT`
         * if one is still running after `timeout_ms`, with `QRACE_CONTROL_INSTRUMENT_ERROR` if one stopped on an
         * error, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
         */
        public static void qbloxWaitDone(QraceControlQbloxCluster cluster, QraceControlClusterInstructions instructions, long timeoutMs) {
            try (Memory.Uses uses = new Memory.Uses(cluster, instructions)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment instructionsNative = uses.getPointer(instructions);
                check(Native.qrace_control_qblox_wait_done(clusterNative, instructionsNative, Memory.toU32(timeoutMs)));
            }
        }

        /**
         * Waits until a sequencer is no longer running, then writes its status to `*report` as
         * `qrace_control_qblox_get_sequencer_status` does. Fails with `QRACE_CONTROL_TIMEOUT` if it is still running after
         * `timeout_ms`, and with `QRACE_CONTROL_STOPPED` if `qrace_control_run_control_stop` stopped the run.
         */
        public static QraceControlSequencerReport qbloxWaitForSequencer(QraceControlQbloxCluster cluster, long slot, long sequencer, long timeoutMs) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(cluster)) {
                MemorySegment clusterNative = uses.getPointer(cluster);
                MemorySegment reportNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_qblox_wait_for_sequencer(clusterNative, Memory.toU32(slot), Memory.toU32(sequencer), Memory.toU32(timeoutMs), reportNative));
                return new QraceControlSequencerReport(reportNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*is_ramping` whether a call that ramps is under way on the rack: a set of a DAC
         * that has a ramp, or `qrace_control_spi_rack_set_dacs_zero`.
         */
        public static boolean rampControlIsRamping(QraceControlRampControl control) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(control)) {
                MemorySegment controlNative = uses.getPointer(control);
                MemorySegment isRampingNative = arena.allocate(1L, 1L);
                check(Native.qrace_control_ramp_control_is_ramping(controlNative, isRampingNative));
                return isRampingNative.get(JAVA_BOOLEAN, 0);
            }
        }

        /**
         * Stops the ramp that is under way on the rack, if one is: its DAC stays at the step it is
         * on, and the call that ramps returns `QRACE_CONTROL_STOPPED`. `qrace_control_spi_rack_set_dacs_zero` is stopped
         * as a whole. Does nothing if no ramp is under way.
         */
        public static void rampControlStop(QraceControlRampControl control) {
            try (Memory.Uses uses = new Memory.Uses(control)) {
                MemorySegment controlNative = uses.getPointer(control);
                check(Native.qrace_control_ramp_control_stop(controlNative));
            }
        }

        /**
         * Writes to `*result` what the acquisition label at `index`, from 0, measured; the labels are
         * in their order as strings. Its pointers are valid until the results are freed.
         */
        public static QraceControlAcquisitionResult resultsGet(QraceControlResults results, long index) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(results)) {
                MemorySegment resultsNative = uses.getPointer(results);
                MemorySegment resultNative = arena.allocate(QraceControlAcquisitionResult.SIZE, QraceControlAcquisitionResult.ALIGNMENT);
                check(Native.qrace_control_results_get(resultsNative, index, resultNative));
                return QraceControlAcquisitionResult.read(resultNative, 0);
            }
        }

        /**
         * Writes to `*count` how many acquisition labels the results hold.
         */
        public static long resultsGetCount(QraceControlResults results) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(results)) {
                MemorySegment resultsNative = uses.getPointer(results);
                MemorySegment countNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_results_get_count(resultsNative, countNative));
                return countNative.get(JAVA_LONG, 0);
            }
        }

        /**
         * Stops the run that was armed last: the call that waits for it stops every sequencer of the
         * cluster and returns `QRACE_CONTROL_STOPPED`, and so does one that waits for it later. The next run is
         * not stopped.
         */
        public static void runControlStop(QraceControlRunControl control) {
            try (Memory.Uses uses = new Memory.Uses(control)) {
                MemorySegment controlNative = uses.getPointer(control);
                check(Native.qrace_control_run_control_stop(controlNative));
            }
        }

        /**
         * Adds an operation where `placement` says, or, if it is null, where the one before it ends.
         * `constraints` are more places it may go. The operation is copied. The placement is checked
         * here: a label another operation has is `QRACE_CONTROL_INVALID_INPUT`. That each label it is placed
         * against is one an operation has is checked when the schedule is built.
         */
        public static void scheduleBuilderAdd(QraceControlScheduleBuilder builder, QraceControlOperation operation, QraceControlPlacement placement, QraceControlTimingConstraint[] constraints) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(builder, operation)) {
                MemorySegment builderNative = uses.getPointer(builder);
                MemorySegment operationNative = uses.getPointer(operation);
                MemorySegment placementNative = MemorySegment.NULL;
                if (placement != null) {
                    placementNative = arena.allocate(QraceControlPlacement.SIZE, QraceControlPlacement.ALIGNMENT);
                    placement.write(placementNative, 0, arena);
                }
                MemorySegment constraintsNative = Memory.allocate(arena, QraceControlTimingConstraint.SIZE, QraceControlTimingConstraint.ALIGNMENT, constraints.length);
                for (int i = 0; i < constraints.length; i++) {
                    constraints[i].write(constraintsNative, i * QraceControlTimingConstraint.SIZE, arena);
                }
                long constraintCountNative = Memory.length("constraint_count", constraints.length);
                check(Native.qrace_control_schedule_builder_add(builderNative, operationNative, placementNative, constraintsNative, constraintCountNative));
            }
        }

        /**
         * Writes to `*schedule` the schedule of the operations added so far, checked. The builder is
         * left as it is, to add to and build again.
         *
         * On success `*schedule` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
         */
        public static QraceControlSchedule scheduleBuilderBuild(QraceControlScheduleBuilder builder) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(builder)) {
                MemorySegment builderNative = uses.getPointer(builder);
                MemorySegment scheduleNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_schedule_builder_build(builderNative, scheduleNative));
                return new QraceControlSchedule(scheduleNative.get(ADDRESS, 0));
            }
        }

        /**
         * Starts a schedule called `name`, which may be null for none, run `repetitions` times.
         *
         * On success `*builder` is a handle to free with `qrace_control_schedule_builder_free`; on failure it is
         * null.
         */
        public static QraceControlScheduleBuilder scheduleBuilderNew(String name, long repetitions) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment builderNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_schedule_builder_new(Memory.text(arena, name), Memory.toU32(repetitions), builderNative));
                return new QraceControlScheduleBuilder(builderNative.get(ADDRESS, 0));
            }
        }

        /**
         * Gives a clock the frequency the schedule runs it at, in hertz, in place of the device
         * configuration's.
         */
        public static void scheduleBuilderSetClock(QraceControlScheduleBuilder builder, String clock, double frequency) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(builder)) {
                MemorySegment builderNative = uses.getPointer(builder);
                check(Native.qrace_control_schedule_builder_set_clock(builderNative, Memory.text(arena, clock), frequency));
            }
        }

        /**
         * Gives the schedule a length, in seconds: its operations end within it, and what follows it
         * waits for all of it.
         */
        public static void scheduleBuilderSetDuration(QraceControlScheduleBuilder builder, double duration) {
            try (Memory.Uses uses = new Memory.Uses(builder)) {
                MemorySegment builderNative = uses.getPointer(builder);
                check(Native.qrace_control_schedule_builder_set_duration(builderNative, duration));
            }
        }

        /**
         * Reads a schedule of gates and pulse-level operations from JSON: `name`, `repetitions`,
         * `clocks` and `operations`. Free it with `qrace_control_schedule_free`.
         */
        public static QraceControlSchedule scheduleRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment scheduleNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_schedule_read(Memory.text(arena, text), format.value, scheduleNative));
                return new QraceControlSchedule(scheduleNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes a schedule to `*json`. Free it with `qrace_control_free_string`.
         */
        public static String scheduleToJson(QraceControlSchedule schedule) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule)) {
                MemorySegment scheduleNative = uses.getPointer(schedule);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_schedule_to_json(scheduleNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a copy of a schedule that is run `repetitions` times, at least once. On success
         * `*repeated` is a handle to free with `qrace_control_schedule_free`; on failure it is null.
         */
        public static QraceControlSchedule scheduleWithRepetitions(QraceControlSchedule schedule, long repetitions) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule)) {
                MemorySegment scheduleNative = uses.getPointer(schedule);
                MemorySegment repeatedNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_schedule_with_repetitions(scheduleNative, Memory.toU32(repetitions), repeatedNative));
                return new QraceControlSchedule(repeatedNative.get(ADDRESS, 0));
            }
        }

        /**
         * Makes a sequence of a Q1ASM program, its waveforms, its weights and its acquisitions, which
         * `qrace_control_qblox_upload_sequence` takes. All of them are copied. An array with a count of 0 may be
         * null.
         *
         * On success `*sequence` is a handle to free with `qrace_control_sequence_free`; on failure it is null. A
         * program that is not ASCII or too long, a name a cluster cannot hold or that is given twice, and
         * a sample outside -1 to 1 are `QRACE_CONTROL_INVALID_INPUT`.
         */
        public static QraceControlSequence sequenceNew(String program, QraceControlWaveform[] waveforms, QraceControlWaveform[] weights, QraceControlAcquisitionSpec[] acquisitions) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment waveformsNative = Memory.allocate(arena, QraceControlWaveform.SIZE, QraceControlWaveform.ALIGNMENT, waveforms.length);
                for (int i = 0; i < waveforms.length; i++) {
                    waveforms[i].write(waveformsNative, i * QraceControlWaveform.SIZE, arena);
                }
                long waveformCountNative = Memory.length("waveform_count", waveforms.length);
                MemorySegment weightsNative = Memory.allocate(arena, QraceControlWaveform.SIZE, QraceControlWaveform.ALIGNMENT, weights.length);
                for (int i = 0; i < weights.length; i++) {
                    weights[i].write(weightsNative, i * QraceControlWaveform.SIZE, arena);
                }
                long weightCountNative = Memory.length("weight_count", weights.length);
                MemorySegment acquisitionsNative = Memory.allocate(arena, QraceControlAcquisitionSpec.SIZE, QraceControlAcquisitionSpec.ALIGNMENT, acquisitions.length);
                for (int i = 0; i < acquisitions.length; i++) {
                    acquisitions[i].write(acquisitionsNative, i * QraceControlAcquisitionSpec.SIZE, arena);
                }
                long acquisitionCountNative = Memory.length("acquisition_count", acquisitions.length);
                MemorySegment sequenceNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_sequence_new(Memory.text(arena, program), waveformsNative, waveformCountNative, weightsNative, weightCountNative, acquisitionsNative, acquisitionCountNative, sequenceNative));
                return new QraceControlSequence(sequenceNative.get(ADDRESS, 0));
            }
        }

        /**
         * Reads what a sequencer runs from JSON, in the layout of qblox-instruments' sequence files:
         * `program`, and `waveforms`, `weights` and `acquisitions` by name, each of which may be left
         * out; one that is `null` counts as left out. It is checked as `qrace_control_sequence_new` checks it. An attribute a sequence lacks, a name that
         * is given twice and a list where an object belongs are refused. Free it with
         * `qrace_control_sequence_free`.
         */
        public static QraceControlSequence sequenceRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment sequenceNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_sequence_read(Memory.text(arena, text), format.value, sequenceNative));
                return new QraceControlSequence(sequenceNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes to `*status` the status a report holds. Its pointers are valid until the report is
         * freed.
         */
        public static QraceControlSequencerStatus sequencerReportGet(QraceControlSequencerReport report) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(report)) {
                MemorySegment reportNative = uses.getPointer(report);
                MemorySegment statusNative = arena.allocate(QraceControlSequencerStatus.SIZE, QraceControlSequencerStatus.ALIGNMENT);
                check(Native.qrace_control_sequencer_report_get(reportNative, statusNative));
                return QraceControlSequencerStatus.read(statusNative, 0);
            }
        }

        /**
         * Adds the couplers of an SPI configuration, to set the current of each by its name: the S4g that
         * each is on, unless it was added before, and the ramp of its DAC. Nothing that the rack outputs
         * changes. `spi_config` is the text of an `spi_config.toml`, which qrace-tuner reads too.
         */
        public static void spiRackAddCouplers(QraceControlSpiRack rack, String spiConfig) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_add_couplers(rackNative, Memory.text(arena, spiConfig)));
            }
        }

        /**
         * Says that the module at `address`, 1 to 15, is of `module_type`, and reads its DACs.
         * Nothing they output changes. A module is added before its DACs are used.
         */
        public static void spiRackAddSpiModule(QraceControlSpiRack rack, int address, QraceControlSpiModuleType moduleType) {
            try (Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_add_spi_module(rackNative, Memory.toU8(address), moduleType.value));
            }
        }

        /**
         * Makes a DAC go to each new value at once, which is how a DAC starts.
         */
        public static void spiRackClearRamp(QraceControlSpiRack rack, int module, int dac) {
            try (Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_clear_ramp(rackNative, Memory.toU8(module), Memory.toU8(dac)));
            }
        }

        /**
         * Opens the serial port of an SPI rack's controller, such as `/dev/ttyACM0` or `COM4`, and
         * unlocks the rack. A port that starts with `socket://`, as `socket://127.0.0.1:5026` does, is
         * the TCP socket of an emulated rack.
         *
         * `timeout_ms` is how long the rack has to answer anything asked of it. On success `*rack` is a
         * handle to close with `qrace_control_spi_rack_close`; on failure it is null.
         */
        public static QraceControlSpiRack spiRackConnect(String port, long timeoutMs) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment rackNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_connect(Memory.text(arena, port), Memory.toU32(timeoutMs), rackNative));
                return new QraceControlSpiRack(rackNative.get(ADDRESS, 0));
            }
        }

        /** What {@link #spiRackGetBatteryVoltages} returns. */
        public record SpiRackGetBatteryVoltagesResult(double positive, double negative) {
        }

        /**
         * Writes the positive and the negative battery voltage, in volts, to `*positive` and
         * `*negative`.
         */
        public static SpiRackGetBatteryVoltagesResult spiRackGetBatteryVoltages(QraceControlSpiRack rack) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment positiveNative = arena.allocate(8L, 8L);
                MemorySegment negativeNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_battery_voltages(rackNative, positiveNative, negativeNative));
                return new SpiRackGetBatteryVoltagesResult(positiveNative.get(JAVA_DOUBLE, 0), negativeNative.get(JAVA_DOUBLE, 0));
            }
        }

        /**
         * Writes the current, in amperes, that biases a coupler to `*current`.
         */
        public static double spiRackGetCouplerCurrent(QraceControlSpiRack rack, String coupler) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment currentNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_coupler_current(rackNative, Memory.text(arena, coupler), currentNative));
                return currentNative.get(JAVA_DOUBLE, 0);
            }
        }

        /**
         * Writes the current, in amperes, that a DAC of an S4g outputs to `*current`.
         */
        public static double spiRackGetCurrent(QraceControlSpiRack rack, int module, int dac) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment currentNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_current(rackNative, Memory.toU8(module), Memory.toU8(dac), currentNative));
                return currentNative.get(JAVA_DOUBLE, 0);
            }
        }

        /**
         * Writes the firmware version of the controller to `*text`, as plain text. Free it with
         * `qrace_control_free_string`.
         */
        public static String spiRackGetFirmwareVersion(QraceControlSpiRack rack) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment textNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_firmware_version(rackNative, textNative));
                return takeText(textNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes the modules that were added to `*modules`.
         */
        public static QraceControlSpiModules spiRackGetModules(QraceControlSpiRack rack) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment modulesNative = arena.allocate(QraceControlSpiModules.SIZE, QraceControlSpiModules.ALIGNMENT);
                check(Native.qrace_control_spi_rack_get_modules(rackNative, modulesNative));
                return QraceControlSpiModules.read(modulesNative, 0);
            }
        }

        /** What {@link #spiRackGetRamp} returns. */
        public record SpiRackGetRampResult(double rate, double maxStep) {
        }

        /**
         * Writes the ramp of a DAC to `*rate` and `*max_step`; both are 0 for a DAC with no ramp.
         */
        public static SpiRackGetRampResult spiRackGetRamp(QraceControlSpiRack rack, int module, int dac) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment rateNative = arena.allocate(8L, 8L);
                MemorySegment maxStepNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_ramp(rackNative, Memory.toU8(module), Memory.toU8(dac), rateNative, maxStepNative));
                return new SpiRackGetRampResult(rateNative.get(JAVA_DOUBLE, 0), maxStepNative.get(JAVA_DOUBLE, 0));
            }
        }

        /**
         * Writes a handle to what stops the ramps of a rack to `*control`. Free it with
         * `qrace_control_ramp_control_free`; on failure it is null.
         *
         * Ask for it before a ramp starts: the rack is used by one thread at a time, and a ramp
         * holds it until it is done. The control is then used from another thread.
         */
        public static QraceControlRampControl spiRackGetRampControl(QraceControlSpiRack rack) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment controlNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_ramp_control(rackNative, controlNative));
                return new QraceControlRampControl(controlNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes the span of a DAC to `*span`.
         */
        public static QraceControlSpan spiRackGetSpan(QraceControlSpiRack rack, int module, int dac) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment spanNative = arena.allocate(4L, 4L);
                check(Native.qrace_control_spi_rack_get_span(rackNative, Memory.toU8(module), Memory.toU8(dac), spanNative));
                return QraceControlSpan.of(spanNative.get(JAVA_INT, 0));
            }
        }

        /**
         * Writes the smallest change a DAC makes in its span, in amperes or volts, to `*stepsize`.
         */
        public static double spiRackGetStepsize(QraceControlSpiRack rack, int module, int dac) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment stepsizeNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_stepsize(rackNative, Memory.toU8(module), Memory.toU8(dac), stepsizeNative));
                return stepsizeNative.get(JAVA_DOUBLE, 0);
            }
        }

        /**
         * Writes the temperature of the controller, in degrees Celsius, to `*temperature`.
         */
        public static double spiRackGetTemperature(QraceControlSpiRack rack) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment temperatureNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_temperature(rackNative, temperatureNative));
                return temperatureNative.get(JAVA_DOUBLE, 0);
            }
        }

        /**
         * Writes the voltage, in volts, that a DAC of a D5a outputs to `*voltage`.
         */
        public static double spiRackGetVoltage(QraceControlSpiRack rack, int module, int dac) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                MemorySegment voltageNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_spi_rack_get_voltage(rackNative, Memory.toU8(module), Memory.toU8(dac), voltageNative));
                return voltageNative.get(JAVA_DOUBLE, 0);
            }
        }

        /**
         * Sets the current, in amperes, that biases a coupler. It must be within the coupler's
         * `max_current`, either way. This returns when the coupler's ramp is done.
         */
        public static void spiRackSetCouplerCurrent(QraceControlSpiRack rack, String coupler, double current) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_set_coupler_current(rackNative, Memory.text(arena, coupler), current));
            }
        }

        /**
         * Sets the current, in amperes, that DAC `dac` of the S4g at address `module` outputs. It
         * must be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is
         * done.
         */
        public static void spiRackSetCurrent(QraceControlSpiRack rack, int module, int dac, double current) {
            try (Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_set_current(rackNative, Memory.toU8(module), Memory.toU8(dac), current));
            }
        }

        /**
         * Sets every DAC of every module that was added to 0, each by its ramp if it has one.
         */
        public static void spiRackSetDacsZero(QraceControlSpiRack rack) {
            try (Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_set_dacs_zero(rackNative));
            }
        }

        /**
         * Makes a DAC go to each new value in steps of at most `max_step`, in amperes or volts, at
         * `rate`, in amperes or volts a second. Both are above 0. A rate that takes more than a day
         * to cross the widest span of the module is taken for a mistake, and refused.
         */
        public static void spiRackSetRamp(QraceControlSpiRack rack, int module, int dac, double rate, double maxStep) {
            try (Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_set_ramp(rackNative, Memory.toU8(module), Memory.toU8(dac), rate, maxStep));
            }
        }

        /**
         * Changes the span of a DAC to `span`, keeping what it outputs. Fails if the span does not
         * hold that.
         */
        public static void spiRackSetSpan(QraceControlSpiRack rack, int module, int dac, QraceControlSpan span) {
            try (Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_set_span(rackNative, Memory.toU8(module), Memory.toU8(dac), span.value));
            }
        }

        /**
         * Sets the voltage, in volts, that DAC `dac` of the D5a at address `module` outputs. It must
         * be within the span of the DAC. If the DAC has a ramp, this returns when the ramp is done.
         */
        public static void spiRackSetVoltage(QraceControlSpiRack rack, int module, int dac, double voltage) {
            try (Memory.Uses uses = new Memory.Uses(rack)) {
                MemorySegment rackNative = uses.getPointer(rack);
                check(Native.qrace_control_spi_rack_set_voltage(rackNative, Memory.toU8(module), Memory.toU8(dac), voltage));
            }
        }

        /**
         * Reads a timed schedule from JSON. Free it with `qrace_control_timed_schedule_free`.
         */
        public static QraceControlTimedSchedule timedScheduleRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment scheduleNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_timed_schedule_read(Memory.text(arena, text), format.value, scheduleNative));
                return new QraceControlTimedSchedule(scheduleNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes a timed schedule to `*json`. Free it with `qrace_control_free_string`.
         */
        public static String timedScheduleToJson(QraceControlTimedSchedule schedule) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(schedule)) {
                MemorySegment scheduleNative = uses.getPointer(schedule);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_control_timed_schedule_to_json(scheduleNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        private static void check(int status) {
            if (status == 0) {
                return;
            }
            String message = Memory.readText(Native.qrace_control_last_error_message());
            long line = Integer.toUnsignedLong(Native.qrace_control_last_error_line());
            long column = Integer.toUnsignedLong(Native.qrace_control_last_error_column());
            String detail = Memory.readText(Native.qrace_control_last_error_detail());
            throw new qrace.control.ControlException(QraceControlStatus.of(status), message == null ? "" : message, line, column, detail);
        }

        private static String takeText(MemorySegment text) {
            String read = Memory.readText(text);
            Native.qrace_control_free_string(text);
            return read;
        }
    }

    /**
     * How an acquisition was made.
     */
    public enum QraceControlAcquisitionProtocol {
        SSB_INTEGRATION_COMPLEX(0),
        NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION(1),
        THRESHOLDED_IQ_INTEGRATION(2),
        TRACE(3),
        TRIGGER_COUNT(4),
        THRESHOLDED_TRIGGER_COUNT(5),
        TIMETAG(6),
        TIMETAG_TRACE(7);

        /** The number C has for it. */
        public final int value;

        QraceControlAcquisitionProtocol(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlAcquisitionProtocol of(int value) {
            for (QraceControlAcquisitionProtocol variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlAcquisitionProtocol has no variant " + value);
        }
    }

    /**
     * What repeating the schedule did to an acquisition.
     */
    public enum QraceControlBinMode {
        AVERAGE(0),
        APPEND(1),
        DISTRIBUTION(2);

        /** The number C has for it. */
        public final int value;

        QraceControlBinMode(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlBinMode of(int value) {
            for (QraceControlBinMode variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlBinMode has no variant " + value);
        }
    }

    /**
     * How the text of a document is written. Defined alike in `qrace_twin.h`.
     */
    public enum QraceControlFormat {
        JSON(0),
        YAML(1),
        TOML(2);

        /** The number C has for it. */
        public final int value;

        QraceControlFormat(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlFormat of(int value) {
            for (QraceControlFormat variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlFormat has no variant " + value);
        }
    }

    /**
     * A gate that is no more than its qubits, for `qrace_control_operation_gate`.
     */
    public enum QraceControlGate {
        /**
         * On one qubit, as each up to `QRACE_CONTROL_GATE_T_DAGGER`.
         */
        X(1),
        Y(2),
        X90(3),
        Y90(4),
        Z(5),
        Z90(6),
        S(7),
        S_DAGGER(8),
        T(9),
        T_DAGGER(10),
        /**
         * On one qubit or more, as `QRACE_CONTROL_GATE_RESET`.
         */
        H(11),
        /**
         * Waits for the qubits to relax.
         */
        RESET(12),
        /**
         * On a control and a target qubit, in that order, as `QRACE_CONTROL_GATE_CNOT`.
         */
        CZ(13),
        CNOT(14);

        /** The number C has for it. */
        public final int value;

        QraceControlGate(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlGate of(int value) {
            for (QraceControlGate variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlGate has no variant " + value);
        }
    }

    /**
     * How a numerical pulse's samples become samples on the instrument's time grid. 0 is
     * `QRACE_CONTROL_INTERPOLATION_LINEAR`.
     */
    public enum QraceControlInterpolation {
        LINEAR(1),
        NEAREST(2),
        ZERO(3),
        SLINEAR(4),
        QUADRATIC(5),
        CUBIC(6);

        /** The number C has for it. */
        public final int value;

        QraceControlInterpolation(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlInterpolation of(int value) {
            for (QraceControlInterpolation variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlInterpolation has no variant " + value);
        }
    }

    /**
     * How a loop is run. 0 is the default, which writes it out unless it is told otherwise.
     */
    public enum QraceControlLoopStrategy {
        /**
         * The instrument runs the loop: its program has the body once.
         */
        REALTIME(1),
        /**
         * The body is written out in the timed schedule, pass after pass.
         */
        UNROLLED(2);

        /** The number C has for it. */
        public final int value;

        QraceControlLoopStrategy(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlLoopStrategy of(int value) {
            for (QraceControlLoopStrategy variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlLoopStrategy has no variant " + value);
        }
    }

    /**
     * A setting of a module that is one number. The index says which output, input or oscillator.
     */
    public enum QraceControlModuleParameter {
        /**
         * Decibels, a whole even number. RF modules only.
         */
        OUTPUT_ATTENUATION(1),
        /**
         * Decibels, a whole even number. RF readout modules only.
         */
        INPUT_ATTENUATION(2),
        /**
         * Decibels, a whole number. Baseband readout modules only.
         */
        INPUT_GAIN(3),
        /**
         * Volts, on a baseband module's output.
         */
        DAC_OFFSET(4),
        /**
         * Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
         */
        OUTPUT_AMPLIFIER_OFFSET(5),
        /**
         * Volts, on a readout module's input.
         */
        INPUT_OFFSET(6),
        /**
         * Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
         * and 1 for output 1; a readout module has only oscillator 1.
         */
        LO_FREQUENCY(7),
        /**
         * 1 if the local oscillator is on, else 0. RF modules only.
         */
        LO_ENABLED(8);

        /** The number C has for it. */
        public final int value;

        QraceControlModuleParameter(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlModuleParameter of(int value) {
            for (QraceControlModuleParameter variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlModuleParameter has no variant " + value);
        }
    }

    /**
     * The type an `output` is declared with, or the type of its elements.
     */
    public enum QraceControlOutputType {
        BOOL(0),
        INT(1),
        UINT(2),
        FLOAT(3),
        /**
         * In radians.
         */
        ANGLE(4),
        BIT(5);

        /** The number C has for it. */
        public final int value;

        QraceControlOutputType(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlOutputType of(int value) {
            for (QraceControlOutputType variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlOutputType has no variant " + value);
        }
    }

    /**
     * What a device override is.
     */
    public enum QraceControlOverrideKind {
        /**
         * `number`.
         */
        NUMBER(1),
        /**
         * `text`.
         */
        TEXT(2),
        /**
         * `flag`.
         */
        FLAG(3);

        /** The number C has for it. */
        public final int value;

        QraceControlOverrideKind(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlOverrideKind of(int value) {
            for (QraceControlOverrideKind variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlOverrideKind has no variant " + value);
        }
    }

    /**
     * A point of an operation that another is placed against. 0 is the default.
     */
    public enum QraceControlReferencePoint {
        START(1),
        CENTER(2),
        END(3);

        /** The number C has for it. */
        public final int value;

        QraceControlReferencePoint(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlReferencePoint of(int value) {
            for (QraceControlReferencePoint variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlReferencePoint has no variant " + value);
        }
    }

    /**
     * Where a sequencer is in a run.
     */
    public enum QraceControlSequencerStates {
        IDLE(0),
        ARMED(1),
        RUNNING(2),
        /**
         * The program has ended; the real-time part is still finishing.
         */
        Q1_STOPPED(3),
        STOPPED(4);

        /** The number C has for it. */
        public final int value;

        QraceControlSequencerStates(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlSequencerStates of(int value) {
            for (QraceControlSequencerStates variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlSequencerStates has no variant " + value);
        }
    }

    /**
     * How bad a sequencer's flags are.
     */
    public enum QraceControlSequencerStatuses {
        OKAY(0),
        WARNING(1),
        ERROR(2);

        /** The number C has for it. */
        public final int value;

        QraceControlSequencerStatuses(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlSequencerStatuses of(int value) {
            for (QraceControlSequencerStatuses variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlSequencerStatuses has no variant " + value);
        }
    }

    /**
     * The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
     * steps.
     */
    public enum QraceControlSpan {
        /**
         * 0 to 50 mA, on an S4g.
         */
        SPAN_MAX_UNI(0),
        /**
         * -50 to 50 mA, on an S4g.
         */
        SPAN_MAX_BI(1),
        /**
         * -25 to 25 mA, on an S4g.
         */
        SPAN_MIN_BI(2),
        /**
         * 0 to 4 V, on a D5a.
         */
        SPAN_4V_UNI(3),
        /**
         * -4 to 4 V, on a D5a.
         */
        SPAN_4V_BI(4),
        /**
         * 0 to 8 V, on a D5a.
         */
        SPAN_8V_UNI(5),
        /**
         * -8 to 8 V, on a D5a.
         */
        SPAN_8V_BI(6),
        /**
         * -2 to 2 V, on a D5a.
         */
        SPAN_2V_BI(7);

        /** The number C has for it. */
        public final int value;

        QraceControlSpan(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlSpan of(int value) {
            for (QraceControlSpan variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlSpan has no variant " + value);
        }
    }

    /**
     * The type of a module of an SPI rack.
     */
    public enum QraceControlSpiModuleType {
        /**
         * Four current sources.
         */
        S4G(0),
        /**
         * Sixteen voltage sources.
         */
        D5A(1);

        /** The number C has for it. */
        public final int value;

        QraceControlSpiModuleType(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlSpiModuleType of(int value) {
            for (QraceControlSpiModuleType variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlSpiModuleType has no variant " + value);
        }
    }

    /**
     * What a call came to. Anything but `QRACE_CONTROL_OK` is a failure.
     */
    public enum QraceControlStatus {
        OK(0),
        /**
         * The instrument could not be reached, or the connection broke.
         */
        CONNECTION_ERROR(1),
        /**
         * The instrument did not answer in time.
         */
        TIMEOUT(2),
        /**
         * The instrument answered with something its protocol does not allow.
         */
        PROTOCOL_ERROR(3),
        /**
         * The instrument reported an error of its own.
         */
        INSTRUMENT_ERROR(4),
        /**
         * The instrument, or something asked of it, is not supported.
         */
        UNSUPPORTED(5),
        /**
         * The caller passed a value that cannot be used.
         */
        INVALID_INPUT(6),
        /**
         * A fault in qrace-control itself.
         */
        INTERNAL_ERROR(7),
        /**
         * The caller stopped what was being done before it was done.
         */
        STOPPED(8);

        /** The number C has for it. */
        public final int value;

        QraceControlStatus(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlStatus of(int value) {
            for (QraceControlStatus variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlStatus has no variant " + value);
        }
    }

    /**
     * What the time of a time tag is counted from. 0 is `QRACE_CONTROL_TIME_REF_START`.
     */
    public enum QraceControlTimeRef {
        START(1),
        END(2),
        FIRST(3),
        TIMESTAMP(4),
        /**
         * The first trigger on `time_ref_port`.
         */
        PORT(5);

        /** The number C has for it. */
        public final int value;

        QraceControlTimeRef(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlTimeRef of(int value) {
            for (QraceControlTimeRef variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlTimeRef has no variant " + value);
        }
    }

    /**
     * The trigger of a window whose time a time tag is. 0 is `QRACE_CONTROL_TIME_SOURCE_FIRST`.
     */
    public enum QraceControlTimeSource {
        FIRST(1),
        SECOND(2),
        LAST(3);

        /** The number C has for it. */
        public final int value;

        QraceControlTimeSource(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlTimeSource of(int value) {
            for (QraceControlTimeSource variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlTimeSource has no variant " + value);
        }
    }

    /**
     * The counts of triggers a thresholded count is 1 for. 0 is
     * `QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO`.
     */
    public enum QraceControlTriggerCondition {
        LESS_THAN(1),
        GREATER_THAN_EQUAL_TO(2);

        /** The number C has for it. */
        public final int value;

        QraceControlTriggerCondition(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlTriggerCondition of(int value) {
            for (QraceControlTriggerCondition variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlTriggerCondition has no variant " + value);
        }
    }

    /**
     * Which of the measurements a conditional operation is on came to 1 for it to be done. 0 is
     * `QRACE_CONTROL_TRIGGER_OPERATOR_OR`.
     */
    public enum QraceControlTriggerOperator {
        OR(1),
        NOR(2),
        AND(3),
        NAND(4),
        XOR(5),
        XNOR(6);

        /** The number C has for it. */
        public final int value;

        QraceControlTriggerOperator(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlTriggerOperator of(int value) {
            for (QraceControlTriggerOperator variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlTriggerOperator has no variant " + value);
        }
    }

    /**
     * Which arrays of a `QraceControlAcquisitionResult` hold its values.
     */
    public enum QraceControlValuesKind {
        /**
         * Points in the IQ plane: `values` is I and `imaginary` is Q.
         */
        IQ(0),
        /**
         * 0 or 1 per value, or the fraction that were 1: `values`.
         */
        THRESHOLDED(1),
        /**
         * Counts of triggers: `values`.
         */
        COUNTS(2),
        /**
         * How many repetitions had each count of triggers: `counts` and `occurrences`.
         */
        DISTRIBUTION(3),
        /**
         * Times of time tags, in nanoseconds: `values`.
         */
        TIMES(4),
        /**
         * The times of the triggers of each window, in nanoseconds, one after the other in
         * `values`: window `k` ends before `trace_ends[k]`.
         */
        TIME_TRACES(5);

        /** The number C has for it. */
        public final int value;

        QraceControlValuesKind(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceControlValuesKind of(int value) {
            for (QraceControlValuesKind variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceControlValuesKind has no variant " + value);
        }
    }

    /**
     * What a sequencer acquired, by name, from `qrace_control_qblox_get_acquisitions`.
     */
    public static final class QraceControlAcquisitions extends QraceControlHandle {
        QraceControlAcquisitions(MemorySegment pointer) {
            super(pointer, Native::qrace_control_acquisitions_free, false);
        }
    }

    /**
     * A channel map a cluster answered with, from `qrace_control_qblox_get_channel_map`.
     */
    public static final class QraceControlChannels extends QraceControlHandle {
        QraceControlChannels(MemorySegment pointer) {
            super(pointer, Native::qrace_control_channels_free, false);
        }
    }

    /**
     * What one cluster runs.
     */
    public static final class QraceControlClusterInstructions extends QraceControlHandle {
        QraceControlClusterInstructions(MemorySegment pointer) {
            super(pointer, Native::qrace_control_cluster_instructions_free, true);
        }
    }

    /**
     * The instructions of each cluster, by name, and the settings of the instruments outside them.
     */
    public static final class QraceControlCompiledInstructions extends QraceControlHandle {
        QraceControlCompiledInstructions(MemorySegment pointer) {
            super(pointer, Native::qrace_control_compiled_instructions_free, false);
        }
    }

    /**
     * What an OpenQASM 3 program is given when it is converted: the values of its inputs, the files
     * it includes, how long `1dt` is and the device whose gates are timed.
     */
    public static final class QraceControlConversionOptions extends QraceControlHandle {
        QraceControlConversionOptions(MemorySegment pointer) {
            super(pointer, Native::qrace_control_conversion_options_free, false);
        }
    }

    /**
     * A qblox-scheduler device configuration, checked.
     */
    public static final class QraceControlDeviceConfig extends QraceControlHandle {
        QraceControlDeviceConfig(MemorySegment pointer) {
            super(pointer, Native::qrace_control_device_config_free, true);
        }
    }

    /**
     * A qblox-scheduler hardware configuration, checked.
     */
    public static final class QraceControlHardwareConfig extends QraceControlHandle {
        QraceControlHardwareConfig(MemorySegment pointer) {
            super(pointer, Native::qrace_control_hardware_config_free, true);
        }
    }

    /**
     * The numbers `qrace_control_qblox_join_bits` made.
     */
    public static final class QraceControlNumbers extends QraceControlHandle {
        QraceControlNumbers(MemorySegment pointer) {
            super(pointer, Native::qrace_control_numbers_free, false);
        }
    }

    /**
     * An operation of a schedule, checked.
     */
    public static final class QraceControlOperation extends QraceControlHandle {
        QraceControlOperation(MemorySegment pointer) {
            super(pointer, Native::qrace_control_operation_free, false);
        }
    }

    /**
     * The outputs of a program, by name, from `qrace_control_compute_outputs`.
     */
    public static final class QraceControlOutputs extends QraceControlHandle {
        QraceControlOutputs(MemorySegment pointer) {
            super(pointer, Native::qrace_control_outputs_free, false);
        }
    }

    /**
     * An open connection to a Qblox cluster. Use it from one thread at a time.
     */
    public static final class QraceControlQbloxCluster extends QraceControlHandle {
        QraceControlQbloxCluster(MemorySegment pointer) {
            super(pointer, Native::qrace_control_qblox_close, false);
        }
    }

    /**
     * What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
     * from any thread, also while another uses the rack, and after the rack is closed.
     */
    public static final class QraceControlRampControl extends QraceControlHandle {
        QraceControlRampControl(MemorySegment pointer) {
            super(pointer, Native::qrace_control_ramp_control_free, false);
        }
    }

    /**
     * What a run measured, by acquisition label, from `qrace_control_qblox_get_results`.
     */
    public static final class QraceControlResults extends QraceControlHandle {
        QraceControlResults(MemorySegment pointer) {
            super(pointer, Native::qrace_control_results_free, false);
        }
    }

    /**
     * What stops the run of a cluster. It may be used from any thread, also while another uses the
     * cluster, and after the cluster is closed.
     */
    public static final class QraceControlRunControl extends QraceControlHandle {
        QraceControlRunControl(MemorySegment pointer) {
            super(pointer, Native::qrace_control_run_control_free, false);
        }
    }

    /**
     * A schedule of gates and pulse-level operations, checked.
     */
    public static final class QraceControlSchedule extends QraceControlHandle {
        QraceControlSchedule(MemorySegment pointer) {
            super(pointer, Native::qrace_control_schedule_free, false);
        }
    }

    /**
     * A schedule being built: operations are added to it one by one.
     */
    public static final class QraceControlScheduleBuilder extends QraceControlHandle {
        QraceControlScheduleBuilder(MemorySegment pointer) {
            super(pointer, Native::qrace_control_schedule_builder_free, false);
        }
    }

    /**
     * What one sequencer runs, checked.
     */
    public static final class QraceControlSequence extends QraceControlHandle {
        QraceControlSequence(MemorySegment pointer) {
            super(pointer, Native::qrace_control_sequence_free, false);
        }
    }

    /**
     * What a sequencer answered, from `qrace_control_qblox_get_sequencer_status`.
     */
    public static final class QraceControlSequencerReport extends QraceControlHandle {
        QraceControlSequencerReport(MemorySegment pointer) {
            super(pointer, Native::qrace_control_sequencer_report_free, false);
        }
    }

    /**
     * An open connection to an SPI rack. It is used by one thread at a time.
     */
    public static final class QraceControlSpiRack extends QraceControlHandle {
        QraceControlSpiRack(MemorySegment pointer) {
            super(pointer, Native::qrace_control_spi_rack_close, false);
        }
    }

    /**
     * A schedule whose operations each have a time, checked.
     */
    public static final class QraceControlTimedSchedule extends QraceControlHandle {
        QraceControlTimedSchedule(MemorySegment pointer) {
            super(pointer, Native::qrace_control_timed_schedule_free, false);
        }
    }

    /**
     * One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
     * into a `QraceControlAcquisitions`, and valid until that is freed; an empty array is null, with a length
     * of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
     * @param name Zero-terminated.
     * @param integrationPath0 The integrated input of each path, one value per bin.
     */
    public record QraceControlAcquisition(String name, long index, QraceControlScopePath scopePath0, QraceControlScopePath scopePath1, double[] integrationPath0, double[] integrationPath1, double[] threshold, long[] avgCnt) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_INT,
            MemoryLayout.paddingLayout(4),
            QraceControlScopePath.LAYOUT,
            QraceControlScopePath.LAYOUT,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlAcquisition read(MemorySegment memory, long offset) {
            String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            long indexNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 8));
            QraceControlScopePath scopePath0NativeRead = QraceControlScopePath.read(memory, offset + 16);
            QraceControlScopePath scopePath1NativeRead = QraceControlScopePath.read(memory, offset + 40);
            double[] integrationPath0NativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 64), memory.get(JAVA_LONG, offset + 72))];
            MemorySegment integrationPath0NativeReadView = Memory.view(memory.get(ADDRESS, offset + 64), integrationPath0NativeRead.length * 8L);
            for (int i = 0; i < integrationPath0NativeRead.length; i++) {
                integrationPath0NativeRead[i] = integrationPath0NativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            double[] integrationPath1NativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 80), memory.get(JAVA_LONG, offset + 88))];
            MemorySegment integrationPath1NativeReadView = Memory.view(memory.get(ADDRESS, offset + 80), integrationPath1NativeRead.length * 8L);
            for (int i = 0; i < integrationPath1NativeRead.length; i++) {
                integrationPath1NativeRead[i] = integrationPath1NativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            double[] thresholdNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 96), memory.get(JAVA_LONG, offset + 104))];
            MemorySegment thresholdNativeReadView = Memory.view(memory.get(ADDRESS, offset + 96), thresholdNativeRead.length * 8L);
            for (int i = 0; i < thresholdNativeRead.length; i++) {
                thresholdNativeRead[i] = thresholdNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            long[] avgCntNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 112), memory.get(JAVA_LONG, offset + 120))];
            MemorySegment avgCntNativeReadView = Memory.view(memory.get(ADDRESS, offset + 112), avgCntNativeRead.length * 4L);
            for (int i = 0; i < avgCntNativeRead.length; i++) {
                avgCntNativeRead[i] = Integer.toUnsignedLong(avgCntNativeReadView.get(JAVA_INT, i * 4L));
            }
            return new QraceControlAcquisition(nameNativeRead, indexNativeRead, scopePath0NativeRead, scopePath1NativeRead, integrationPath0NativeRead, integrationPath1NativeRead, thresholdNativeRead, avgCntNativeRead);
        }
    }

    /**
     * What one acquisition label measured. Its pointers are into a `QraceControlResults`, and valid until
     * that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
     * value nothing was acquired for is NaN.
     * @param label The acquisition label, zero-terminated.
     * @param repetitions How many repetitions the values hold: 1 if they were averaged into one.
     * @param values The values, or the I of points in the IQ plane.
     * @param imaginary The Q of points in the IQ plane, as many as `values`.
     * @param counts Of a distribution: each count of triggers, and how many repetitions had it.
     * @param traceEnds Of time traces: where each window's times end in `values`.
     */
    public record QraceControlAcquisitionResult(String label, QraceControlAcquisitionProtocol protocol, QraceControlBinMode binMode, long repetitions, QraceControlValuesKind kind, double[] values, double[] imaginary, long[] counts, long[] occurrences, long[] traceEnds) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_INT,
            JAVA_INT,
            JAVA_INT,
            JAVA_INT,
            ADDRESS,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.label));
            memory.set(JAVA_INT, offset + 8, this.protocol.value);
            memory.set(JAVA_INT, offset + 12, this.binMode.value);
            memory.set(JAVA_INT, offset + 16, Memory.toU32(this.repetitions));
            memory.set(JAVA_INT, offset + 20, this.kind.value);
            MemorySegment valuesNative = Memory.allocate(arena, 8L, 8L, this.values.length);
            for (int i = 0; i < this.values.length; i++) {
                valuesNative.set(JAVA_DOUBLE, i * 8L, this.values[i]);
            }
            memory.set(ADDRESS, offset + 24, valuesNative);
            MemorySegment imaginaryNative = Memory.allocate(arena, 8L, 8L, this.imaginary.length);
            for (int i = 0; i < this.imaginary.length; i++) {
                imaginaryNative.set(JAVA_DOUBLE, i * 8L, this.imaginary[i]);
            }
            memory.set(ADDRESS, offset + 32, imaginaryNative);
            memory.set(JAVA_LONG, offset + 40, Memory.length("length", values.length, imaginary.length));
            MemorySegment countsNative = Memory.allocate(arena, 4L, 4L, this.counts.length);
            for (int i = 0; i < this.counts.length; i++) {
                countsNative.set(JAVA_INT, i * 4L, Memory.toU32(this.counts[i]));
            }
            memory.set(ADDRESS, offset + 48, countsNative);
            MemorySegment occurrencesNative = Memory.allocate(arena, 4L, 4L, this.occurrences.length);
            for (int i = 0; i < this.occurrences.length; i++) {
                occurrencesNative.set(JAVA_INT, i * 4L, Memory.toU32(this.occurrences[i]));
            }
            memory.set(ADDRESS, offset + 56, occurrencesNative);
            memory.set(JAVA_LONG, offset + 64, Memory.length("distribution_length", counts.length, occurrences.length));
            MemorySegment traceEndsNative = Memory.allocate(arena, 8L, 8L, this.traceEnds.length);
            for (int i = 0; i < this.traceEnds.length; i++) {
                traceEndsNative.set(JAVA_LONG, i * 8L, this.traceEnds[i]);
            }
            memory.set(ADDRESS, offset + 72, traceEndsNative);
            memory.set(JAVA_LONG, offset + 80, Memory.length("trace_count", traceEnds.length));
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlAcquisitionResult read(MemorySegment memory, long offset) {
            String labelNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            QraceControlAcquisitionProtocol protocolNativeRead = QraceControlAcquisitionProtocol.of(memory.get(JAVA_INT, offset + 8));
            QraceControlBinMode binModeNativeRead = QraceControlBinMode.of(memory.get(JAVA_INT, offset + 12));
            long repetitionsNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 16));
            QraceControlValuesKind kindNativeRead = QraceControlValuesKind.of(memory.get(JAVA_INT, offset + 20));
            double[] valuesNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 24), memory.get(JAVA_LONG, offset + 40))];
            MemorySegment valuesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 24), valuesNativeRead.length * 8L);
            for (int i = 0; i < valuesNativeRead.length; i++) {
                valuesNativeRead[i] = valuesNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            double[] imaginaryNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
            MemorySegment imaginaryNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), imaginaryNativeRead.length * 8L);
            for (int i = 0; i < imaginaryNativeRead.length; i++) {
                imaginaryNativeRead[i] = imaginaryNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            long[] countsNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 64))];
            MemorySegment countsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), countsNativeRead.length * 4L);
            for (int i = 0; i < countsNativeRead.length; i++) {
                countsNativeRead[i] = Integer.toUnsignedLong(countsNativeReadView.get(JAVA_INT, i * 4L));
            }
            long[] occurrencesNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 56), memory.get(JAVA_LONG, offset + 64))];
            MemorySegment occurrencesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 56), occurrencesNativeRead.length * 4L);
            for (int i = 0; i < occurrencesNativeRead.length; i++) {
                occurrencesNativeRead[i] = Integer.toUnsignedLong(occurrencesNativeReadView.get(JAVA_INT, i * 4L));
            }
            long[] traceEndsNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 72), memory.get(JAVA_LONG, offset + 80))];
            MemorySegment traceEndsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 72), traceEndsNativeRead.length * 8L);
            for (int i = 0; i < traceEndsNativeRead.length; i++) {
                traceEndsNativeRead[i] = traceEndsNativeReadView.get(JAVA_LONG, i * 8L);
            }
            return new QraceControlAcquisitionResult(labelNativeRead, protocolNativeRead, binModeNativeRead, repetitionsNativeRead, kindNativeRead, valuesNativeRead, imaginaryNativeRead, countsNativeRead, occurrencesNativeRead, traceEndsNativeRead);
        }
    }

    /**
     * Room for what a program acquires, by name.
     * @param name Zero-terminated.
     * @param index The number the program refers to it by, or null for the cluster to pick one.
     */
    public record QraceControlAcquisitionSpec(String name, long numBins, Long index) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_INT,
            MemoryLayout.paddingLayout(4),
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
            memory.set(JAVA_INT, offset + 8, Memory.toU32(this.numBins));
            MemorySegment indexNative = MemorySegment.NULL;
            if (this.index != null) {
                indexNative = arena.allocate(4L, 4L);
                indexNative.set(JAVA_INT, 0, Memory.toU32(this.index));
            }
            memory.set(ADDRESS, offset + 16, indexNative);
        }
    }

    /**
     * The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
     * those of path 1 (Q). A list of none may be null, with a length of 0.
     */
    public record QraceControlChannelMap(long[] path0, long[] path1) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            MemorySegment path0Native = Memory.allocate(arena, 4L, 4L, this.path0.length);
            for (int i = 0; i < this.path0.length; i++) {
                path0Native.set(JAVA_INT, i * 4L, Memory.toU32(this.path0[i]));
            }
            memory.set(ADDRESS, offset + 0, path0Native);
            memory.set(JAVA_LONG, offset + 8, Memory.length("path0_length", path0.length));
            MemorySegment path1Native = Memory.allocate(arena, 4L, 4L, this.path1.length);
            for (int i = 0; i < this.path1.length; i++) {
                path1Native.set(JAVA_INT, i * 4L, Memory.toU32(this.path1[i]));
            }
            memory.set(ADDRESS, offset + 16, path1Native);
            memory.set(JAVA_LONG, offset + 24, Memory.length("path1_length", path1.length));
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlChannelMap read(MemorySegment memory, long offset) {
            long[] path0NativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
            MemorySegment path0NativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), path0NativeRead.length * 4L);
            for (int i = 0; i < path0NativeRead.length; i++) {
                path0NativeRead[i] = Integer.toUnsignedLong(path0NativeReadView.get(JAVA_INT, i * 4L));
            }
            long[] path1NativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
            MemorySegment path1NativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), path1NativeRead.length * 4L);
            for (int i = 0; i < path1NativeRead.length; i++) {
                path1NativeRead[i] = Integer.toUnsignedLong(path1NativeReadView.get(JAVA_INT, i * 4L));
            }
            return new QraceControlChannelMap(path0NativeRead, path1NativeRead);
        }
    }

    /**
     * A complex number.
     */
    public record QraceControlComplex(double re, double im) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            JAVA_DOUBLE,
            JAVA_DOUBLE);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(JAVA_DOUBLE, offset + 0, this.re);
            memory.set(JAVA_DOUBLE, offset + 8, this.im);
        }
    }

    /**
     * A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
     * such as `amp180`. `kind`, a `QraceControlOverrideKind`, says which of the values it is.
     * @param name Zero-terminated.
     * @param text Zero-terminated, or null if `kind` is not `QRACE_CONTROL_OVERRIDE_TEXT`.
     */
    public record QraceControlDeviceOverride(String name, long kind, double number, String text, boolean flag) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_INT,
            MemoryLayout.paddingLayout(4),
            JAVA_DOUBLE,
            ADDRESS,
            JAVA_BOOLEAN,
            MemoryLayout.paddingLayout(7));
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
            memory.set(JAVA_INT, offset + 8, Memory.toU32(this.kind));
            memory.set(JAVA_DOUBLE, offset + 16, this.number);
            memory.set(ADDRESS, offset + 24, Memory.text(arena, this.text));
            memory.set(JAVA_BOOLEAN, offset + 32, this.flag);
        }
    }

    /**
     * A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
     * @param serial Null if the cluster did not report it.
     * @param firmwareVersion Null if the cluster did not report it.
     * @param scpiMajor The version of the SCPI command set the firmware speaks.
     */
    public record QraceControlIdentity(String manufacturer, String model, String serial, String firmwareVersion, long scpiMajor, long scpiMinor) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            ADDRESS,
            ADDRESS,
            ADDRESS,
            JAVA_INT,
            JAVA_INT);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlIdentity read(MemorySegment memory, long offset) {
            String manufacturerNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            String modelNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
            String serialNativeRead = Memory.readText(memory.get(ADDRESS, offset + 16));
            String firmwareVersionNativeRead = Memory.readText(memory.get(ADDRESS, offset + 24));
            long scpiMajorNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 32));
            long scpiMinorNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 36));
            return new QraceControlIdentity(manufacturerNativeRead, modelNativeRead, serialNativeRead, firmwareVersionNativeRead, scpiMajorNativeRead, scpiMinorNativeRead);
        }
    }

    /**
     * A module in one of a cluster's slots.
     * @param model As the cluster names it, e.g. `cluster_qcm`; the cluster handle's, valid until it is closed.
     */
    public record QraceControlModule(long slot, String model, boolean isRf) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            JAVA_INT,
            MemoryLayout.paddingLayout(4),
            ADDRESS,
            JAVA_BOOLEAN,
            MemoryLayout.paddingLayout(7));
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlModule read(MemorySegment memory, long offset) {
            long slotNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 0));
            String modelNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
            boolean isRfNativeRead = memory.get(JAVA_BOOLEAN, offset + 16);
            return new QraceControlModule(slotNativeRead, modelNativeRead, isRfNativeRead);
        }
    }

    /**
     * What one `output` is in each repetition. Its pointers are into a `QraceControlOutputs`, and valid
     * until that is freed.
     * @param name The name of the variable, zero-terminated.
     * @param width The width in bits an int or a uint is declared with; 0 if none.
     * @param shape None for one value; the size of a register of bits, or the dimensions of an array.
     * @param bools The values repetition by repetition, elements in the order of their indexes, the last changing first. One of these is set, by the type: `bools` for bool and bit, `integers` for int and uint, `floats` for float and angle. The others are null.
     */
    public record QraceControlOutput(String name, QraceControlOutputType outputType, long width, long[] shape, boolean[] bools, long[] integers, double[] floats) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_INT,
            JAVA_INT,
            ADDRESS,
            JAVA_LONG,
            JAVA_LONG,
            ADDRESS,
            ADDRESS,
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlOutput read(MemorySegment memory, long offset) {
            String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            QraceControlOutputType outputTypeNativeRead = QraceControlOutputType.of(memory.get(JAVA_INT, offset + 8));
            long widthNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 12));
            long[] shapeNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
            MemorySegment shapeNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), shapeNativeRead.length * 8L);
            for (int i = 0; i < shapeNativeRead.length; i++) {
                shapeNativeRead[i] = shapeNativeReadView.get(JAVA_LONG, i * 8L);
            }
            boolean[] boolsNativeRead = new boolean[Memory.count(memory.get(ADDRESS, offset + 40), memory.get(JAVA_LONG, offset + 32))];
            MemorySegment boolsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 40), boolsNativeRead.length * 1L);
            for (int i = 0; i < boolsNativeRead.length; i++) {
                boolsNativeRead[i] = boolsNativeReadView.get(JAVA_BOOLEAN, i * 1L);
            }
            long[] integersNativeRead = new long[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 32))];
            MemorySegment integersNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), integersNativeRead.length * 8L);
            for (int i = 0; i < integersNativeRead.length; i++) {
                integersNativeRead[i] = integersNativeReadView.get(JAVA_LONG, i * 8L);
            }
            double[] floatsNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 56), memory.get(JAVA_LONG, offset + 32))];
            MemorySegment floatsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 56), floatsNativeRead.length * 8L);
            for (int i = 0; i < floatsNativeRead.length; i++) {
                floatsNativeRead[i] = floatsNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            return new QraceControlOutput(nameNativeRead, outputTypeNativeRead, widthNativeRead, shapeNativeRead, boolsNativeRead, integersNativeRead, floatsNativeRead);
        }
    }

    /**
     * Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
     * labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
     * before it ends, or at the start of the schedule for the first.
     * @param label The name others refer to it by, or null.
     * @param refOp The label of the operation it is placed against, or null for the one before it.
     * @param refPt A `QraceControlReferencePoint`, or 0 for the end.
     * @param refPtNew A `QraceControlReferencePoint`, or 0 for the start.
     */
    public record QraceControlPlacement(String label, double relTime, String refOp, long refPt, long refPtNew) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_DOUBLE,
            ADDRESS,
            JAVA_INT,
            JAVA_INT);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.label));
            memory.set(JAVA_DOUBLE, offset + 8, this.relTime);
            memory.set(ADDRESS, offset + 16, Memory.text(arena, this.refOp));
            memory.set(JAVA_INT, offset + 24, Memory.toU32(this.refPt));
            memory.set(JAVA_INT, offset + 28, Memory.toU32(this.refPtNew));
        }
    }

    /**
     * The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
     */
    public record QraceControlScopePath(double[] data, boolean isOutOfRange, long avgCnt) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_LONG,
            JAVA_BOOLEAN,
            MemoryLayout.paddingLayout(3),
            JAVA_INT);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlScopePath read(MemorySegment memory, long offset) {
            double[] dataNativeRead = new double[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
            MemorySegment dataNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), dataNativeRead.length * 8L);
            for (int i = 0; i < dataNativeRead.length; i++) {
                dataNativeRead[i] = dataNativeReadView.get(JAVA_DOUBLE, i * 8L);
            }
            boolean isOutOfRangeNativeRead = memory.get(JAVA_BOOLEAN, offset + 16);
            long avgCntNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 20));
            return new QraceControlScopePath(dataNativeRead, isOutOfRangeNativeRead, avgCntNativeRead);
        }
    }

    /**
     * A sequencer's status. Its pointers are into a `QraceControlSequencerReport`, and valid until that is
     * freed; a list of no flags is null, with a count of 0.
     * @param exitCode Zero on firmware that reports none.
     * @param log Zero-terminated, and empty if there is nothing in it.
     */
    public record QraceControlSequencerStatus(QraceControlSequencerStatuses status, QraceControlSequencerStates state, int exitCode, String[] infoFlags, String[] warnFlags, String[] errFlags, String log) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            JAVA_INT,
            JAVA_INT,
            JAVA_INT,
            MemoryLayout.paddingLayout(4),
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG,
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlSequencerStatus read(MemorySegment memory, long offset) {
            QraceControlSequencerStatuses statusNativeRead = QraceControlSequencerStatuses.of(memory.get(JAVA_INT, offset + 0));
            QraceControlSequencerStates stateNativeRead = QraceControlSequencerStates.of(memory.get(JAVA_INT, offset + 4));
            int exitCodeNativeRead = memory.get(JAVA_INT, offset + 8);
            String[] infoFlagsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
            MemorySegment infoFlagsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), infoFlagsNativeRead.length * 8L);
            for (int i = 0; i < infoFlagsNativeRead.length; i++) {
                infoFlagsNativeRead[i] = Memory.readText(infoFlagsNativeReadView.get(ADDRESS, i * 8L));
            }
            String[] warnFlagsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
            MemorySegment warnFlagsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), warnFlagsNativeRead.length * 8L);
            for (int i = 0; i < warnFlagsNativeRead.length; i++) {
                warnFlagsNativeRead[i] = Memory.readText(warnFlagsNativeReadView.get(ADDRESS, i * 8L));
            }
            String[] errFlagsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 56))];
            MemorySegment errFlagsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), errFlagsNativeRead.length * 8L);
            for (int i = 0; i < errFlagsNativeRead.length; i++) {
                errFlagsNativeRead[i] = Memory.readText(errFlagsNativeReadView.get(ADDRESS, i * 8L));
            }
            String logNativeRead = Memory.readText(memory.get(ADDRESS, offset + 64));
            return new QraceControlSequencerStatus(statusNativeRead, stateNativeRead, exitCodeNativeRead, infoFlagsNativeRead, warnFlagsNativeRead, errFlagsNativeRead, logNativeRead);
        }
    }

    /**
     * A module that was added to an SPI rack, at its address.
     */
    public record QraceControlSpiModule(int address, QraceControlSpiModuleType moduleType) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            JAVA_BYTE,
            MemoryLayout.paddingLayout(3),
            JAVA_INT);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlSpiModule read(MemorySegment memory, long offset) {
            int addressNativeRead = Byte.toUnsignedInt(memory.get(JAVA_BYTE, offset + 0));
            QraceControlSpiModuleType moduleTypeNativeRead = QraceControlSpiModuleType.of(memory.get(JAVA_INT, offset + 4));
            return new QraceControlSpiModule(addressNativeRead, moduleTypeNativeRead);
        }
    }

    /**
     * The modules that were added to an SPI rack: the first `count` of `modules`, in the order of
     * their addresses.
     */
    public record QraceControlSpiModules(QraceControlSpiModule[] modules) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            JAVA_LONG,
            MemoryLayout.sequenceLayout(15, QraceControlSpiModule.LAYOUT));
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceControlSpiModules read(MemorySegment memory, long offset) {
            QraceControlSpiModule[] modulesNativeRead = new QraceControlSpiModule[(int) Math.min(memory.get(JAVA_LONG, offset + 0), 15)];
            for (int i = 0; i < modulesNativeRead.length; i++) {
                modulesNativeRead[i] = QraceControlSpiModule.read(memory, offset + 8 + i * QraceControlSpiModule.SIZE);
            }
            return new QraceControlSpiModules(modulesNativeRead);
        }
    }

    /**
     * One more place an operation may go: as `QraceControlPlacement`, from the operation labelled
     * `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
     * the latest of its places.
     */
    public record QraceControlTimingConstraint(double relTime, String refSchedulable, long refPt, long refPtNew) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            JAVA_DOUBLE,
            ADDRESS,
            JAVA_INT,
            JAVA_INT);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(JAVA_DOUBLE, offset + 0, this.relTime);
            memory.set(ADDRESS, offset + 8, Memory.text(arena, this.refSchedulable));
            memory.set(JAVA_INT, offset + 16, Memory.toU32(this.refPt));
            memory.set(JAVA_INT, offset + 20, Memory.toU32(this.refPtNew));
        }
    }

    /**
     * A waveform or a weight of a sequence, by name.
     * @param name Zero-terminated.
     * @param data The samples, each between -1 and 1; null if `length` is 0.
     * @param index The number the program refers to it by, or null for the cluster to pick one.
     */
    public record QraceControlWaveform(String name, double[] data, Long index) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            ADDRESS,
            JAVA_LONG,
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
            MemorySegment dataNative = Memory.allocate(arena, 8L, 8L, this.data.length);
            for (int i = 0; i < this.data.length; i++) {
                dataNative.set(JAVA_DOUBLE, i * 8L, this.data[i]);
            }
            memory.set(ADDRESS, offset + 8, dataNative);
            memory.set(JAVA_LONG, offset + 16, Memory.length("length", data.length));
            MemorySegment indexNative = MemorySegment.NULL;
            if (this.index != null) {
                indexNative = arena.allocate(4L, 4L);
                indexNative.set(JAVA_INT, 0, Memory.toU32(this.index));
            }
            memory.set(ADDRESS, offset + 24, indexNative);
        }
    }
}
