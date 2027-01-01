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
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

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

/** The generated layer of qrace_twin, which only this package sees. */
final class QraceTwinLayer {
    private QraceTwinLayer() {}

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
            private final List<QraceTwinHandle> held = new ArrayList<>();

            /** Holds every handle that is not null, or none if one of them is closed. */
            Uses(QraceTwinHandle... handles) {
                List<QraceTwinHandle> ordered = new ArrayList<>();
                for (QraceTwinHandle handle : handles) {
                    if (handle != null) {
                        ordered.add(handle);
                    }
                }
                ordered.sort(Comparator.comparingLong(handle -> handle.number));
                try {
                    for (QraceTwinHandle handle : ordered) {
                        handle.acquire();
                        held.add(handle);
                    }
                } catch (IllegalStateException error) {
                    close();
                    throw error;
                }
            }

            /** The pointer of a handle this holds; null for no handle. */
            MemorySegment getPointer(QraceTwinHandle handle) {
                return handle == null ? MemorySegment.NULL : handle.getPointer();
            }

            @Override
            public void close() {
                for (QraceTwinHandle handle : held) {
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
    public abstract static class QraceTwinHandle implements AutoCloseable {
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

        QraceTwinHandle(MemorySegment pointer, Free free, boolean isShared) {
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
         * The library: the file the system property `qrace.twin.library` names, or else the one of the
         * library's name that the system finds.
         */
        private static final SymbolLookup LIBRARY = SymbolLookup.libraryLookup(
            System.getProperty("qrace.twin.library", System.mapLibraryName("qrace_twin_ffi")), Arena.global());

        private Native() {
        }

        private static MethodHandle find(String name, FunctionDescriptor descriptor) {
            return LINKER.downcallHandle(LIBRARY.find(name).orElseThrow(), descriptor);
        }

        private static final MethodHandle qrace_twin_chip_free_handle = find("qrace_twin_chip_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_twin_chip_free(MemorySegment chip) {
            try {
                qrace_twin_chip_free_handle.invokeExact(chip);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_chip_get_values_handle = find("qrace_twin_chip_get_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_twin_chip_get_values(MemorySegment chip, MemorySegment values) {
            try {
                return (int) qrace_twin_chip_get_values_handle.invokeExact(chip, values);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_chip_new_handle = find("qrace_twin_chip_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_twin_chip_new(MemorySegment values, MemorySegment chip) {
            try {
                return (int) qrace_twin_chip_new_handle.invokeExact(values, chip);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_chip_read_handle = find("qrace_twin_chip_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_twin_chip_read(MemorySegment text, int format, MemorySegment chip) {
            try {
                return (int) qrace_twin_chip_read_handle.invokeExact(text, format, chip);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_chip_to_json_handle = find("qrace_twin_chip_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_twin_chip_to_json(MemorySegment chip, MemorySegment json) {
            try {
                return (int) qrace_twin_chip_to_json_handle.invokeExact(chip, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_free_string_handle = find("qrace_twin_free_string", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_twin_free_string(MemorySegment text) {
            try {
                qrace_twin_free_string_handle.invokeExact(text);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_get_addresses_handle = find("qrace_twin_get_addresses", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_twin_get_addresses(MemorySegment twin, MemorySegment addresses) {
            try {
                return (int) qrace_twin_get_addresses_handle.invokeExact(twin, addresses);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_get_version_handle = find("qrace_twin_get_version", FunctionDescriptor.of(JAVA_INT, ADDRESS));

        static int qrace_twin_get_version(MemorySegment version) {
            try {
                return (int) qrace_twin_get_version_handle.invokeExact(version);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_last_error_message_handle = find("qrace_twin_last_error_message", FunctionDescriptor.of(ADDRESS));

        static MemorySegment qrace_twin_last_error_message() {
            try {
                return (MemorySegment) qrace_twin_last_error_message_handle.invokeExact();
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_start_handle = find("qrace_twin_start", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS));

        static int qrace_twin_start(MemorySegment chip, MemorySegment wiring, MemorySegment options, MemorySegment twin) {
            try {
                return (int) qrace_twin_start_handle.invokeExact(chip, wiring, options, twin);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_stop_handle = find("qrace_twin_stop", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_twin_stop(MemorySegment twin) {
            try {
                qrace_twin_stop_handle.invokeExact(twin);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_wiring_free_handle = find("qrace_twin_wiring_free", FunctionDescriptor.ofVoid(ADDRESS));

        static void qrace_twin_wiring_free(MemorySegment wiring) {
            try {
                qrace_twin_wiring_free_handle.invokeExact(wiring);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_wiring_get_values_handle = find("qrace_twin_wiring_get_values", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_twin_wiring_get_values(MemorySegment wiring, MemorySegment values) {
            try {
                return (int) qrace_twin_wiring_get_values_handle.invokeExact(wiring, values);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_wiring_new_handle = find("qrace_twin_wiring_new", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_twin_wiring_new(MemorySegment values, MemorySegment wiring) {
            try {
                return (int) qrace_twin_wiring_new_handle.invokeExact(values, wiring);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_wiring_read_handle = find("qrace_twin_wiring_read", FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_INT, ADDRESS));

        static int qrace_twin_wiring_read(MemorySegment text, int format, MemorySegment wiring) {
            try {
                return (int) qrace_twin_wiring_read_handle.invokeExact(text, format, wiring);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }

        private static final MethodHandle qrace_twin_wiring_to_json_handle = find("qrace_twin_wiring_to_json", FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));

        static int qrace_twin_wiring_to_json(MemorySegment wiring, MemorySegment json) {
            try {
                return (int) qrace_twin_wiring_to_json_handle.invokeExact(wiring, json);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException(error);
            }
        }
    }

    /** The functions of qrace_twin_ffi, version 2027.1.0-rc.6. */
    public static final class QraceTwinApi {
        /** The version of the library this was generated from. */
        public static final String VERSION = "2027.1.0-rc.6";

        private QraceTwinApi() {
        }

        /**
         * Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
         * valid until the chip is freed.
         */
        public static QraceTwinChipValues chipGetValues(QraceTwinChip chip) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(chip)) {
                MemorySegment chipNative = uses.getPointer(chip);
                MemorySegment valuesNative = arena.allocate(QraceTwinChipValues.SIZE, QraceTwinChipValues.ALIGNMENT);
                check(Native.qrace_twin_chip_get_values(chipNative, valuesNative));
                return QraceTwinChipValues.read(valuesNative, 0);
            }
        }

        /**
         * Makes a chip of values, and checks it as `qrace_twin_chip_read` checks one it reads. A name given
         * twice is refused. The values are copied: they may be freed once it returns.
         *
         * On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
         */
        public static QraceTwinChip chipNew(QraceTwinChipValues values) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment valuesNative = arena.allocate(QraceTwinChipValues.SIZE, QraceTwinChipValues.ALIGNMENT);
                values.write(valuesNative, 0, arena);
                MemorySegment chipNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_chip_new(valuesNative, chipNative));
                return new QraceTwinChip(chipNative.get(ADDRESS, 0));
            }
        }

        /**
         * Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
         * others, each of its type and in its range, and that its names match.
         *
         * On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
         */
        public static QraceTwinChip chipRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment chipNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_chip_read(Memory.text(arena, text), format.value, chipNative));
                return new QraceTwinChip(chipNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes a chip to `*json`, every attribute of it set. Free it with `qrace_twin_free_string`.
         */
        public static String chipToJson(QraceTwinChip chip) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(chip)) {
                MemorySegment chipNative = uses.getPointer(chip);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_chip_to_json(chipNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
         */
        public static QraceTwinAddresses getAddresses(QraceControlTwin twin) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(twin)) {
                MemorySegment twinNative = uses.getPointer(twin);
                MemorySegment addressesNative = arena.allocate(QraceTwinAddresses.SIZE, QraceTwinAddresses.ALIGNMENT);
                check(Native.qrace_twin_get_addresses(twinNative, addressesNative));
                return QraceTwinAddresses.read(addressesNative, 0);
            }
        }

        /**
         * Writes the version of the library that is loaded to `*version`, as `2027.1.0-rc.6`. It may be
         * another than the one a program was compiled with. Free it with `qrace_twin_free_string`.
         */
        public static String getVersion() {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment versionNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_get_version(versionNative));
                return takeText(versionNative.get(ADDRESS, 0));
            }
        }

        /**
         * Starts the digital twin of a chip, its wiring and its instruments, on free local ports, and
         * writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
         * be freed once it returns.
         *
         * `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
         * that does not fit the wiring, are `QRACE_TWIN_INVALID_INPUT`.
         */
        public static QraceControlTwin start(QraceTwinChip chip, QraceTwinWiring wiring, QraceTwinOptions options) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(chip, wiring)) {
                MemorySegment chipNative = uses.getPointer(chip);
                MemorySegment wiringNative = uses.getPointer(wiring);
                MemorySegment optionsNative = MemorySegment.NULL;
                if (options != null) {
                    optionsNative = arena.allocate(QraceTwinOptions.SIZE, QraceTwinOptions.ALIGNMENT);
                    options.write(optionsNative, 0, arena);
                }
                MemorySegment twinNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_start(chipNative, wiringNative, optionsNative, twinNative));
                return new QraceControlTwin(twinNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
         */
        public static QraceTwinWiringValues wiringGetValues(QraceTwinWiring wiring) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(wiring)) {
                MemorySegment wiringNative = uses.getPointer(wiring);
                MemorySegment valuesNative = arena.allocate(QraceTwinWiringValues.SIZE, QraceTwinWiringValues.ALIGNMENT);
                check(Native.qrace_twin_wiring_get_values(wiringNative, valuesNative));
                return QraceTwinWiringValues.read(valuesNative, 0);
            }
        }

        /**
         * Makes a wiring of values, and checks it as `qrace_twin_wiring_read` checks one it reads, as
         * `qrace_twin_chip_new` makes a chip. Free it with `qrace_twin_wiring_free`.
         */
        public static QraceTwinWiring wiringNew(QraceTwinWiringValues values) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment valuesNative = arena.allocate(QraceTwinWiringValues.SIZE, QraceTwinWiringValues.ALIGNMENT);
                values.write(valuesNative, 0, arena);
                MemorySegment wiringNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_wiring_new(valuesNative, wiringNative));
                return new QraceTwinWiring(wiringNative.get(ADDRESS, 0));
            }
        }

        /**
         * Reads a wiring from text of a format, as `qrace_twin_chip_read` reads a chip. Its values are
         * checked as far as they can be without the chip and the cluster, which starting a twin checks.
         * Free it with `qrace_twin_wiring_free`.
         */
        public static QraceTwinWiring wiringRead(String text, QraceControlFormat format) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment wiringNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_wiring_read(Memory.text(arena, text), format.value, wiringNative));
                return new QraceTwinWiring(wiringNative.get(ADDRESS, 0));
            }
        }

        /**
         * Writes a wiring to `*json`. Free it with `qrace_twin_free_string`.
         */
        public static String wiringToJson(QraceTwinWiring wiring) {
            try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(wiring)) {
                MemorySegment wiringNative = uses.getPointer(wiring);
                MemorySegment jsonNative = arena.allocate(8L, 8L);
                check(Native.qrace_twin_wiring_to_json(wiringNative, jsonNative));
                return takeText(jsonNative.get(ADDRESS, 0));
            }
        }

        private static void check(int status) {
            if (status == 0) {
                return;
            }
            String message = Memory.readText(Native.qrace_twin_last_error_message());
            long line = 0;
            long column = 0;
            String detail = null;
            throw new qrace.control.ControlException(QraceTwinStatus.of(status), message == null ? "" : message, line, column, detail);
        }

        private static String takeText(MemorySegment text) {
            String read = Memory.readText(text);
            Native.qrace_twin_free_string(text);
            return read;
        }
    }

    /**
     * How the text of a chip or a wiring is written. Defined alike in `qrace_control.h`.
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
     * The type of a module of a twin's cluster.
     */
    public enum QraceTwinModuleType {
        QCM(0),
        QCM_RF(1),
        QRM(2),
        QRM_RF(3),
        QTM(4);

        /** The number C has for it. */
        public final int value;

        QraceTwinModuleType(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceTwinModuleType of(int value) {
            for (QraceTwinModuleType variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceTwinModuleType has no variant " + value);
        }
    }

    /**
     * Where a drive's carrier goes by a positive phase shift.
     */
    public enum QraceTwinPhaseDirection {
        /**
         * Behind, as the `Rz` of `qblox-scheduler` needs. It is the default.
         */
        BEHIND(0),
        /**
         * Ahead, as Qblox documents.
         */
        AHEAD(1);

        /** The number C has for it. */
        public final int value;

        QraceTwinPhaseDirection(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceTwinPhaseDirection of(int value) {
            for (QraceTwinPhaseDirection variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceTwinPhaseDirection has no variant " + value);
        }
    }

    /**
     * What a call came to. Anything but `QRACE_TWIN_OK` is a failure.
     */
    public enum QraceTwinStatus {
        OK(0),
        /**
         * The caller passed a value that cannot be used: a chip, a wiring or an option the twin
         * refuses, or a null pointer.
         */
        INVALID_INPUT(1),
        /**
         * An instrument of the twin could not listen on a port.
         */
        LISTEN_ERROR(2),
        /**
         * A fault in the twin itself.
         */
        INTERNAL_ERROR(3);

        /** The number C has for it. */
        public final int value;

        QraceTwinStatus(int value) {
            this.value = value;
        }

        /** The variant C has a number for. */
        public static QraceTwinStatus of(int value) {
            for (QraceTwinStatus variant : values()) {
                if (variant.value == value) {
                    return variant;
                }
            }
            throw new IllegalArgumentException("QraceTwinStatus has no variant " + value);
        }
    }

    /**
     * A running twin: its cluster and SPI racks, until `qrace_twin_stop`.
     */
    public static final class QraceControlTwin extends QraceTwinHandle {
        QraceControlTwin(MemorySegment pointer) {
            super(pointer, Native::qrace_twin_stop, false);
        }
    }

    /**
     * A chip, checked: each value in its range, and its names matching.
     */
    public static final class QraceTwinChip extends QraceTwinHandle {
        QraceTwinChip(MemorySegment pointer) {
            super(pointer, Native::qrace_twin_chip_free, true);
        }
    }

    /**
     * How the instruments are wired to a chip, checked as far as it can be without the chip and the
     * cluster, which starting a twin checks.
     */
    public static final class QraceTwinWiring extends QraceTwinHandle {
        QraceTwinWiring(MemorySegment pointer) {
            super(pointer, Native::qrace_twin_wiring_free, true);
        }
    }

    /**
     * Where a twin's instruments listen, which a program connects to as to real instruments.
     * @param cluster The cluster's, as `HOST:PORT`.
     * @param racks `rack_count` racks, in the order of their names.
     * @param otherClusters `other_cluster_count` further clusters, in the order of their names.
     */
    public record QraceTwinAddresses(String cluster, QraceTwinRack[] racks, QraceTwinClusterAddress[] otherClusters) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinAddresses read(MemorySegment memory, long offset) {
            String clusterNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            QraceTwinRack[] racksNativeRead = new QraceTwinRack[Memory.count(memory.get(ADDRESS, offset + 8), memory.get(JAVA_LONG, offset + 16))];
            MemorySegment racksNativeReadView = Memory.view(memory.get(ADDRESS, offset + 8), racksNativeRead.length * QraceTwinRack.SIZE);
            for (int i = 0; i < racksNativeRead.length; i++) {
                racksNativeRead[i] = QraceTwinRack.read(racksNativeReadView, i * QraceTwinRack.SIZE);
            }
            QraceTwinClusterAddress[] otherClustersNativeRead = new QraceTwinClusterAddress[Memory.count(memory.get(ADDRESS, offset + 24), memory.get(JAVA_LONG, offset + 32))];
            MemorySegment otherClustersNativeReadView = Memory.view(memory.get(ADDRESS, offset + 24), otherClustersNativeRead.length * QraceTwinClusterAddress.SIZE);
            for (int i = 0; i < otherClustersNativeRead.length; i++) {
                otherClustersNativeRead[i] = QraceTwinClusterAddress.read(otherClustersNativeReadView, i * QraceTwinClusterAddress.SIZE);
            }
            return new QraceTwinAddresses(clusterNativeRead, racksNativeRead, otherClustersNativeRead);
        }
    }

    /**
     * A coupler's DC bias: an output of a module of an SPI rack.
     * @param component The name of the rack.
     * @param module The module's address in the rack, from 1 to 15.
     * @param dac The output's index on the module.
     * @param resistance The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
     */
    public record QraceTwinBiasLine(String coupler, String component, int module, int dac, Double resistance) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            ADDRESS,
            JAVA_BYTE,
            JAVA_BYTE,
            MemoryLayout.paddingLayout(6),
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.coupler));
            memory.set(ADDRESS, offset + 8, Memory.text(arena, this.component));
            memory.set(JAVA_BYTE, offset + 16, Memory.toU8(this.module));
            memory.set(JAVA_BYTE, offset + 17, Memory.toU8(this.dac));
            MemorySegment resistanceNative = MemorySegment.NULL;
            if (this.resistance != null) {
                resistanceNative = arena.allocate(8L, 8L);
                resistanceNative.set(JAVA_DOUBLE, 0, this.resistance);
            }
            memory.set(ADDRESS, offset + 24, resistanceNative);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinBiasLine read(MemorySegment memory, long offset) {
            String couplerNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            String componentNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
            int moduleNativeRead = Byte.toUnsignedInt(memory.get(JAVA_BYTE, offset + 16));
            int dacNativeRead = Byte.toUnsignedInt(memory.get(JAVA_BYTE, offset + 17));
            MemorySegment resistanceNativeReadPointer = memory.get(ADDRESS, offset + 24);
            Double resistanceNativeRead = Memory.isNull(resistanceNativeReadPointer) ? null : Memory.view(resistanceNativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
            return new QraceTwinBiasLine(couplerNativeRead, componentNativeRead, moduleNativeRead, dacNativeRead, resistanceNativeRead);
        }
    }

    /**
     * A chip: each array holds its count of values, and is null if that is 0. A number that may be
     * left out is null if it is.
     * @param staticZz Whether two driven transmons pick up the static ZZ of the parked coupler between them; true if null.
     * @param noiseSeed What seeds the noise; fresh for each twin if null.
     * @param fluxPhaseBins How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
     */
    public record QraceTwinChipValues(QraceTwinTransmon[] transmons, QraceTwinResonator[] resonators, QraceTwinCoupler[] couplers, Boolean staticZz, Long noiseSeed, Long fluxPhaseBins) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            ADDRESS,
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            MemorySegment transmonsNative = Memory.allocate(arena, QraceTwinTransmon.SIZE, QraceTwinTransmon.ALIGNMENT, this.transmons.length);
            for (int i = 0; i < this.transmons.length; i++) {
                this.transmons[i].write(transmonsNative, i * QraceTwinTransmon.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 0, transmonsNative);
            memory.set(JAVA_LONG, offset + 8, Memory.length("transmon_count", transmons.length));
            MemorySegment resonatorsNative = Memory.allocate(arena, QraceTwinResonator.SIZE, QraceTwinResonator.ALIGNMENT, this.resonators.length);
            for (int i = 0; i < this.resonators.length; i++) {
                this.resonators[i].write(resonatorsNative, i * QraceTwinResonator.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 16, resonatorsNative);
            memory.set(JAVA_LONG, offset + 24, Memory.length("resonator_count", resonators.length));
            MemorySegment couplersNative = Memory.allocate(arena, QraceTwinCoupler.SIZE, QraceTwinCoupler.ALIGNMENT, this.couplers.length);
            for (int i = 0; i < this.couplers.length; i++) {
                this.couplers[i].write(couplersNative, i * QraceTwinCoupler.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 32, couplersNative);
            memory.set(JAVA_LONG, offset + 40, Memory.length("coupler_count", couplers.length));
            MemorySegment staticZzNative = MemorySegment.NULL;
            if (this.staticZz != null) {
                staticZzNative = arena.allocate(1L, 1L);
                staticZzNative.set(JAVA_BOOLEAN, 0, this.staticZz);
            }
            memory.set(ADDRESS, offset + 48, staticZzNative);
            MemorySegment noiseSeedNative = MemorySegment.NULL;
            if (this.noiseSeed != null) {
                noiseSeedNative = arena.allocate(8L, 8L);
                noiseSeedNative.set(JAVA_LONG, 0, this.noiseSeed);
            }
            memory.set(ADDRESS, offset + 56, noiseSeedNative);
            MemorySegment fluxPhaseBinsNative = MemorySegment.NULL;
            if (this.fluxPhaseBins != null) {
                fluxPhaseBinsNative = arena.allocate(4L, 4L);
                fluxPhaseBinsNative.set(JAVA_INT, 0, Memory.toU32(this.fluxPhaseBins));
            }
            memory.set(ADDRESS, offset + 64, fluxPhaseBinsNative);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinChipValues read(MemorySegment memory, long offset) {
            QraceTwinTransmon[] transmonsNativeRead = new QraceTwinTransmon[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
            MemorySegment transmonsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), transmonsNativeRead.length * QraceTwinTransmon.SIZE);
            for (int i = 0; i < transmonsNativeRead.length; i++) {
                transmonsNativeRead[i] = QraceTwinTransmon.read(transmonsNativeReadView, i * QraceTwinTransmon.SIZE);
            }
            QraceTwinResonator[] resonatorsNativeRead = new QraceTwinResonator[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
            MemorySegment resonatorsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), resonatorsNativeRead.length * QraceTwinResonator.SIZE);
            for (int i = 0; i < resonatorsNativeRead.length; i++) {
                resonatorsNativeRead[i] = QraceTwinResonator.read(resonatorsNativeReadView, i * QraceTwinResonator.SIZE);
            }
            QraceTwinCoupler[] couplersNativeRead = new QraceTwinCoupler[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
            MemorySegment couplersNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), couplersNativeRead.length * QraceTwinCoupler.SIZE);
            for (int i = 0; i < couplersNativeRead.length; i++) {
                couplersNativeRead[i] = QraceTwinCoupler.read(couplersNativeReadView, i * QraceTwinCoupler.SIZE);
            }
            MemorySegment staticZzNativeReadPointer = memory.get(ADDRESS, offset + 48);
            Boolean staticZzNativeRead = Memory.isNull(staticZzNativeReadPointer) ? null : Memory.view(staticZzNativeReadPointer, 1L).get(JAVA_BOOLEAN, 0);
            MemorySegment noiseSeedNativeReadPointer = memory.get(ADDRESS, offset + 56);
            Long noiseSeedNativeRead = Memory.isNull(noiseSeedNativeReadPointer) ? null : Memory.view(noiseSeedNativeReadPointer, 8L).get(JAVA_LONG, 0);
            MemorySegment fluxPhaseBinsNativeReadPointer = memory.get(ADDRESS, offset + 64);
            Long fluxPhaseBinsNativeRead = Memory.isNull(fluxPhaseBinsNativeReadPointer) ? null : Integer.toUnsignedLong(Memory.view(fluxPhaseBinsNativeReadPointer, 4L).get(JAVA_INT, 0));
            return new QraceTwinChipValues(transmonsNativeRead, resonatorsNativeRead, couplersNativeRead, staticZzNativeRead, noiseSeedNativeRead, fluxPhaseBinsNativeRead);
        }
    }

    /**
     * A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
     * @param name The name the wiring gives it.
     * @param port Its local port; 0 picks a free one.
     * @param modules `module_count` modules, as those of `QraceTwinOptions`.
     */
    public record QraceTwinCluster(String name, int port, QraceTwinModule[] modules) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_SHORT,
            MemoryLayout.paddingLayout(6),
            ADDRESS,
            JAVA_LONG);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
            memory.set(JAVA_SHORT, offset + 8, Memory.toU16(this.port));
            MemorySegment modulesNative = Memory.allocate(arena, QraceTwinModule.SIZE, QraceTwinModule.ALIGNMENT, this.modules.length);
            for (int i = 0; i < this.modules.length; i++) {
                this.modules[i].write(modulesNative, i * QraceTwinModule.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 16, modulesNative);
            memory.set(JAVA_LONG, offset + 24, Memory.length("module_count", modules.length));
        }
    }

    /**
     * Where a further cluster of a twin of several listens.
     * @param address `HOST:PORT`.
     */
    public record QraceTwinClusterAddress(String name, String address) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinClusterAddress read(MemorySegment memory, long offset) {
            String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            String addressNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
            return new QraceTwinClusterAddress(nameNativeRead, addressNativeRead);
        }
    }

    /**
     * An RF output or input of a module of a cluster, and the gain of the cable on it.
     * @param component The name of the cluster.
     * @param slot The module's slot, from 1.
     * @param gain In dB, attenuators and amplifiers together.
     */
    public record QraceTwinConnector(String component, long slot, long index, double gain) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_INT,
            JAVA_INT,
            JAVA_DOUBLE);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.component));
            memory.set(JAVA_INT, offset + 8, Memory.toU32(this.slot));
            memory.set(JAVA_INT, offset + 12, Memory.toU32(this.index));
            memory.set(JAVA_DOUBLE, offset + 16, this.gain);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinConnector read(MemorySegment memory, long offset) {
            String componentNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            long slotNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 8));
            long indexNativeRead = Integer.toUnsignedLong(memory.get(JAVA_INT, offset + 12));
            double gainNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
            return new QraceTwinConnector(componentNativeRead, slotNativeRead, indexNativeRead, gainNativeRead);
        }
    }

    /**
     * A flux-tunable coupler, by its name. A number that may be left out is null if it is.
     * @param transmons The names of the transmons it couples.
     * @param maxFrequency Of its transition from |0&gt; to |1&gt; at zero flux, in Hz.
     * @param asymmetry The part of its Josephson energy left at half a flux quantum, from 0 to 1.
     * @param anharmonicity In Hz; below 0.
     * @param couplings Its exchange coupling to each of its transmons, in their order, in Hz.
     * @param directCoupling The exchange coupling between its transmons themselves, in Hz.
     * @param t1 Its relaxation time, in seconds; null if it does not decay.
     * @param t2 Its dephasing time, in seconds; given with `t1`.
     * @param fluxOffset Its flux, in flux quanta, without a current or a pulse.
     * @param fluxPerCurrent The flux, in flux quanta, of an ampere of DC current.
     * @param fluxPerAmplitude The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
     */
    public record QraceTwinCoupler(String name, String[] transmons, double maxFrequency, double asymmetry, double anharmonicity, double[] couplings, double directCoupling, Double t1, Double t2, double fluxOffset, double fluxPerCurrent, double fluxPerAmplitude) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            MemoryLayout.sequenceLayout(2, ADDRESS),
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            MemoryLayout.sequenceLayout(2, JAVA_DOUBLE),
            JAVA_DOUBLE,
            ADDRESS,
            ADDRESS,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
            Memory.checkSize("transmons", this.transmons.length, 2, true);
            for (int i = 0; i < this.transmons.length; i++) {
                memory.set(ADDRESS, offset + 8 + i * 8L, Memory.text(arena, this.transmons[i]));
            }
            memory.set(JAVA_DOUBLE, offset + 24, this.maxFrequency);
            memory.set(JAVA_DOUBLE, offset + 32, this.asymmetry);
            memory.set(JAVA_DOUBLE, offset + 40, this.anharmonicity);
            Memory.checkSize("couplings", this.couplings.length, 2, true);
            for (int i = 0; i < this.couplings.length; i++) {
                memory.set(JAVA_DOUBLE, offset + 48 + i * 8L, this.couplings[i]);
            }
            memory.set(JAVA_DOUBLE, offset + 64, this.directCoupling);
            MemorySegment t1Native = MemorySegment.NULL;
            if (this.t1 != null) {
                t1Native = arena.allocate(8L, 8L);
                t1Native.set(JAVA_DOUBLE, 0, this.t1);
            }
            memory.set(ADDRESS, offset + 72, t1Native);
            MemorySegment t2Native = MemorySegment.NULL;
            if (this.t2 != null) {
                t2Native = arena.allocate(8L, 8L);
                t2Native.set(JAVA_DOUBLE, 0, this.t2);
            }
            memory.set(ADDRESS, offset + 80, t2Native);
            memory.set(JAVA_DOUBLE, offset + 88, this.fluxOffset);
            memory.set(JAVA_DOUBLE, offset + 96, this.fluxPerCurrent);
            memory.set(JAVA_DOUBLE, offset + 104, this.fluxPerAmplitude);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinCoupler read(MemorySegment memory, long offset) {
            String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            String[] transmonsNativeRead = new String[2];
            for (int i = 0; i < transmonsNativeRead.length; i++) {
                transmonsNativeRead[i] = Memory.readText(memory.get(ADDRESS, offset + 8 + i * 8L));
            }
            double maxFrequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
            double asymmetryNativeRead = memory.get(JAVA_DOUBLE, offset + 32);
            double anharmonicityNativeRead = memory.get(JAVA_DOUBLE, offset + 40);
            double[] couplingsNativeRead = new double[2];
            for (int i = 0; i < couplingsNativeRead.length; i++) {
                couplingsNativeRead[i] = memory.get(JAVA_DOUBLE, offset + 48 + i * 8L);
            }
            double directCouplingNativeRead = memory.get(JAVA_DOUBLE, offset + 64);
            MemorySegment t1NativeReadPointer = memory.get(ADDRESS, offset + 72);
            Double t1NativeRead = Memory.isNull(t1NativeReadPointer) ? null : Memory.view(t1NativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
            MemorySegment t2NativeReadPointer = memory.get(ADDRESS, offset + 80);
            Double t2NativeRead = Memory.isNull(t2NativeReadPointer) ? null : Memory.view(t2NativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
            double fluxOffsetNativeRead = memory.get(JAVA_DOUBLE, offset + 88);
            double fluxPerCurrentNativeRead = memory.get(JAVA_DOUBLE, offset + 96);
            double fluxPerAmplitudeNativeRead = memory.get(JAVA_DOUBLE, offset + 104);
            return new QraceTwinCoupler(nameNativeRead, transmonsNativeRead, maxFrequencyNativeRead, asymmetryNativeRead, anharmonicityNativeRead, couplingsNativeRead, directCouplingNativeRead, t1NativeRead, t2NativeRead, fluxOffsetNativeRead, fluxPerCurrentNativeRead, fluxPerAmplitudeNativeRead);
        }
    }

    /**
     * What a transmon's drive line plays that also reaches another transmon.
     * @param line The transmon whose drive line it is.
     * @param transmon The transmon it also reaches.
     * @param gain Its amplitude at that transmon, against the line's at its own.
     * @param phase How far its carrier is ahead there of the line's at its own, in degrees.
     */
    public record QraceTwinCrosstalk(String line, String transmon, double gain, double phase) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            ADDRESS,
            JAVA_DOUBLE,
            JAVA_DOUBLE);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.line));
            memory.set(ADDRESS, offset + 8, Memory.text(arena, this.transmon));
            memory.set(JAVA_DOUBLE, offset + 16, this.gain);
            memory.set(JAVA_DOUBLE, offset + 24, this.phase);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinCrosstalk read(MemorySegment memory, long offset) {
            String lineNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            String transmonNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
            double gainNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
            double phaseNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
            return new QraceTwinCrosstalk(lineNativeRead, transmonNativeRead, gainNativeRead, phaseNativeRead);
        }
    }

    /**
     * The drive line of a transmon.
     */
    public record QraceTwinDrive(String transmon, QraceTwinConnector connector) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            QraceTwinConnector.LAYOUT);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.transmon));
            this.connector.write(memory, offset + 8, arena);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinDrive read(MemorySegment memory, long offset) {
            String transmonNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            QraceTwinConnector connectorNativeRead = QraceTwinConnector.read(memory, offset + 8);
            return new QraceTwinDrive(transmonNativeRead, connectorNativeRead);
        }
    }

    /**
     * A readout feedline: the resonators hanging on it, and where it meets the cluster.
     * @param transmons The names of the `transmon_count` transmons whose resonators hang on it.
     * @param source The output that drives it.
     * @param sink The input it reaches.
     * @param noise The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale units.
     * @param delay The time of flight from its output to its input, in ns.
     */
    public record QraceTwinFeedline(String[] transmons, QraceTwinConnector source, QraceTwinConnector sink, double noise, long delay) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_LONG,
            QraceTwinConnector.LAYOUT,
            QraceTwinConnector.LAYOUT,
            JAVA_DOUBLE,
            JAVA_LONG);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            MemorySegment transmonsNative = Memory.allocate(arena, 8L, 8L, this.transmons.length);
            for (int i = 0; i < this.transmons.length; i++) {
                transmonsNative.set(ADDRESS, i * 8L, Memory.text(arena, this.transmons[i]));
            }
            memory.set(ADDRESS, offset + 0, transmonsNative);
            memory.set(JAVA_LONG, offset + 8, Memory.length("transmon_count", transmons.length));
            this.source.write(memory, offset + 16, arena);
            this.sink.write(memory, offset + 40, arena);
            memory.set(JAVA_DOUBLE, offset + 64, this.noise);
            memory.set(JAVA_LONG, offset + 72, this.delay);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinFeedline read(MemorySegment memory, long offset) {
            String[] transmonsNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
            MemorySegment transmonsNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), transmonsNativeRead.length * 8L);
            for (int i = 0; i < transmonsNativeRead.length; i++) {
                transmonsNativeRead[i] = Memory.readText(transmonsNativeReadView.get(ADDRESS, i * 8L));
            }
            QraceTwinConnector sourceNativeRead = QraceTwinConnector.read(memory, offset + 16);
            QraceTwinConnector sinkNativeRead = QraceTwinConnector.read(memory, offset + 40);
            double noiseNativeRead = memory.get(JAVA_DOUBLE, offset + 64);
            long delayNativeRead = memory.get(JAVA_LONG, offset + 72);
            return new QraceTwinFeedline(transmonsNativeRead, sourceNativeRead, sinkNativeRead, noiseNativeRead, delayNativeRead);
        }
    }

    /**
     * A coupler's flux line.
     * @param mixerFrequency The frequency of the local oscillator that mixes an RF output down, in Hz; null for a baseband output.
     */
    public record QraceTwinFluxLine(String coupler, QraceTwinConnector port, Double mixerFrequency) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            QraceTwinConnector.LAYOUT,
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.coupler));
            this.port.write(memory, offset + 8, arena);
            MemorySegment mixerFrequencyNative = MemorySegment.NULL;
            if (this.mixerFrequency != null) {
                mixerFrequencyNative = arena.allocate(8L, 8L);
                mixerFrequencyNative.set(JAVA_DOUBLE, 0, this.mixerFrequency);
            }
            memory.set(ADDRESS, offset + 32, mixerFrequencyNative);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinFluxLine read(MemorySegment memory, long offset) {
            String couplerNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            QraceTwinConnector portNativeRead = QraceTwinConnector.read(memory, offset + 8);
            MemorySegment mixerFrequencyNativeReadPointer = memory.get(ADDRESS, offset + 32);
            Double mixerFrequencyNativeRead = Memory.isNull(mixerFrequencyNativeReadPointer) ? null : Memory.view(mixerFrequencyNativeReadPointer, 8L).get(JAVA_DOUBLE, 0);
            return new QraceTwinFluxLine(couplerNativeRead, portNativeRead, mixerFrequencyNativeRead);
        }
    }

    /**
     * A module of a twin's cluster, in a slot.
     */
    public record QraceTwinModule(long slot, QraceTwinModuleType moduleType) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            JAVA_INT,
            JAVA_INT);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(JAVA_INT, offset + 0, Memory.toU32(this.slot));
            memory.set(JAVA_INT, offset + 4, this.moduleType.value);
        }
    }

    /**
     * How a twin is started. Zeros and nulls are the defaults.
     * @param cluster The name the wiring gives the cluster; `cluster` if null.
     * @param port The cluster's local port; 0 picks a free one.
     * @param seed What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
     * @param modules `module_count` modules, each in a slot the wiring would give another module. Each other slot the wiring names gets the module it needs.
     * @param idn The answer to `*IDN?`; that of a cluster if null.
     * @param otherClusters `other_cluster_count` further clusters, besides `cluster`; none if 0.
     */
    public record QraceTwinOptions(String cluster, int port, Long seed, QraceTwinModule[] modules, String idn, QraceTwinCluster[] otherClusters) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_SHORT,
            MemoryLayout.paddingLayout(6),
            ADDRESS,
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            ADDRESS,
            JAVA_LONG);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.cluster));
            memory.set(JAVA_SHORT, offset + 8, Memory.toU16(this.port));
            MemorySegment seedNative = MemorySegment.NULL;
            if (this.seed != null) {
                seedNative = arena.allocate(8L, 8L);
                seedNative.set(JAVA_LONG, 0, this.seed);
            }
            memory.set(ADDRESS, offset + 16, seedNative);
            MemorySegment modulesNative = Memory.allocate(arena, QraceTwinModule.SIZE, QraceTwinModule.ALIGNMENT, this.modules.length);
            for (int i = 0; i < this.modules.length; i++) {
                this.modules[i].write(modulesNative, i * QraceTwinModule.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 24, modulesNative);
            memory.set(JAVA_LONG, offset + 32, Memory.length("module_count", modules.length));
            memory.set(ADDRESS, offset + 40, Memory.text(arena, this.idn));
            MemorySegment otherClustersNative = Memory.allocate(arena, QraceTwinCluster.SIZE, QraceTwinCluster.ALIGNMENT, this.otherClusters.length);
            for (int i = 0; i < this.otherClusters.length; i++) {
                this.otherClusters[i].write(otherClustersNative, i * QraceTwinCluster.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 48, otherClustersNative);
            memory.set(JAVA_LONG, offset + 56, Memory.length("other_cluster_count", otherClusters.length));
        }
    }

    /**
     * Where an SPI rack of a twin listens.
     * @param address `socket://HOST:PORT`.
     */
    public record QraceTwinRack(String name, String address) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            ADDRESS);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinRack read(MemorySegment memory, long offset) {
            String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            String addressNativeRead = Memory.readText(memory.get(ADDRESS, offset + 8));
            return new QraceTwinRack(nameNativeRead, addressNativeRead);
        }
    }

    /**
     * A transmon's readout resonator, by the name of its transmon.
     * @param frequency Of its dip with its transmon in |0&gt;, at a weak readout, in Hz.
     * @param dispersiveShift The shift of its dip, in Hz, with its transmon in |1&gt;; not 0.
     * @param bareFrequency Of its dip at a readout too strong for the transmon to shift it, in Hz.
     * @param criticalAmplitude The amplitude at the chip at which its dip is half way to its bare frequency.
     */
    public record QraceTwinResonator(String name, double frequency, double dispersiveShift, double bareFrequency, double criticalAmplitude, double internalQuality, double couplingQuality) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
            memory.set(JAVA_DOUBLE, offset + 8, this.frequency);
            memory.set(JAVA_DOUBLE, offset + 16, this.dispersiveShift);
            memory.set(JAVA_DOUBLE, offset + 24, this.bareFrequency);
            memory.set(JAVA_DOUBLE, offset + 32, this.criticalAmplitude);
            memory.set(JAVA_DOUBLE, offset + 40, this.internalQuality);
            memory.set(JAVA_DOUBLE, offset + 48, this.couplingQuality);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinResonator read(MemorySegment memory, long offset) {
            String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            double frequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 8);
            double dispersiveShiftNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
            double bareFrequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
            double criticalAmplitudeNativeRead = memory.get(JAVA_DOUBLE, offset + 32);
            double internalQualityNativeRead = memory.get(JAVA_DOUBLE, offset + 40);
            double couplingQualityNativeRead = memory.get(JAVA_DOUBLE, offset + 48);
            return new QraceTwinResonator(nameNativeRead, frequencyNativeRead, dispersiveShiftNativeRead, bareFrequencyNativeRead, criticalAmplitudeNativeRead, internalQualityNativeRead, couplingQualityNativeRead);
        }
    }

    /**
     * A fixed-frequency transmon of a chip, by its name.
     * @param frequency Of the transition from |0&gt; to |1&gt;, in Hz.
     * @param anharmonicity The frequency of |1&gt; to |2&gt; less that of |0&gt; to |1&gt;, in Hz; below 0.
     * @param rabiFrequency The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
     * @param t1 The relaxation time, in seconds.
     * @param t2 The dephasing time, in seconds: at most twice `t1`.
     * @param residualPopulation The population of |1&gt; that it relaxes to, as its bath excites it, from 0 up to 0.5.
     * @param frequencyDrift How far its frequency wanders, in Hz over the square root of a second the chip plays.
     */
    public record QraceTwinTransmon(String name, double frequency, double anharmonicity, double rabiFrequency, double t1, double t2, QraceTwinPhaseDirection phaseDirection, double residualPopulation, double frequencyDrift) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_DOUBLE,
            JAVA_INT,
            MemoryLayout.paddingLayout(4),
            JAVA_DOUBLE,
            JAVA_DOUBLE);
        static final long SIZE = LAYOUT.byteSize();
        static final long ALIGNMENT = LAYOUT.byteAlignment();

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            memory.set(ADDRESS, offset + 0, Memory.text(arena, this.name));
            memory.set(JAVA_DOUBLE, offset + 8, this.frequency);
            memory.set(JAVA_DOUBLE, offset + 16, this.anharmonicity);
            memory.set(JAVA_DOUBLE, offset + 24, this.rabiFrequency);
            memory.set(JAVA_DOUBLE, offset + 32, this.t1);
            memory.set(JAVA_DOUBLE, offset + 40, this.t2);
            memory.set(JAVA_INT, offset + 48, this.phaseDirection.value);
            memory.set(JAVA_DOUBLE, offset + 56, this.residualPopulation);
            memory.set(JAVA_DOUBLE, offset + 64, this.frequencyDrift);
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinTransmon read(MemorySegment memory, long offset) {
            String nameNativeRead = Memory.readText(memory.get(ADDRESS, offset + 0));
            double frequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 8);
            double anharmonicityNativeRead = memory.get(JAVA_DOUBLE, offset + 16);
            double rabiFrequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
            double t1NativeRead = memory.get(JAVA_DOUBLE, offset + 32);
            double t2NativeRead = memory.get(JAVA_DOUBLE, offset + 40);
            QraceTwinPhaseDirection phaseDirectionNativeRead = QraceTwinPhaseDirection.of(memory.get(JAVA_INT, offset + 48));
            double residualPopulationNativeRead = memory.get(JAVA_DOUBLE, offset + 56);
            double frequencyDriftNativeRead = memory.get(JAVA_DOUBLE, offset + 64);
            return new QraceTwinTransmon(nameNativeRead, frequencyNativeRead, anharmonicityNativeRead, rabiFrequencyNativeRead, t1NativeRead, t2NativeRead, phaseDirectionNativeRead, residualPopulationNativeRead, frequencyDriftNativeRead);
        }
    }

    /**
     * A wiring: each array holds its count of values, and is null if that is 0.
     * @param synq The names of the clusters that SYNQ joins, which share their reference.
     */
    public record QraceTwinWiringValues(QraceTwinDrive[] drives, QraceTwinFeedline[] feedlines, QraceTwinFluxLine[] fluxes, QraceTwinBiasLine[] biases, QraceTwinCrosstalk[] crosstalk, String[] synq) {
        static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
            ADDRESS,
            JAVA_LONG,
            ADDRESS,
            JAVA_LONG,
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

        /** Writes this where C reads it. What it points to lives as long as the arena. */
        void write(MemorySegment memory, long offset, Arena arena) {
            MemorySegment drivesNative = Memory.allocate(arena, QraceTwinDrive.SIZE, QraceTwinDrive.ALIGNMENT, this.drives.length);
            for (int i = 0; i < this.drives.length; i++) {
                this.drives[i].write(drivesNative, i * QraceTwinDrive.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 0, drivesNative);
            memory.set(JAVA_LONG, offset + 8, Memory.length("drive_count", drives.length));
            MemorySegment feedlinesNative = Memory.allocate(arena, QraceTwinFeedline.SIZE, QraceTwinFeedline.ALIGNMENT, this.feedlines.length);
            for (int i = 0; i < this.feedlines.length; i++) {
                this.feedlines[i].write(feedlinesNative, i * QraceTwinFeedline.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 16, feedlinesNative);
            memory.set(JAVA_LONG, offset + 24, Memory.length("feedline_count", feedlines.length));
            MemorySegment fluxesNative = Memory.allocate(arena, QraceTwinFluxLine.SIZE, QraceTwinFluxLine.ALIGNMENT, this.fluxes.length);
            for (int i = 0; i < this.fluxes.length; i++) {
                this.fluxes[i].write(fluxesNative, i * QraceTwinFluxLine.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 32, fluxesNative);
            memory.set(JAVA_LONG, offset + 40, Memory.length("flux_count", fluxes.length));
            MemorySegment biasesNative = Memory.allocate(arena, QraceTwinBiasLine.SIZE, QraceTwinBiasLine.ALIGNMENT, this.biases.length);
            for (int i = 0; i < this.biases.length; i++) {
                this.biases[i].write(biasesNative, i * QraceTwinBiasLine.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 48, biasesNative);
            memory.set(JAVA_LONG, offset + 56, Memory.length("bias_count", biases.length));
            MemorySegment crosstalkNative = Memory.allocate(arena, QraceTwinCrosstalk.SIZE, QraceTwinCrosstalk.ALIGNMENT, this.crosstalk.length);
            for (int i = 0; i < this.crosstalk.length; i++) {
                this.crosstalk[i].write(crosstalkNative, i * QraceTwinCrosstalk.SIZE, arena);
            }
            memory.set(ADDRESS, offset + 64, crosstalkNative);
            memory.set(JAVA_LONG, offset + 72, Memory.length("crosstalk_count", crosstalk.length));
            MemorySegment synqNative = Memory.allocate(arena, 8L, 8L, this.synq.length);
            for (int i = 0; i < this.synq.length; i++) {
                synqNative.set(ADDRESS, i * 8L, Memory.text(arena, this.synq[i]));
            }
            memory.set(ADDRESS, offset + 80, synqNative);
            memory.set(JAVA_LONG, offset + 88, Memory.length("synq_count", synq.length));
        }

        /** Reads one from where C wrote it, with a copy of all it points to. */
        static QraceTwinWiringValues read(MemorySegment memory, long offset) {
            QraceTwinDrive[] drivesNativeRead = new QraceTwinDrive[Memory.count(memory.get(ADDRESS, offset + 0), memory.get(JAVA_LONG, offset + 8))];
            MemorySegment drivesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 0), drivesNativeRead.length * QraceTwinDrive.SIZE);
            for (int i = 0; i < drivesNativeRead.length; i++) {
                drivesNativeRead[i] = QraceTwinDrive.read(drivesNativeReadView, i * QraceTwinDrive.SIZE);
            }
            QraceTwinFeedline[] feedlinesNativeRead = new QraceTwinFeedline[Memory.count(memory.get(ADDRESS, offset + 16), memory.get(JAVA_LONG, offset + 24))];
            MemorySegment feedlinesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 16), feedlinesNativeRead.length * QraceTwinFeedline.SIZE);
            for (int i = 0; i < feedlinesNativeRead.length; i++) {
                feedlinesNativeRead[i] = QraceTwinFeedline.read(feedlinesNativeReadView, i * QraceTwinFeedline.SIZE);
            }
            QraceTwinFluxLine[] fluxesNativeRead = new QraceTwinFluxLine[Memory.count(memory.get(ADDRESS, offset + 32), memory.get(JAVA_LONG, offset + 40))];
            MemorySegment fluxesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 32), fluxesNativeRead.length * QraceTwinFluxLine.SIZE);
            for (int i = 0; i < fluxesNativeRead.length; i++) {
                fluxesNativeRead[i] = QraceTwinFluxLine.read(fluxesNativeReadView, i * QraceTwinFluxLine.SIZE);
            }
            QraceTwinBiasLine[] biasesNativeRead = new QraceTwinBiasLine[Memory.count(memory.get(ADDRESS, offset + 48), memory.get(JAVA_LONG, offset + 56))];
            MemorySegment biasesNativeReadView = Memory.view(memory.get(ADDRESS, offset + 48), biasesNativeRead.length * QraceTwinBiasLine.SIZE);
            for (int i = 0; i < biasesNativeRead.length; i++) {
                biasesNativeRead[i] = QraceTwinBiasLine.read(biasesNativeReadView, i * QraceTwinBiasLine.SIZE);
            }
            QraceTwinCrosstalk[] crosstalkNativeRead = new QraceTwinCrosstalk[Memory.count(memory.get(ADDRESS, offset + 64), memory.get(JAVA_LONG, offset + 72))];
            MemorySegment crosstalkNativeReadView = Memory.view(memory.get(ADDRESS, offset + 64), crosstalkNativeRead.length * QraceTwinCrosstalk.SIZE);
            for (int i = 0; i < crosstalkNativeRead.length; i++) {
                crosstalkNativeRead[i] = QraceTwinCrosstalk.read(crosstalkNativeReadView, i * QraceTwinCrosstalk.SIZE);
            }
            String[] synqNativeRead = new String[Memory.count(memory.get(ADDRESS, offset + 80), memory.get(JAVA_LONG, offset + 88))];
            MemorySegment synqNativeReadView = Memory.view(memory.get(ADDRESS, offset + 80), synqNativeRead.length * 8L);
            for (int i = 0; i < synqNativeRead.length; i++) {
                synqNativeRead[i] = Memory.readText(synqNativeReadView.get(ADDRESS, i * 8L));
            }
            return new QraceTwinWiringValues(drivesNativeRead, feedlinesNativeRead, fluxesNativeRead, biasesNativeRead, crosstalkNativeRead, synqNativeRead);
        }
    }
}
