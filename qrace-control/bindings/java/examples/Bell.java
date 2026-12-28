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

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Collections;
import rfqontrol.AcquisitionResult;
import rfqontrol.Chip;
import rfqontrol.Cluster;
import rfqontrol.ClusterInstructions;
import rfqontrol.CompileOptions;
import rfqontrol.Compiler;
import rfqontrol.DeviceConfig;
import rfqontrol.HardwareConfig;
import rfqontrol.Twin;
import rfqontrol.TwinOptions;
import rfqontrol.Wiring;

/**
 * Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it reads are in
 * crates/twin/twin/examples/data, and are looked for where it is run.
 */
public class Bell {
    public static void main(String[] args) throws Exception {
        String program = Files.readString(Path.of("bell.qasm"));
        CompileOptions options = new CompileOptions().withRepetitions(200);

        try (var device = DeviceConfig.fromFile(Path.of("device.json"));
                var hardware = HardwareConfig.fromFile(Path.of("hardware.json"));
                var compiled = Compiler.compile(program, device, hardware, options);
                var chip = Chip.fromFile(Path.of("chip.toml"));
                var wiring = Wiring.fromFile(Path.of("wiring.toml"));
                var twin = Twin.start(chip, wiring, new TwinOptions().withSeed(7));
                var cluster = Cluster.connect(twin.clusterAddress())) {
            for (ClusterInstructions instructions : compiled.clusters().values()) {
                cluster.run(instructions).forEach(Bell::printOnes);
            }
        }
    }

    private static void printOnes(String bit, AcquisitionResult result) {
        if (result instanceof AcquisitionResult.Thresholded bits) {
            int ones = Collections.frequency(bits.values(), 1.0);
            System.out.println(bit + " was 1 in " + ones + " of " + bits.repetitions() + " runs");
        }
    }
}
