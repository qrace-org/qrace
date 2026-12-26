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

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.util.ArrayList;
import java.util.List;

/** What the generated functions share: text, arrays and the handles a call holds. */
@SuppressWarnings("restricted")
final class Memory {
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

    /** The handles a call holds, so that none is freed while the library reads it. */
    static final class Uses implements AutoCloseable {
        private final List<RfqTwinHandle> held = new ArrayList<>();

        /** The pointer of a handle, held until this closes; null for no handle. */
        MemorySegment acquire(RfqTwinHandle handle) {
            if (handle == null) {
                return MemorySegment.NULL;
            }
            MemorySegment pointer = handle.acquire();
            held.add(handle);
            return pointer;
        }

        @Override
        public void close() {
            for (RfqTwinHandle handle : held) {
                handle.release();
            }
        }
    }
}
