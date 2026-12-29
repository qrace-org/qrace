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

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import qrace.control.AcquisitionResult;
import qrace.control.Cluster;
import qrace.control.ClusterInstructions;
import qrace.control.CompileOptions;
import qrace.control.Compiler;
import qrace.control.DeviceConfig;
import qrace.control.HardwareConfig;
import qrace.control.SpiModuleType;
import qrace.control.SpiRack;

/**
 * Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster and counts
 * what each bit measured.
 *
 * <p>The arguments are ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...: the address of the cluster, the
 * serial port of the rack, the address of its S4g module, the three files, such as the two_qubits ones of
 * crates/interface/rust/examples/data, and a current in amperes for each DAC of the module from 0 up, the
 * bias of the flux line of each qubit.
 */
public class RunTwoQubits {
    private static final int SHOTS = 1024;
    /** A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA. */
    private static final SpiRack.Ramp RAMP = new SpiRack.Ramp(10e-3, 0.1e-3);

    public static void main(String[] args) throws Exception {
        if (args.length < 7 || args.length > 10) {
            System.err.println("usage: RunTwoQubits ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...");
            System.exit(1);
        }
        List<Double> currents = Arrays.stream(args).skip(6).map(Double::valueOf).toList();
        String program = Files.readString(Path.of(args[3]));
        CompileOptions options = new CompileOptions().withRepetitions(SHOTS);

        // Compile first: a program that cannot run changes no bias.
        try (var device = DeviceConfig.fromFile(Path.of(args[4]));
                var hardware = HardwareConfig.fromFile(Path.of(args[5]));
                var compiled = Compiler.compile(program, device, hardware, options)) {
            if (compiled.clusters().size() != 1) {
                System.err.println("this example runs a program that uses exactly one cluster");
                System.exit(1);
            }
            Map.Entry<String, ClusterInstructions> named = compiled.clusters().entrySet().iterator().next();

            // Reach the cluster next: one that is not there changes no bias either.
            try (var cluster = Cluster.connect(args[0])) {
                setBiases(args[1], Integer.parseInt(args[2]), currents);
                System.out.println(SHOTS + " shots on " + named.getKey());
                cluster.run(named.getValue()).forEach(RunTwoQubits::printCounts);
            }
        }
    }

    /**
     * Ramps each DAC of an S4g to its current. If one cannot be set, those before it are ramped back to what
     * they were.
     */
    private static void setBiases(String port, int address, List<Double> currents) {
        List<Double> previous = new ArrayList<>();
        try (var rack = SpiRack.connect(port)) {
            try {
                rack.addSpiModule(address, SpiModuleType.S4G);
                for (int dac = 0; dac < currents.size(); dac++) {
                    rack.setRamp(address, dac, RAMP);
                    previous.add(rack.getCurrent(address, dac));
                    rack.setCurrent(address, dac, currents.get(dac));
                }
                for (int dac = 0; dac < currents.size(); dac++) {
                    System.out.println("flux bias " + dac + ": " + rack.getCurrent(address, dac) + " A");
                }
            } catch (RuntimeException failure) {
                for (int dac = 0; dac < previous.size(); dac++) {
                    rack.setCurrent(address, dac, previous.get(dac));
                }
                throw failure;
            }
        }
    }

    private static void printCounts(String label, AcquisitionResult result) {
        if (!(result instanceof AcquisitionResult.Thresholded bits)) {
            System.out.println(label + ": not a bit");
            return;
        }
        int zeros = Collections.frequency(bits.values(), 0.0);
        int ones = Collections.frequency(bits.values(), 1.0);
        int others = bits.values().size() - zeros - ones;
        System.out.println(label + ": " + zeros + " zeros, " + ones + " ones, " + others + " not measured");
    }
}
