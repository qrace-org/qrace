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

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Runs programs in a Java of their own. */
public final class Programs {
    private Programs() {
    }

    /**
     * Runs a class with the package, in the folder that has the files of the examples, and gives what it
     * prints.
     *
     * @param classes The folder of the class, if it is none of the tests' own.
     * @param command The name of the class, and its arguments.
     */
    public static String run(Path classes, String... command) throws Exception {
        String classPath = System.getProperty("java.class.path");
        List<String> places = new ArrayList<>(List.of(classes.toAbsolutePath().toString()));
        Arrays.stream(classPath.split(File.pathSeparator))
            .forEach(place -> places.add(Path.of(place).toAbsolutePath().toString()));
        List<String> line = new ArrayList<>(List.of(
            Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED",
            "-classpath", String.join(File.pathSeparator, places)));
        line.addAll(List.of(command));

        Process program = new ProcessBuilder(line)
            .directory(TwoQubits.FOLDER.toFile())
            .redirectErrorStream(true)
            .start();
        String output = new String(program.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        assertEquals(0, program.waitFor(), output);
        return output;
    }
}
