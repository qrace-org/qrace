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

package rfqontrol.tuner;

import java.io.IOException;
import java.nio.file.Path;
import rfqontrol.tuner.generated.RfqFormat;
import rfqontrol.tuner.generated.RfqTunerApi;
import rfqontrol.tuner.generated.RfqTunerDeviceConfig;

/** What is known of the chip before it is tuned: tergite-tuner's {@code device_config.toml}. */
public final class DeviceConfig implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final RfqTunerDeviceConfig handle;

    private DeviceConfig(RfqTunerDeviceConfig handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .toml} or {@code .json}. */
    public static DeviceConfig fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new DeviceConfig(RfqTunerApi.deviceConfigRead(document.text(), document.format()));
    }

    /** Reads the text of a JSON file. */
    public static DeviceConfig fromJson(String text) {
        return new DeviceConfig(RfqTunerApi.deviceConfigRead(Arguments.checkText(text, "text"), RfqFormat.JSON));
    }

    /** Reads the text of a TOML file. */
    public static DeviceConfig fromToml(String text) {
        return new DeviceConfig(RfqTunerApi.deviceConfigRead(Arguments.checkText(text, "text"), RfqFormat.TOML));
    }

    /** Gives what was read as the text of JSON. */
    public String toJson() {
        return RfqTunerApi.deviceConfigToJson(getHandle());
    }

    /** Gives the memory of the device configuration back now. */
    @Override
    public void close() {
        handle.close();
    }

    RfqTunerDeviceConfig getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the device configuration is closed");
        }
        return handle;
    }
}
