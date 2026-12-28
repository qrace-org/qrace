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
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqDeviceConfig;
import rfqontrol.RfqontrolLayer.RfqFormat;

/** How each gate is played on each qubit of a chip: a device configuration of qblox-scheduler. */
public final class DeviceConfig implements AutoCloseable {
    static {
        NativeLibrary.RFQONTROL.load();
    }

    private final RfqDeviceConfig handle;

    private DeviceConfig(RfqDeviceConfig handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .json}, {@code .yaml} or {@code .yml}. */
    public static DeviceConfig fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new DeviceConfig(RfqApi.deviceConfigRead(document.text(), RfqFormat.valueOf(document.format())));
    }

    /** Reads the text of a JSON file. */
    public static DeviceConfig fromJson(String text) {
        return new DeviceConfig(RfqApi.deviceConfigRead(Arguments.checkText(text, "text"), RfqFormat.JSON));
    }

    /** Reads the text of a YAML file. */
    public static DeviceConfig fromYaml(String text) {
        return new DeviceConfig(RfqApi.deviceConfigRead(Arguments.checkText(text, "text"), RfqFormat.YAML));
    }

    /** Gives what was read as the text of JSON. */
    public String toJson() {
        return RfqApi.deviceConfigToJson(getHandle());
    }

    /** Gives the memory of the device configuration back now. */
    @Override
    public void close() {
        handle.close();
    }

    RfqDeviceConfig getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the device configuration is closed");
        }
        return handle;
    }
}
