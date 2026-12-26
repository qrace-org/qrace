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

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.StringWriter;
import java.io.UncheckedIOException;
import java.net.URI;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import javax.tools.JavaCompiler;
import javax.tools.JavaFileObject;
import javax.tools.SimpleJavaFileObject;
import javax.tools.ToolProvider;
import org.junit.jupiter.api.DynamicTest;
import org.junit.jupiter.api.TestFactory;
import org.junit.jupiter.api.io.TempDir;
import rfqontrol.tests.utils.Programs;
import rfqontrol.tests.utils.Repository;

/** The examples of the docs, each of which runs as it is written, in the folder that has the files it reads. */
class ExamplesTests {
    private static final List<String> PAGES = List.of(
        "docs/src/reference/java.md",
        "bindings/java/README.md");
    private static final Pattern EXAMPLE =
        Pattern.compile("^```java\n(.*?)^```$", Pattern.MULTILINE | Pattern.DOTALL);
    private static final Pattern CLASS_NAME = Pattern.compile("^public class (\\w+)", Pattern.MULTILINE);

    /** The program that an example without a class is the body of, as the docs say. */
    private static final String PROGRAM = """
        import rfqontrol.*;
        import java.nio.file.*;
        import java.time.*;
        import java.util.*;

        public class Example {
            public static void main(String[] args) throws Exception {
        %s
            }
        }
        """;

    /** Where the compiled examples go. */
    @TempDir
    private Path folder;

    @TestFactory
    Stream<DynamicTest> an_example_runs_and_prints_something() {
        return PAGES.stream().flatMap(page -> {
            String text = readPage(page);
            List<DynamicTest> tests = EXAMPLE.matcher(text).results().map(block -> {
                long line = text.substring(0, block.start()).lines().count() + 1;
                return DynamicTest.dynamicTest(page + ":" + line, () -> assertRuns(block.group(1)));
            }).toList();
            assertFalse(tests.isEmpty(), page + " has no example in Java");
            return tests.stream();
        });
    }

    private void assertRuns(String example) throws Exception {
        String program = CLASS_NAME.matcher(example).find() ? example : PROGRAM.formatted(example);
        Matcher className = CLASS_NAME.matcher(program);
        assertTrue(className.find(), program);
        Path classes = Files.createTempDirectory(folder, "example");

        compile(className.group(1), program, classes);

        assertFalse(Programs.run(classes, className.group(1)).isBlank(), "the example prints nothing");
    }

    private static String readPage(String page) {
        try {
            return Files.readString(Repository.getPath(page));
        } catch (IOException error) {
            throw new UncheckedIOException(error);
        }
    }

    /** Compiles a program with every warning an error. */
    private static void compile(String className, String program, Path classes) {
        JavaCompiler compiler = ToolProvider.getSystemJavaCompiler();
        JavaFileObject source = new SimpleJavaFileObject(
            URI.create("string:///" + className + ".java"),
            JavaFileObject.Kind.SOURCE) {
            @Override
            public CharSequence getCharContent(boolean ignoreEncodingErrors) {
                return program;
            }
        };
        List<String> options = List.of(
            "-Xlint:all", "-Werror", "-proc:none", "-d", classes.toString(),
            "-classpath", System.getProperty("java.class.path"));
        StringWriter messages = new StringWriter();
        boolean isCompiled = compiler.getTask(messages, null, null, options, null, List.of(source)).call();
        assertTrue(isCompiled, () -> messages + "\n" + program);
    }
}
