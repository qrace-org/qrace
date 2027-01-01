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

import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

/** The emulator of qrace-control, run as a program of its own, which {@code scripts/build-emulator.sh} builds. */
public final class Emulator implements AutoCloseable {
    private static final Path PROGRAM = findProgram();
    private static final int START_SECONDS = 30;

    private final Process process;
    private final String address;

    private Emulator(Process process, String address) {
        this.process = process;
        this.address = address;
    }

    /** Starts an emulator of {@code qblox} or {@code spirack}, which runs until it is closed. */
    public static Emulator start(String... arguments) throws IOException {
        List<String> command = new ArrayList<>(List.of(PROGRAM.toString()));
        command.addAll(List.of(arguments));
        Process process = new ProcessBuilder(command).redirectError(ProcessBuilder.Redirect.INHERIT).start();
        try {
            String line = CompletableFuture.supplyAsync(() -> readLine(process)).get(START_SECONDS, TimeUnit.SECONDS);
            return new Emulator(process, line.substring(line.lastIndexOf(' ') + 1));
        } catch (ExecutionException | InterruptedException | TimeoutException failure) {
            process.destroyForcibly();
            throw new IOException("the emulator said no address in " + START_SECONDS + " seconds", failure);
        }
    }

    /** Starts a cluster with the modules given, each as {@code slot=type}. */
    public static Emulator startCluster(String... modules) throws IOException {
        List<String> arguments = new ArrayList<>(List.of("qblox", "--port", "0"));
        for (String module : modules) {
            arguments.addAll(List.of("--module", module));
        }
        return start(arguments.toArray(String[]::new));
    }

    /** Where it listens: the address of a cluster, or the port of a rack. */
    public String address() {
        return address;
    }

    /** Stops the emulator. */
    @Override
    public void close() {
        process.destroyForcibly();
    }

    /** The file of an example of the Rust library, by name. */
    public static Path getDataPath(String name) {
        return Repository.getPath("crates/interface/rust/examples/data").resolve(name);
    }

    /** The first line a program prints. */
    private static String readLine(Process process) {
        try {
            return Objects.requireNonNull(process.inputReader().readLine(), "the emulator said nothing");
        } catch (IOException failure) {
            throw new UncheckedIOException(failure);
        }
    }

    private static Path findProgram() {
        String given = System.getenv("QRACE_INSTRUMENTS_EMULATOR");
        if (given != null) {
            return Path.of(given);
        }
        String target = System.getenv("CARGO_TARGET_DIR");
        Path folder = target == null ? Repository.getPath("target") : Path.of(target);
        return folder.resolve("release").resolve("qrace-instruments-emulator");
    }
}
