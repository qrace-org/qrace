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

package qrace.control.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Set;
import org.junit.jupiter.api.Test;
import qrace.control.Chip;
import qrace.control.ClusterInstructions;
import qrace.control.CompileOptions;
import qrace.control.CompiledInstructions;
import qrace.control.DeviceConfig;
import qrace.control.ErrorKind;
import qrace.control.HardwareConfig;
import qrace.control.ControlException;
import qrace.control.tests.utils.TwoQubits;

class CompilerTests {
    @Test
    void a_program_is_compiled_for_each_cluster_it_runs_on() throws IOException {
        try (var compiled = TwoQubits.compile(TwoQubits.ONE, new CompileOptions().withRepetitions(10))) {
            assertEquals(Set.of("cluster"), compiled.clusters().keySet());
            assertEquals(Map.of(), compiled.generic());
        }
    }

    @Test
    void a_document_is_read_the_same_from_a_file_and_from_a_text() throws IOException {
        try (var device = DeviceConfig.fromFile(TwoQubits.FOLDER.resolve("device.json"));
                var sameDevice = DeviceConfig.fromJson(device.toJson());
                var hardware = HardwareConfig.fromFile(TwoQubits.FOLDER.resolve("hardware.json"));
                var sameHardware = HardwareConfig.fromYaml(hardware.toJson())) {
            assertEquals(device.toJson(), sameDevice.toJson());
            assertEquals(hardware.toJson(), sameHardware.toJson());
        }
        assertThrows(IllegalArgumentException.class, () -> DeviceConfig.fromFile(Path.of("device.txt")));
    }

    @Test
    void a_file_with_a_zero_character_is_refused_and_not_read_up_to_it() throws IOException {
        Path file = Files.createTempFile("chip", ".toml");
        try {
            Files.writeString(file, Files.readString(TwoQubits.FOLDER.resolve("chip.toml")) + "\n\0garbage");
            assertThrows(IllegalArgumentException.class, () -> Chip.fromFile(file));
        } finally {
            Files.delete(file);
        }
    }

    @Test
    void a_file_with_a_byte_order_mark_is_read_without_it() throws IOException {
        Path file = Files.createTempFile("device", ".json");
        try {
            Files.writeString(file, "\uFEFF" + Files.readString(TwoQubits.FOLDER.resolve("device.json")));
            DeviceConfig.fromFile(file).close();
        } finally {
            Files.delete(file);
        }
    }

    @Test
    void instructions_are_read_back_from_the_json_they_are_written_as() throws IOException {
        try (var compiled = TwoQubits.compile(TwoQubits.ONE)) {
            String json = compiled.clusters().get("cluster").toJson();
            try (var read = ClusterInstructions.fromJson(json)) {
                assertEquals(json, read.toJson());
            }
        }
    }

    @Test
    void an_input_is_a_number_a_truth_value_or_an_array() throws IOException {
        String expected = compileWithInput("int value", "value * 100ns", 3);

        assertEquals(expected, compileWithInput("int value", "value * 100ns", 3L));
        assertEquals(expected, compileWithInput("float value", "value * 100ns", 3.0));
        assertEquals(expected, compileWithInput("float value", "value * 100ns", 3));
        assertEquals(expected, compileWithInput("duration value", "value", 3e-7));
        assertEquals(expected, compileWithInput("bool value", "(1 + 2 * int(value)) * 100ns", true));
        String sum = "(value[0] + value[1]) * 100ns";
        assertEquals(expected, compileWithInput("array[int, 2] value", sum, new int[] {1, 2}));
        assertEquals(expected, compileWithInput("array[int, 2] value", sum, new Long[] {1L, 2L}));
        assertEquals(expected, compileWithInput(
            "array[float, 2, 2] value", "(value[0, 1] + value[1, 0]) * 100ns", new double[][] {{7, 1}, {2, 7}}));
    }

    @Test
    void an_array_that_is_no_input_is_refused_by_its_name() {
        Object[] values = {
            new int[0], new int[][] {{1, 2}, {3}}, new Object[] {1, new int[] {1}}, new Object[] {new int[] {1}, 1},
            new Object[] {1, 2.0}, new Object[] {1, null}, new Integer[] {null}, new String[] {"1"}, "1", 1.0f,
        };
        for (Object value : values) {
            var error = assertThrows(
                IllegalArgumentException.class, () -> compileWithInput("array[int, 2] value", "100ns", value));
            assertTrue(error.getMessage().startsWith("the input value "), error.getMessage());
        }
    }

    @Test
    void an_included_file_is_given_as_its_text() throws IOException {
        String gate = "include \"stdgates.inc\"; gate flip a { x a; }";

        String included = compile(
            "include \"mine.inc\"; qubit q; flip q; bit c = measure q;",
            new CompileOptions().withInclude("mine.inc", gate));

        assertEquals(
            compile("include \"stdgates.inc\"; qubit q; x q; bit c = measure q;", new CompileOptions()), included);
    }

    @Test
    void dt_is_as_long_as_it_is_told_to_be() throws IOException {
        String inDt = compile("qubit q; delay[100dt] q; bit c = measure q;", new CompileOptions().withTimeStep(4e-9));

        assertEquals(compile("qubit q; delay[400ns] q; bit c = measure q;", new CompileOptions()), inDt);
    }

    @Test
    void a_mistake_in_a_program_is_an_exception_with_where_it_is() {
        var error = assertThrows(ControlException.class, () -> TwoQubits.compile("qubit q;\n\n  ¤"));

        assertEquals(ErrorKind.INVALID_INPUT, error.getKind());
        assertEquals(3, error.getLine());
        assertEquals(3, error.getColumn());
    }

    @Test
    void what_cannot_be_used_is_refused() {
        CompileOptions options = new CompileOptions();
        var tooMany = assertThrows(
            ControlException.class, () -> TwoQubits.compile(TwoQubits.ONE, options.withMaxOperations(1)));
        assertEquals(ErrorKind.UNSUPPORTED, tooMany.getKind());
        assertThrows(IllegalArgumentException.class, () -> options.withRepetitions(-1));
        assertThrows(IllegalArgumentException.class, () -> options.withMaxOperations(-1));
        assertThrows(IllegalArgumentException.class, () -> options.withInput("a\0", 1));
        assertThrows(IllegalArgumentException.class, () -> options.withInclude("a", "\0"));
        assertThrows(NullPointerException.class, () -> options.withInput("a", null));
        assertThrows(IllegalArgumentException.class, () -> TwoQubits.compile("qubit q;\0"));
        assertThrows(NullPointerException.class, () -> TwoQubits.compile(null));
    }

    private static String compile(String program, CompileOptions options) throws IOException {
        try (CompiledInstructions compiled = TwoQubits.compile(program, options)) {
            return compiled.clusters().get("cluster").toJson();
        }
    }

    /** Compiles a program that declares one input and waits for as long as it says. */
    private static String compileWithInput(String declaration, String delay, Object value) throws IOException {
        return compile(
            "input %s; qubit q; delay[%s] q; bit c = measure q;".formatted(declaration, delay),
            new CompileOptions().withInput("value", value));
    }
}
