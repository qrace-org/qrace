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

package qrace.twin;

import static org.junit.jupiter.api.Assertions.assertTrue;

import qrace.Counts;
import qrace.QuantumCircuit;
import qrace.SimulationOptions;
import qrace.Simulator;
import qrace.Target;
import qrace.Transpiler;
import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;
import qrace.control.AcquisitionResult;
import qrace.control.Chip;
import qrace.control.Cluster;
import qrace.control.CompileOptions;
import qrace.control.Compiler;
import qrace.control.DeviceConfig;
import qrace.control.HardwareConfig;
import qrace.control.Twin;
import qrace.control.TwinOptions;
import qrace.control.Wiring;

/** A circuit gives the same counts simulated and on qrace-control's twin of a chip. */
class TwinTests {
    private static final int SHOTS = 500;

    /** The most shots that may differ: the gates and the readout are as good as a chip's. */
    private static final int MAX_DIFFERENCE = SHOTS / 10;

    /** The top of the repository: Gradle runs the tests in {@code bindings/java/tests-on-twin}. */
    private static final Path REPOSITORY = Path.of("../../..").toAbsolutePath().normalize();
    private static final Path FOLDER = REPOSITORY.resolve("examples/twin");

    private static final Pattern EXAMPLE =
        Pattern.compile("^```java\n(.*?)^```$", Pattern.MULTILINE | Pattern.DOTALL);

    @TestFactory
    Stream<DynamicTest> a_circuit_is_counted_on_the_twin_as_it_is_simulated() {
        return Stream.of(
            "h q[0]; cx q[0], q[1]; c = measure q;",
            "h q[0]; cx q[0], q[1]; h q; c = measure q;",
            "h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;",
            "h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];"
        ).map(statements -> DynamicTest.dynamicTest(statements, () -> assertCountedAsSimulated(statements)));
    }

    @Test
    void the_example_in_the_documentation_runs_as_it_is_written() throws Exception {
        String page = Files.readString(REPOSITORY.resolve("docs/src/running-on-hardware.md"));
        Matcher example = EXAMPLE.matcher(page);
        assertTrue(example.find(), "the page has no example in Java");

        String output = runInFolder(example.group(1));

        assertTrue(output.contains("11: "), output);
    }

    private static void assertCountedAsSimulated(String statements) throws IOException {
        String program = "include \"stdgates.inc\"; qubit[2] q; bit[2] c; " + statements;
        try (var circuit = QuantumCircuit.fromQasm(program)) {
            var options = new SimulationOptions().withShots(SHOTS).withSeed(1);
            Map<String, Long> simulated = Simulator.simulate(circuit, options).getCounts();
            Map<String, Long> measured = runOnTwin(circuit);

            long difference = countDifferingShots(simulated, measured);
            assertTrue(difference <= MAX_DIFFERENCE, simulated + " simulated, and " + measured + " on the twin");
        }
    }

    /** Fits a circuit to the chip, runs it there, and counts what it measured. */
    private static Map<String, Long> runOnTwin(QuantumCircuit circuit) throws IOException {
        var options = new CompileOptions().withRepetitions(SHOTS);
        try (var target = Target.fromDeviceConfig(Files.readString(FOLDER.resolve("device.json")));
                var fitted = Transpiler.transpile(circuit, target).circuit();
                var device = DeviceConfig.fromFile(FOLDER.resolve("device.json"));
                var hardware = HardwareConfig.fromFile(FOLDER.resolve("hardware.json"));
                var compiled = Compiler.compile(fitted.toQasm(), device, hardware, options);
                var chip = Chip.fromFile(FOLDER.resolve("chip.toml"));
                var wiring = Wiring.fromFile(FOLDER.resolve("wiring.toml"));
                var twin = Twin.start(chip, wiring, new TwinOptions().withSeed(7));
                var cluster = Cluster.connect(twin.clusterAddress())) {
            var bits = new HashMap<String, double[]>();
            cluster.run(compiled.clusters().get("cluster")).forEach((bit, result) -> {
                List<Double> values = ((AcquisitionResult.Thresholded) result).values();
                bits.put(bit, values.stream().mapToDouble(value -> value).toArray());
            });
            return Counts.fromShots(fitted, bits);
        }
    }

    /** How many shots of one run would need another value for its counts to be the other's. */
    private static long countDifferingShots(Map<String, Long> counts, Map<String, Long> others) {
        return counts.entrySet().stream()
            .mapToLong(count -> Math.max(0, count.getValue() - others.getOrDefault(count.getKey(), 0L)))
            .sum();
    }

    /** Runs a program where the files are that it reads, and gives what it prints. */
    private static String runInFolder(String program) throws IOException, InterruptedException {
        Path file = Files.createTempFile("Example", ".java");
        try {
            Files.writeString(file, program);
            Process process = new ProcessBuilder(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED",
                "--class-path", getAbsoluteClassPath(),
                file.toString()).directory(FOLDER.toFile()).redirectErrorStream(true).start();
            String output = new String(process.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
            assertTrue(process.waitFor() == 0, output);
            return output;
        } finally {
            Files.delete(file);
        }
    }

    private static String getAbsoluteClassPath() {
        return Pattern.compile(Pattern.quote(File.pathSeparator))
            .splitAsStream(System.getProperty("java.class.path"))
            .map(path -> Path.of(path).toAbsolutePath().toString())
            .reduce((paths, path) -> paths + File.pathSeparator + path)
            .orElseThrow();
    }
}
