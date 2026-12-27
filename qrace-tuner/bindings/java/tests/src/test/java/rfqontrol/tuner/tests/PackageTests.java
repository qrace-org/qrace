// This code is part of rfqontrol-tuner.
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

package rfqontrol.tuner.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.List;
import java.util.jar.JarEntry;
import java.util.jar.JarFile;
import java.util.stream.Stream;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.TestFactory;
import rfqontrol.tuner.Session;

/** The jar: that its library is opened, and what is in it. */
class PackageTests {
    private static final URL JAR = Session.class.getProtectionDomain().getCodeSource().getLocation();

    @TestFactory
    Stream<DynamicTest> the_library_is_opened_whichever_class_is_used_first() {
        return Stream.of("DeviceConfig", "DeviceState", "HardwareConfig", "NodeConfig", "SpiConfig")
            .map(name -> DynamicTest.dynamicTest(name, () -> assertRefusesJsonAsFirstClass(name)));
    }

    @Test
    void nothing_in_the_package_says_in_which_folders_it_was_built() throws Exception {
        String home = System.getProperty("user.home");
        String cargoHome = System.getenv().getOrDefault("CARGO_HOME", home + "/.cargo");
        Path repository = Path.of("../../../../..").toRealPath();
        List<String> folders = List.of(repository + "/", home + "/", cargoHome + "/");

        try (JarFile jar = new JarFile(Path.of(JAR.toURI()).toFile())) {
            for (JarEntry entry : jar.stream().toList()) {
                byte[] bytes = jar.getInputStream(entry).readAllBytes();
                String content = new String(bytes, StandardCharsets.ISO_8859_1);
                for (String folder : folders) {
                    assertFalse(content.contains(folder), () -> entry + " has " + folder + " in it");
                }
            }
        }
    }

    /** A class loader of its own has opened no library yet. */
    private static void assertRefusesJsonAsFirstClass(String name) throws Exception {
        try (var loader = new URLClassLoader(new URL[] {JAR}, ClassLoader.getPlatformClassLoader())) {
            Method fromJson = loader.loadClass("rfqontrol.tuner." + name).getMethod("fromJson", String.class);

            var error = assertThrows(InvocationTargetException.class, () -> fromJson.invoke(null, "?"));

            assertEquals("RfqontrolTunerException", error.getCause().getClass().getSimpleName());
        }
    }
}
