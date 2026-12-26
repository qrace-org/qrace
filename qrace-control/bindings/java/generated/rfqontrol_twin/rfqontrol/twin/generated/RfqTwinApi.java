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

/** The functions of rfqontrol_twin_ffi, version 2026.12.0. */
public final class RfqTwinApi {
    /** The version of the library this was generated from. */
    public static final String VERSION = "2026.12.0";

    private RfqTwinApi() {
    }

    /**
     * Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
     * valid until the chip is freed.
     */
    public static RfqTwinChipValues chipGetValues(RfqTwinChip chip) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(chip)) {
            MemorySegment chipNative = uses.getPointer(chip);
            MemorySegment valuesNative = arena.allocate(RfqTwinChipValues.SIZE, RfqTwinChipValues.ALIGNMENT);
            check(Native.rfq_twin_chip_get_values(chipNative, valuesNative));
            return RfqTwinChipValues.read(valuesNative, 0);
        }
    }

    /**
     * Makes a chip of values, and checks it as `rfq_twin_chip_read` checks one it reads. A name given
     * twice is refused. The values are copied: they may be freed once it returns.
     *
     * On success `*chip` is a handle to free with `rfq_twin_chip_free`; on failure it is null.
     */
    public static RfqTwinChip chipNew(RfqTwinChipValues values) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesNative = MemorySegment.NULL;
            if (values != null) {
                valuesNative = arena.allocate(RfqTwinChipValues.SIZE, RfqTwinChipValues.ALIGNMENT);
                values.write(valuesNative, 0, arena);
            }
            MemorySegment chipNative = arena.allocate(8L, 8L);
            check(Native.rfq_twin_chip_new(valuesNative, chipNative));
            return new RfqTwinChip(chipNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
     * others, each of its type and in its range, and that its names match.
     *
     * On success `*chip` is a handle to free with `rfq_twin_chip_free`; on failure it is null.
     */
    public static RfqTwinChip chipRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment chipNative = arena.allocate(8L, 8L);
            check(Native.rfq_twin_chip_read(Memory.text(arena, text), format.value, chipNative));
            return new RfqTwinChip(chipNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a chip to `*json`, every attribute of it set. Free it with `rfq_twin_free_string`.
     */
    public static String chipToJson(RfqTwinChip chip) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(chip)) {
            MemorySegment chipNative = uses.getPointer(chip);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_twin_chip_to_json(chipNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
     */
    public static RfqTwinAddresses getAddresses(RfqTwin twin) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(twin)) {
            MemorySegment twinNative = uses.getPointer(twin);
            MemorySegment addressesNative = arena.allocate(RfqTwinAddresses.SIZE, RfqTwinAddresses.ALIGNMENT);
            check(Native.rfq_twin_get_addresses(twinNative, addressesNative));
            return RfqTwinAddresses.read(addressesNative, 0);
        }
    }

    /**
     * Starts a twin of a chip and the wiring of the instruments to it, on free local ports, and
     * writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
     * be freed once it returns.
     *
     * `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
     * that does not fit the wiring, are `RFQ_TWIN_INVALID_INPUT`.
     */
    public static RfqTwin start(RfqTwinChip chip, RfqTwinWiring wiring, RfqTwinOptions options) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(chip, wiring)) {
            MemorySegment chipNative = uses.getPointer(chip);
            MemorySegment wiringNative = uses.getPointer(wiring);
            MemorySegment optionsNative = MemorySegment.NULL;
            if (options != null) {
                optionsNative = arena.allocate(RfqTwinOptions.SIZE, RfqTwinOptions.ALIGNMENT);
                options.write(optionsNative, 0, arena);
            }
            MemorySegment twinNative = arena.allocate(8L, 8L);
            check(Native.rfq_twin_start(chipNative, wiringNative, optionsNative, twinNative));
            return new RfqTwin(twinNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
     */
    public static RfqTwinWiringValues wiringGetValues(RfqTwinWiring wiring) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(wiring)) {
            MemorySegment wiringNative = uses.getPointer(wiring);
            MemorySegment valuesNative = arena.allocate(RfqTwinWiringValues.SIZE, RfqTwinWiringValues.ALIGNMENT);
            check(Native.rfq_twin_wiring_get_values(wiringNative, valuesNative));
            return RfqTwinWiringValues.read(valuesNative, 0);
        }
    }

    /**
     * Makes a wiring of values, and checks it as `rfq_twin_wiring_read` checks one it reads, as
     * `rfq_twin_chip_new` makes a chip. Free it with `rfq_twin_wiring_free`.
     */
    public static RfqTwinWiring wiringNew(RfqTwinWiringValues values) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment valuesNative = MemorySegment.NULL;
            if (values != null) {
                valuesNative = arena.allocate(RfqTwinWiringValues.SIZE, RfqTwinWiringValues.ALIGNMENT);
                values.write(valuesNative, 0, arena);
            }
            MemorySegment wiringNative = arena.allocate(8L, 8L);
            check(Native.rfq_twin_wiring_new(valuesNative, wiringNative));
            return new RfqTwinWiring(wiringNative.get(ADDRESS, 0));
        }
    }

    /**
     * Reads a wiring from text of a format, as `rfq_twin_chip_read` reads a chip. Its values are
     * checked as far as they can be without the chip and the cluster, which starting a twin checks.
     * Free it with `rfq_twin_wiring_free`.
     */
    public static RfqTwinWiring wiringRead(String text, RfqFormat format) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment wiringNative = arena.allocate(8L, 8L);
            check(Native.rfq_twin_wiring_read(Memory.text(arena, text), format.value, wiringNative));
            return new RfqTwinWiring(wiringNative.get(ADDRESS, 0));
        }
    }

    /**
     * Writes a wiring to `*json`. Free it with `rfq_twin_free_string`.
     */
    public static String wiringToJson(RfqTwinWiring wiring) {
        try (Arena arena = Arena.ofConfined(); Memory.Uses uses = new Memory.Uses(wiring)) {
            MemorySegment wiringNative = uses.getPointer(wiring);
            MemorySegment jsonNative = arena.allocate(8L, 8L);
            check(Native.rfq_twin_wiring_to_json(wiringNative, jsonNative));
            return takeText(jsonNative.get(ADDRESS, 0));
        }
    }

    private static void check(int status) {
        if (status == 0) {
            return;
        }
        String message = Memory.readText(Native.rfq_twin_last_error_message());
        long line = 0;
        long column = 0;
        String detail = null;
        throw new rfqontrol.RfqontrolException(RfqTwinStatus.of(status), message == null ? "" : message, line, column, detail);
    }

    private static String takeText(MemorySegment text) {
        String read = Memory.readText(text);
        Native.rfq_twin_free_string(text);
        return read;
    }
}
