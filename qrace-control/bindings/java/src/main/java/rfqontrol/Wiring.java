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

package rfqontrol;

import java.io.IOException;
import java.nio.file.Path;
import java.util.Objects;
import rfqontrol.RfqontrolTwinLayer.RfqFormat;
import rfqontrol.RfqontrolTwinLayer.RfqTwinApi;
import rfqontrol.RfqontrolTwinLayer.RfqTwinWiring;

/** Which output and input of which instrument drives and reads each part of a chip. */
public final class Wiring implements AutoCloseable {
    static {
        NativeLibrary.TWIN.load();
    }

    private final RfqTwinWiring handle;

    private Wiring(RfqTwinWiring handle) {
        this.handle = handle;
    }

    /** Makes a wiring of values, checked as one that is read. */
    public Wiring(WiringValues values) {
        this(RfqTwinApi.wiringNew(Objects.requireNonNull(values, "values").toLayer()));
    }

    /**
     * Reads a file by the end of its name: {@code .toml}, {@code .json}, {@code .yaml} or
     * {@code .yml}.
     */
    public static Wiring fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new Wiring(RfqTwinApi.wiringRead(document.text(), RfqFormat.valueOf(document.format())));
    }

    /** Reads the text of a TOML file. */
    public static Wiring fromToml(String text) {
        return new Wiring(RfqTwinApi.wiringRead(Arguments.checkText(text, "text"), RfqFormat.TOML));
    }

    /** Gives what the wiring is made of, with what was left out. */
    public WiringValues getValues() {
        return WiringValues.read(RfqTwinApi.wiringGetValues(getHandle()));
    }

    /** Gives what was read as the text of JSON. */
    public String toJson() {
        return RfqTwinApi.wiringToJson(getHandle());
    }

    /** Gives the memory of the wiring back now. */
    @Override
    public void close() {
        handle.close();
    }

    RfqTwinWiring getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the wiring is closed");
        }
        return handle;
    }
}
