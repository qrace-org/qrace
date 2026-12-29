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
import qrace.tuner.generated.QraceTunerHardwareConfig;

/** The modules of each cluster, and what they are wired to: a hardware configuration of qblox-scheduler. */
public final class HardwareConfig implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final QraceTunerHardwareConfig handle;

    private HardwareConfig(QraceTunerHardwareConfig handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .json}, {@code .yaml} or {@code .yml}. */
    public static HardwareConfig fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new HardwareConfig(QraceTunerApi.hardwareConfigRead(document.text(), document.format()));
    }

    /** Reads the text of a JSON file. */
    public static HardwareConfig fromJson(String text) {
        return new HardwareConfig(QraceTunerApi.hardwareConfigRead(Arguments.checkText(text, "text"), QraceControlFormat.JSON));
    }

    /** Reads the text of a YAML file. */
    public static HardwareConfig fromYaml(String text) {
        return new HardwareConfig(QraceTunerApi.hardwareConfigRead(Arguments.checkText(text, "text"), QraceControlFormat.YAML));
    }

    /** Gives what was read as the text of JSON. */
    public String toJson() {
        return QraceTunerApi.hardwareConfigToJson(getHandle());
    }

    /** Gives the memory of the hardware configuration back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceTunerHardwareConfig getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the hardware configuration is closed");
        }
        return handle;
    }
}
