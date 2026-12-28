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

package alqontrol.tests.utils;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;

/**
 * A stand-in for a server that knows quantum computers, {@code crates/remote/stand-in}, which runs until it is
 * closed.
 */
public final class StandIn implements AutoCloseable {
    /** The private key of {@code lab}, a client that the stand-in knows. */
    public static final Path CLIENT_KEY = Repository.getPath("crates/remote/stand-in/client_key.pem");

    private final Process process;
    private final String url;

    /** Starts one, and waits for it to say where it is. */
    public StandIn() throws IOException {
        process = new ProcessBuilder(
                "cargo", "run", "--quiet", "--release", "--locked", "--package", "alqontrol-stand-in")
            .directory(Repository.getPath("").toFile())
            .redirectError(ProcessBuilder.Redirect.INHERIT)
            .start();
        var output = new BufferedReader(new InputStreamReader(process.getInputStream(), StandardCharsets.UTF_8));
        url = output.readLine();
    }

    public String url() {
        return url;
    }

    @Override
    public void close() throws IOException {
        // It stops when its input ends.
        process.getOutputStream().close();
        process.onExit().join();
    }
}
