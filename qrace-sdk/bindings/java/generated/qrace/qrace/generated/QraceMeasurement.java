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

/**
 * One measurement of a circuit.
 * @param circuit The place of the circuit in the job, from 0.
 * @param qubit The number that the backend's owners know the qubit by, as 12 of `q12`.
 * @param clbit The bit of the circuit that it was measured into.
 * @param frequency At `QRACE_MEAS_RAW`, the frequency that the signal is still at, in Hz; 0 at the others.
 * @param start At `QRACE_MEAS_RAW`, the seconds from where the phase of that frequency is zero to the first point; 0 at the others.
 */
public record QraceMeasurement(long circuit, long qubit, long clbit, double frequency, double start) {
    static final MemoryLayout LAYOUT = MemoryLayout.structLayout(
        JAVA_LONG,
        JAVA_LONG,
        JAVA_LONG,
        JAVA_DOUBLE,
        JAVA_DOUBLE);
    static final long SIZE = LAYOUT.byteSize();
    static final long ALIGNMENT = LAYOUT.byteAlignment();

    /** Reads one from where C wrote it, with a copy of all it points to. */
    static QraceMeasurement read(MemorySegment memory, long offset) {
        long circuitNativeRead = memory.get(JAVA_LONG, offset + 0);
        long qubitNativeRead = memory.get(JAVA_LONG, offset + 8);
        long clbitNativeRead = memory.get(JAVA_LONG, offset + 16);
        double frequencyNativeRead = memory.get(JAVA_DOUBLE, offset + 24);
        double startNativeRead = memory.get(JAVA_DOUBLE, offset + 32);
        return new QraceMeasurement(circuitNativeRead, qubitNativeRead, clbitNativeRead, frequencyNativeRead, startNativeRead);
    }
}
