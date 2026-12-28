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
import rfqontrol.tuner.generated.RfqTunerNodeConfig;

/** How each node is run where its defaults do not do: tergite-tuner's {@code node_config.toml}. */
public final class NodeConfig implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final RfqTunerNodeConfig handle;

    private NodeConfig(RfqTunerNodeConfig handle) {
        this.handle = handle;
    }

    /** Reads a file by the end of its name: {@code .toml} or {@code .json}. */
    public static NodeConfig fromFile(Path path) throws IOException {
        Document document = Document.readFile(path);
        return new NodeConfig(RfqTunerApi.nodeConfigRead(document.text(), document.format()));
    }

    /** Reads the text of a JSON file. */
    public static NodeConfig fromJson(String text) {
        return new NodeConfig(RfqTunerApi.nodeConfigRead(Arguments.checkText(text, "text"), RfqFormat.JSON));
    }

    /** Reads the text of a TOML file. */
    public static NodeConfig fromToml(String text) {
        return new NodeConfig(RfqTunerApi.nodeConfigRead(Arguments.checkText(text, "text"), RfqFormat.TOML));
    }

    /** Gives what was read as the text of JSON. */
    public String toJson() {
        return RfqTunerApi.nodeConfigToJson(getHandle());
    }

    /** Gives the memory of the node configuration back now. */
    @Override
    public void close() {
        handle.close();
    }

    RfqTunerNodeConfig getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the node configuration is closed");
        }
        return handle;
    }
}
