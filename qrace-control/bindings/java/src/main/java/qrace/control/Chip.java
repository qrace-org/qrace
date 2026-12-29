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

package qrace.control;

import java.io.IOException;
import java.nio.file.Path;
import java.util.Objects;
import qrace.control.QraceTwinLayer.QraceControlFormat;
import qrace.control.QraceTwinLayer.QraceTwinApi;
import qrace.control.QraceTwinLayer.QraceTwinChip;

/** The transmons, resonators and couplers of a chip, for a {@link Twin}. */
public final class Chip implements AutoCloseable {
    static {
        NativeLibrary.TWIN.load();
    }

    private final QraceTwinChip handle;

    private Chip(QraceTwinChip handle) {
        this.handle = handle;
    }

    /** Makes a chip of values, checked as one that is read. */
    public Chip(ChipValues values) {
        this(QraceTwinApi.chipNew(Objects.requireNonNull(values, "values").toLayer()));
    }

    /**
     * Reads a file by the end of its name: {@code .toml}, {@code .json}, {@code .yaml} or
     * {@code .yml}.
     */
    public static Chip fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new Chip(QraceTwinApi.chipRead(document.text(), QraceControlFormat.valueOf(document.format())));
    }

    /** Reads the text of a TOML file. */
    public static Chip fromToml(String text) {
        return new Chip(QraceTwinApi.chipRead(Arguments.checkText(text, "text"), QraceControlFormat.TOML));
    }

    /** Gives what the chip is made of, with what was left out. */
    public ChipValues getValues() {
        return ChipValues.read(QraceTwinApi.chipGetValues(getHandle()));
    }

    /** Gives what was read as the text of JSON. */
    public String toJson() {
        return QraceTwinApi.chipToJson(getHandle());
    }

    /** Gives the memory of the chip back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceTwinChip getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the chip is closed");
        }
        return handle;
    }
}
