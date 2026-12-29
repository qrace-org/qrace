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

import java.util.Collections;
import java.util.Map;
import java.util.TreeMap;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlCompiledInstructions;

/** A program as instructions, for every cluster it runs on. */
public final class CompiledInstructions implements AutoCloseable {
    private final Map<String, ClusterInstructions> clusters;
    private final Map<String, Double> generic;

    CompiledInstructions(QraceControlCompiledInstructions compiled) {
        clusters = Collections.unmodifiableMap(readClusters(compiled));
        generic = Collections.unmodifiableMap(readGeneric(compiled));
    }

    /** The instructions of each cluster, by its name in the hardware configuration. */
    public Map<String, ClusterInstructions> clusters() {
        return clusters;
    }

    /**
     * What to set the local oscillators outside the clusters to, by name: {@code lo0.frequency}, in hertz,
     * or {@code lo0.power}.
     */
    public Map<String, Double> generic() {
        return generic;
    }

    /** Gives the memory of the instructions of every cluster back now. */
    @Override
    public void close() {
        clusters.values().forEach(ClusterInstructions::close);
    }

    private static Map<String, ClusterInstructions> readClusters(QraceControlCompiledInstructions compiled) {
        Map<String, ClusterInstructions> clusters = new TreeMap<>();
        long count = QraceControlApi.compiledInstructionsGetNameCount(compiled);
        for (long index = 0; index < count; index++) {
            String name = QraceControlApi.compiledInstructionsGetName(compiled, index);
            clusters.put(name, new ClusterInstructions(QraceControlApi.compiledInstructionsGetCluster(compiled, name)));
        }
        return clusters;
    }

    private static Map<String, Double> readGeneric(QraceControlCompiledInstructions compiled) {
        Map<String, Double> settings = new TreeMap<>();
        long count = QraceControlApi.compiledInstructionsGetGenericCount(compiled);
        for (long index = 0; index < count; index++) {
            QraceControlApi.CompiledInstructionsGetGenericResult setting =
                QraceControlApi.compiledInstructionsGetGeneric(compiled, index);
            settings.put(setting.name(), setting.value());
        }
        return settings;
    }
}
