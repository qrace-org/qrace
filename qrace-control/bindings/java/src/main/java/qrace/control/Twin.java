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
import java.util.Objects;
import java.util.TreeMap;
import qrace.control.QraceTwinLayer.QraceControlTwin;
import qrace.control.QraceTwinLayer.QraceTwinAddresses;
import qrace.control.QraceTwinLayer.QraceTwinApi;
import qrace.control.QraceTwinLayer.QraceTwinCluster;
import qrace.control.QraceTwinLayer.QraceTwinClusterAddress;
import qrace.control.QraceTwinLayer.QraceTwinModule;
import qrace.control.QraceTwinLayer.QraceTwinModuleType;
import qrace.control.QraceTwinLayer.QraceTwinOptions;
import qrace.control.QraceTwinLayer.QraceTwinRack;

/**
 * A digital twin of the instruments, the wiring and the chip, to run programs on without hardware. Its instruments are
 * connected to as real ones are. {@link #close} stops it, and so does Java once nothing holds it any more:
 * keep it for as long as clusters connect to it.
 */
public final class Twin implements AutoCloseable {
    private final QraceControlTwin handle;
    private final String clusterAddress;
    private final Map<String, String> otherClusterAddresses;
    private final Map<String, String> rackAddresses;

    private Twin(QraceControlTwin handle) {
        this.handle = handle;
        QraceTwinAddresses addresses = QraceTwinApi.getAddresses(handle);
        clusterAddress = addresses.cluster();
        Map<String, String> others = new TreeMap<>();
        for (QraceTwinClusterAddress other : addresses.otherClusters()) {
            others.put(other.name(), other.address());
        }
        otherClusterAddresses = Collections.unmodifiableMap(others);
        Map<String, String> racks = new TreeMap<>();
        for (QraceTwinRack rack : addresses.racks()) {
            racks.put(rack.name(), rack.address());
        }
        rackAddresses = Collections.unmodifiableMap(racks);
    }

    /** Starts the chip and the instruments that the wiring names. */
    public static Twin start(Chip chip, Wiring wiring) {
        return start(chip, wiring, new TwinOptions());
    }

    /** Starts the chip and the instruments that the wiring names, with options of its own. */
    public static Twin start(Chip chip, Wiring wiring, TwinOptions options) {
        Objects.requireNonNull(chip, "chip");
        Objects.requireNonNull(wiring, "wiring");
        Objects.requireNonNull(options, "options");
        return new Twin(QraceTwinApi.start(chip.getHandle(), wiring.getHandle(), toLayer(options)));
    }

    /** Where the cluster listens, for {@link Cluster#connect(String)}. */
    public String clusterAddress() {
        return clusterAddress;
    }

    /** Where each further cluster listens, by its name. */
    public Map<String, String> otherClusterAddresses() {
        return otherClusterAddresses;
    }

    /** Where each SPI rack listens, by its name, for {@link SpiRack#connect(String)}. */
    public Map<String, String> rackAddresses() {
        return rackAddresses;
    }

    /** Stops the twin: its instruments take no more connections. */
    @Override
    public void close() {
        handle.close();
    }

    /** The options as the generated layer takes them. */
    private static QraceTwinOptions toLayer(TwinOptions options) {
        QraceTwinCluster[] others = options.otherClusters().entrySet().stream()
            .map(other -> new QraceTwinCluster(
                other.getKey(), other.getValue().port(), toLayer(other.getValue().modules())))
            .toArray(QraceTwinCluster[]::new);
        return new QraceTwinOptions(
            options.cluster(), options.port(), options.seed(), toLayer(options.modules()), options.idn(),
            others);
    }

    private static QraceTwinModule[] toLayer(Map<Integer, ModuleType> modules) {
        return modules.entrySet().stream()
            .map(module -> new QraceTwinModule(module.getKey(), QraceTwinModuleType.valueOf(module.getValue().name())))
            .toArray(QraceTwinModule[]::new);
    }
}
