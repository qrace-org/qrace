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

package rfqontrol.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;

import java.io.File;
import java.io.IOException;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.stream.Stream;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;
import rfqontrol.Chip;
import rfqontrol.tests.utils.FirstUse;
import rfqontrol.tests.utils.Programs;
import rfqontrol.tests.utils.Repository;
import rfqontrol.tests.utils.TwoQubits;

/** The libraries in the package: that they are opened, and what is in them. */
class NativeLibraryTests {
    @TestFactory
    Stream<DynamicTest> the_library_is_opened_whichever_class_is_used_first() {
        return FirstUse.CLASSES.stream().map(name -> DynamicTest.dynamicTest(name, () -> {
            assertEquals("", Programs.run(Path.of(""), FirstUse.class.getName(), name));
        }));
    }

    /** Two web applications in one Java each have the package, and a class loader of their own. */
    @Test
    void two_class_loaders_can_open_the_library_at_once() throws Exception {
        String expected;
        try (Chip chip = Chip.fromFile(TwoQubits.FOLDER.resolve("chip.toml"))) {
            expected = chip.toJson();
        }
        try (ExecutorService threads = Executors.newFixedThreadPool(2)) {
            for (int round = 0; round < 10; round++) {
                CyclicBarrier start = new CyclicBarrier(2);
                Future<Object> first = threads.submit(() -> readInNewClassLoader(start));
                Future<Object> second = threads.submit(() -> readInNewClassLoader(start));

                assertEquals(expected, first.get());
                assertEquals(expected, second.get());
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

    /** Reads a chip with a package that a class loader of its own loads, once both threads are here. */
    private static Object readInNewClassLoader(CyclicBarrier start) throws Exception {
        List<URL> places = new ArrayList<>();
        for (String place : System.getProperty("java.class.path").split(File.pathSeparator)) {
            places.add(Path.of(place).toUri().toURL());
        }
        ClassLoader platform = ClassLoader.getPlatformClassLoader();
        try (URLClassLoader loader = new URLClassLoader(places.toArray(new URL[0]), platform)) {
            Class<?> chipClass = loader.loadClass("rfqontrol.Chip");
            Method fromFile = chipClass.getMethod("fromFile", Path.class);
            start.await();
            Object chip = fromFile.invoke(null, TwoQubits.FOLDER.resolve("chip.toml"));
            return chipClass.getMethod("toJson").invoke(chip);
        }
    }
}
