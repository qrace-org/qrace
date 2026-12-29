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

import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlClusterInstructions;
import qrace.control.QraceControlLayer.QraceControlFormat;

/** What one cluster does to run a program: its settings, and what each of its sequencers plays. */
public final class ClusterInstructions implements AutoCloseable {
    static {
        NativeLibrary.QRACE_CONTROL.load();
    }

    private final QraceControlClusterInstructions handle;

    ClusterInstructions(QraceControlClusterInstructions handle) {
        this.handle = handle;
    }

    /** Reads what {@link #toJson} gave, as in another process than compiled it. */
    public static ClusterInstructions fromJson(String text) {
        String json = Arguments.checkText(text, "text");
        return new ClusterInstructions(QraceControlApi.clusterInstructionsRead(json, QraceControlFormat.JSON));
    }

    /** Gives the instructions as the text of JSON. */
    public String toJson() {
        return QraceControlApi.clusterInstructionsToJson(getHandle());
    }

    /** Gives the memory of the instructions back now. */
    @Override
    public void close() {
        handle.close();
    }

    QraceControlClusterInstructions getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the instructions are closed");
        }
        return handle;
    }
}
