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

package qrace.control.tests.utils;

import java.io.IOException;
import java.nio.file.Path;
import qrace.control.Chip;
import qrace.control.CompileOptions;
import qrace.control.CompiledInstructions;
import qrace.control.Compiler;
import qrace.control.DeviceConfig;
import qrace.control.HardwareConfig;
import qrace.control.Twin;
import qrace.control.TwinOptions;
import qrace.control.Wiring;

/** A chip of two transmons, with what goes with it. */
public final class TwoQubits {
    /** Where its files are. */
    public static final Path FOLDER = Repository.getPath("crates/twin/twin/examples/data");

    /** Puts a qubit in 1 and reads it. */
    public static final String ONE = """
        OPENQASM 3;
        include "stdgates.inc";
        qubit q;
        bit c;
        reset q;
        x q;
        c = measure q;
        """;

    private TwoQubits() {
    }

    /** Compiles a program for the chip. */
    public static CompiledInstructions compile(String program, CompileOptions options) throws IOException {
        try (DeviceConfig device = DeviceConfig.fromFile(FOLDER.resolve("device.json"));
                HardwareConfig hardware = HardwareConfig.fromFile(FOLDER.resolve("hardware.json"))) {
            return Compiler.compile(program, device, hardware, options);
        }
    }

    /** Compiles a program that is run once. */
    public static CompiledInstructions compile(String program) throws IOException {
        return compile(program, new CompileOptions());
    }

    /** Starts the chip. */
    public static Twin startTwin(TwinOptions options) throws IOException {
        try (Chip chip = Chip.fromFile(FOLDER.resolve("chip.toml"));
                Wiring wiring = Wiring.fromFile(FOLDER.resolve("wiring.toml"))) {
            return Twin.start(chip, wiring, options);
        }
    }

    /** Starts the chip with no options. */
    public static Twin startTwin() throws IOException {
        return startTwin(new TwinOptions());
    }
}
