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

package qrace.tuner;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import qrace.tuner.generated.QraceControlFormat;

/**
 * The text of a file, and the format that the end of its name says it is in.
 *
 * @param text What the file holds.
 * @param format The format.
 */
record Document(String text, QraceControlFormat format) {
    /** What some editors start a file with, and is no part of its text. */
    private static final String BYTE_ORDER_MARK = "\uFEFF";

    /** Reads a file whose name ends in {@code .json}, {@code .toml}, {@code .yaml} or {@code .yml}. */
    static Document readFile(Path path) throws IOException {
        QraceControlFormat format = getFormat(path);
        String text = Arguments.checkText(Files.readString(path), "the text of " + path);
        return new Document(text.startsWith(BYTE_ORDER_MARK) ? text.substring(1) : text, format);
    }

    private static QraceControlFormat getFormat(Path path) {
        String name = path.toString().toLowerCase(Locale.ROOT);
        return switch (name.substring(name.lastIndexOf('.') + 1)) {
            case "json" -> QraceControlFormat.JSON;
            case "toml" -> QraceControlFormat.TOML;
            case "yaml", "yml" -> QraceControlFormat.YAML;
            default -> throw new IllegalArgumentException(path + " does not end in .json, .toml, .yaml or .yml");
        };
    }
}
