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

import java.nio.file.Path;

/** Where the files of the repository are. */
public final class Repository {
    /** The top of the repository: Gradle runs the tests in {@code bindings/java}. */
    private static final Path ROOT = Path.of("").toAbsolutePath().getParent().getParent();

    private Repository() {
    }

    /** The path of a file, from its path below the top of the repository. */
    public static Path getPath(String path) {
        return ROOT.resolve(path).normalize();
    }
}
