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

/**
 * A setting of a module that is one number. The index says which output, input or oscillator.
 */
public enum RfqModuleParameter {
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

    RfqModuleParameter(int value) {
        this.value = value;
    }

    /** The variant C has a number for. */
    public static RfqModuleParameter of(int value) {
        for (RfqModuleParameter variant : values()) {
            if (variant.value == value) {
                return variant;
            }
        }
        throw new IllegalArgumentException("RfqModuleParameter has no variant " + value);
    }
}
