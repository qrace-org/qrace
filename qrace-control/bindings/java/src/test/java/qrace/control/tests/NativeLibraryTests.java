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
import static org.junit.jupiter.api.Assertions.assertFalse;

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
import java.util.spi.ToolProvider;
import java.util.stream.Stream;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.api.io.TempDir;
import qrace.control.Chip;
import qrace.control.tests.utils.FirstUse;
import qrace.control.tests.utils.Programs;
import qrace.control.tests.utils.Repository;
import qrace.control.tests.utils.TwoQubits;

/** The libraries in the package: that they are opened, and what is in them. */
class NativeLibraryTests {
    @TempDir
    private Path folder;

    @TestFactory
    Stream<DynamicTest> the_library_is_opened_whichever_class_is_used_first() {
        return FirstUse.CLASSES.stream().map(name -> DynamicTest.dynamicTest(name, () -> {
            assertEquals("", Programs.run(Path.of(""), FirstUse.class.getName(), name));
        }));
    }

    /** Two web applications in one Java each have the package, and a class loader of their own. */
    @Test
    void two_class_loaders_can_open_the_library_at_once() throws Exception {
        assertOpenedByTwoClassLoadersAtOnce(getClassPath());
    }

    /** Java shares an open jar among class loaders, and a user has the package as one. */
    @Test
    void two_class_loaders_can_open_the_library_of_a_jar_at_once() throws Exception {
        List<Path> places = new ArrayList<>();
        for (Path place : getClassPath()) {
            places.add(Files.isDirectory(place) ? writeJar(place, places.size() + ".jar") : place);
        }

        assertOpenedByTwoClassLoadersAtOnce(places);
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

    private static void assertOpenedByTwoClassLoadersAtOnce(List<Path> places) throws Exception {
        String expected;
        try (Chip chip = Chip.fromFile(TwoQubits.FOLDER.resolve("chip.toml"))) {
            expected = chip.toJson();
        }
        try (ExecutorService threads = Executors.newFixedThreadPool(2)) {
            for (int round = 0; round < 50; round++) {
                CyclicBarrier start = new CyclicBarrier(2);
                // Without the lock on opening it, this fails on Linux only, and rarely if both begin together.
                Duration delay = Duration.ofNanos(ThreadLocalRandom.current().nextLong(2_000_000));
                Future<Object> first = threads.submit(() -> readInNewClassLoader(places, start, Duration.ZERO));
                Future<Object> second = threads.submit(() -> readInNewClassLoader(places, start, delay));

                assertEquals(expected, first.get());
                assertEquals(expected, second.get());
            }
        }
    }

    private static List<Path> getClassPath() {
        String[] places = System.getProperty("java.class.path").split(File.pathSeparator);
        return Stream.of(places).map(Path::of).toList();
    }

    /** Puts what is in a folder of the class path into a jar. */
    private Path writeJar(Path content, String name) {
        Path jar = folder.resolve(name);
        int status = ToolProvider.findFirst("jar").orElseThrow().run(
            System.out, System.err, "--create", "--file", jar.toString(), "-C", content.toString(), ".");
        assertEquals(0, status);
        return jar;
    }

    /**
     * Reads a chip with a package that a class loader of its own loads from these places, a delay after both
     * threads are here.
     */
    private static Object readInNewClassLoader(List<Path> places, CyclicBarrier start, Duration delay)
        throws Exception {
        List<URL> urls = new ArrayList<>();
        for (Path place : places) {
            urls.add(place.toUri().toURL());
        }
        ClassLoader platform = ClassLoader.getPlatformClassLoader();
        try (URLClassLoader loader = new URLClassLoader(urls.toArray(new URL[0]), platform)) {
            Class<?> chipClass = loader.loadClass("qrace.control.Chip");
            Method fromFile = chipClass.getMethod("fromFile", Path.class);
            // A jar read this way is closed with its class loader, for every class loader that shares it.
            loader.getResourceAsStream("qrace/control/Chip.class").close();
            start.await();
            Thread.sleep(delay);
            Object chip = fromFile.invoke(null, TwoQubits.FOLDER.resolve("chip.toml"));
            return chipClass.getMethod("toJson").invoke(chip);
        }
    }
}
