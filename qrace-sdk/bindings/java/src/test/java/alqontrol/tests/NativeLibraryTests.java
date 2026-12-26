// This code is part of alqontrol.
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

package alqontrol.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;

import alqontrol.Qasm;
import alqontrol.tests.utils.FirstUse;
import alqontrol.tests.utils.Repository;
import java.io.File;
import java.io.IOException;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.ThreadLocalRandom;
import java.util.stream.Stream;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;

/** The library in the package: that it is opened, and what is in it. */
class NativeLibraryTests {
    @TestFactory
    Stream<DynamicTest> the_library_is_opened_whichever_class_is_used_first() {
        return FirstUse.CLASSES.stream().map(name -> DynamicTest.dynamicTest(name, () -> {
            Process program = new ProcessBuilder(
                Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                "--enable-native-access=ALL-UNNAMED",
                "-classpath", System.getProperty("java.class.path"),
                FirstUse.class.getName(), name)
                .redirectErrorStream(true)
                .start();

            String output = new String(program.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
            assertEquals(0, program.waitFor(), output);
            assertEquals("", output);
        }));
    }

    /** Two web applications in one Java each have the package, and a class loader of their own. */
    @Test
    void two_class_loaders_can_open_the_library_at_once() throws Exception {
        try (ExecutorService threads = Executors.newFixedThreadPool(2)) {
            for (int round = 0; round < 50; round++) {
                CyclicBarrier start = new CyclicBarrier(2);
                // Without the lock on opening it, this fails on Linux only, and rarely if both begin together.
                Duration delay = Duration.ofNanos(ThreadLocalRandom.current().nextLong(2_000_000));
                Future<Object> first = threads.submit(() -> formatInNewClassLoader(start, Duration.ZERO));
                Future<Object> second = threads.submit(() -> formatInNewClassLoader(start, delay));

                assertEquals(Qasm.format("qubit q;"), first.get());
                assertEquals(Qasm.format("qubit q;"), second.get());
            }
        }
    }

    @Test
    void the_library_does_not_say_in_which_folders_it_was_built() throws IOException {
        String home = System.getProperty("user.home");
        String cargoHome = System.getenv().getOrDefault("CARGO_HOME", home + "/.cargo");
        List<String> folders = List.of(Repository.getPath("") + "/", home + "/", cargoHome + "/");
        try (Stream<Path> files = Files.walk(Repository.getPath("bindings/java/native"))) {
            for (Path file : files.filter(Files::isRegularFile).toList()) {
                String content = Files.readString(file, StandardCharsets.ISO_8859_1);
                for (String folder : folders) {
                    assertFalse(content.contains(folder), () -> file + " has " + folder + " in it");
                }
            }
        }
    }

    /**
     * Formats a program with a package that a class loader of its own loads, a delay after both threads are
     * here.
     */
    private static Object formatInNewClassLoader(CyclicBarrier start, Duration delay) throws Exception {
        List<URL> places = new ArrayList<>();
        for (String place : System.getProperty("java.class.path").split(File.pathSeparator)) {
            places.add(Path.of(place).toUri().toURL());
        }
        ClassLoader platform = ClassLoader.getPlatformClassLoader();
        try (URLClassLoader loader = new URLClassLoader(places.toArray(new URL[0]), platform)) {
            Method format = loader.loadClass("alqontrol.Qasm").getMethod("format", String.class);
            start.await();
            Thread.sleep(delay);
            return format.invoke(null, "qubit q;");
        }
    }
}
