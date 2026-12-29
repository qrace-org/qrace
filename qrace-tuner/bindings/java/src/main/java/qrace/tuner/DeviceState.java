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
import qrace.tuner.generated.QraceTunerDeviceState;

/**
 * What the nodes found of each qubit and coupler, and which nodes it is calibrated for: tergite-tuner's
 * {@code results.json}.
 */
public final class DeviceState implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final QraceTunerDeviceState handle;

    DeviceState(QraceTunerDeviceState handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .toml} or {@code .json}. */
    public static DeviceState fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new DeviceState(QraceTunerApi.deviceStateRead(document.text(), document.format()));
    }

    /** Reads the text of a JSON file. */
    public static DeviceState fromJson(String text) {
        return new DeviceState(QraceTunerApi.deviceStateRead(Arguments.checkText(text, "text"), QraceControlFormat.JSON));
    }

    /** Reads the text of a TOML file. */
    public static DeviceState fromToml(String text) {
        return new DeviceState(QraceTunerApi.deviceStateRead(Arguments.checkText(text, "text"), QraceControlFormat.TOML));
    }

    /** Gives it as the text of JSON. */
    public String toJson() {
        return QraceTunerApi.deviceStateToJson(getHandle());
    }

    /**
     * Gives it as the text of a calibration seed file, {@code calibration.seed.toml}, which qrace-backend starts from.
     */
    public String toCalibrationSeed() {
        return QraceTunerApi.deviceStateToCalibrationSeed(getHandle());
    }

    /** Gives the memory of the device state back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceTunerDeviceState getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the device state is closed");
        }
        return handle;
    }
}
