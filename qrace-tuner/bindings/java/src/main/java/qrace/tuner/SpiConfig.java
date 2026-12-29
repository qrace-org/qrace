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
import java.nio.file.Path;
import qrace.tuner.generated.QraceControlFormat;
import qrace.tuner.generated.QraceTunerApi;
import qrace.tuner.generated.QraceTunerSpiConfig;

/** The DAC that biases each coupler, its ramp and its limit: tergite-tuner's {@code spi_config.toml}. */
public final class SpiConfig implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final QraceTunerSpiConfig handle;

    private SpiConfig(QraceTunerSpiConfig handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .toml} or {@code .json}. */
    public static SpiConfig fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new SpiConfig(QraceTunerApi.spiConfigRead(document.text(), document.format()));
    }

    /** Reads the text of a JSON file. */
    public static SpiConfig fromJson(String text) {
        return new SpiConfig(QraceTunerApi.spiConfigRead(Arguments.checkText(text, "text"), QraceControlFormat.JSON));
    }

    /** Reads the text of a TOML file. */
    public static SpiConfig fromToml(String text) {
        return new SpiConfig(QraceTunerApi.spiConfigRead(Arguments.checkText(text, "text"), QraceControlFormat.TOML));
    }

    /** Gives what was read as the text of JSON. */
    public String toJson() {
        return QraceTunerApi.spiConfigToJson(getHandle());
    }

    /** Gives the memory of the SPI configuration back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceTunerSpiConfig getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the SPI configuration is closed");
        }
        return handle;
    }
}
