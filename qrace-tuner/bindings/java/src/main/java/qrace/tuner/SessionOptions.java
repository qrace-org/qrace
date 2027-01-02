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

import java.nio.file.Path;
import java.time.Duration;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import qrace.tuner.generated.QraceTunerApi;
import qrace.tuner.generated.QraceTunerSessionConfig;

/**
 * What a session is opened with. What may be left out is given to a copy of the options:
 * {@code new SessionOptions(qubits, deviceConfig, hardwareConfig, clusters).withNodeConfig(nodeConfig)}.
 */
public final class SessionOptions implements Cloneable {
    private final String[] qubits;
    private final DeviceConfig deviceConfig;
    private final HardwareConfig hardwareConfig;
    private final Map<String, String> clusters;
    private NodeConfig nodeConfig;
    private String[] couplers = {};
    private SpiConfig spiConfig;
    private String spiPort;
    private DeviceState start;
    private Path output;
    private long timeout = Duration.ofMinutes(1).toMillis();
    private Map<String, String[]> dependsOn = Map.of();
    private Limits limits;

    /**
     * Leaves out what may be.
     *
     * @param qubits The qubits to tune. The device file numbers them from 0 in this order.
     * @param deviceConfig What is known of the chip.
     * @param hardwareConfig What the clusters are wired to.
     * @param clusters The address of each cluster, by its name in the hardware configuration.
     */
    public SessionOptions(
            List<String> qubits,
            DeviceConfig deviceConfig,
            HardwareConfig hardwareConfig,
            Map<String, String> clusters) {
        this.qubits = Arguments.checkTexts(qubits, "qubits");
        this.deviceConfig = Objects.requireNonNull(deviceConfig, "deviceConfig");
        this.hardwareConfig = Objects.requireNonNull(hardwareConfig, "hardwareConfig");
        Objects.requireNonNull(clusters, "clusters").forEach((name, address) -> {
            Arguments.checkText(name, "the name of a cluster in clusters");
            Arguments.checkText(address, "the address of " + name + " in clusters");
        });
        this.clusters = Map.copyOf(clusters);
    }

    /** The same options with how each node is run, where its defaults do not do. */
    public SessionOptions withNodeConfig(NodeConfig nodeConfig) {
        SessionOptions copy = clone();
        copy.nodeConfig = Objects.requireNonNull(nodeConfig, "nodeConfig");
        return copy;
    }

    /**
     * The same options with couplers to tune.
     *
     * @param couplers The couplers, each of two of the qubits.
     * @param spiConfig The DAC that biases each.
     * @param spiPort The port of the SPI rack: a serial port, or {@code socket://HOST:PORT}.
     */
    public SessionOptions withCouplers(List<String> couplers, SpiConfig spiConfig, String spiPort) {
        SessionOptions copy = clone();
        copy.couplers = Arguments.checkTexts(couplers, "couplers");
        copy.spiConfig = Objects.requireNonNull(spiConfig, "spiConfig");
        copy.spiPort = Arguments.checkText(spiPort, "spiPort");
        return copy;
    }

    /** The same options with what an earlier session found, to start from. */
    public SessionOptions withStart(DeviceState start) {
        SessionOptions copy = clone();
        copy.start = Objects.requireNonNull(start, "start");
        return copy;
    }

    /** The same options with a folder to write what is measured and found to. Nothing is written without one. */
    public SessionOptions withOutput(Path output) {
        SessionOptions copy = clone();
        copy.output = Objects.requireNonNull(output, "output");
        return copy;
    }

    /**
     * The same options with how long a cluster may take to answer, and to run a program beyond how long it plays: a
     * minute if left out.
     */
    public SessionOptions withTimeout(Duration timeout) {
        SessionOptions copy = clone();
        copy.timeout = Arguments.checkTimeout(timeout);
        return copy;
    }

    /** The same options with the nodes that each node named here runs after, in place of its own. */
    public SessionOptions withDependsOn(Map<String, List<String>> dependsOn) {
        Map<String, String[]> checked = new HashMap<>();
        Objects.requireNonNull(dependsOn, "dependsOn").forEach((node, nodes) -> {
            Arguments.checkText(node, "a node of dependsOn");
            checked.put(node, Arguments.checkTexts(nodes, "what " + node + " runs after in dependsOn"));
        });
        SessionOptions copy = clone();
        copy.dependsOn = checked;
        return copy;
    }

    /** The same options with how far the session may go. Nothing is held back without limits. */
    public SessionOptions withLimits(Limits limits) {
        SessionOptions copy = clone();
        copy.limits = Objects.requireNonNull(limits, "limits");
        return copy;
    }

    /** The options as the library takes them. */
    QraceTunerSessionConfig write() {
        QraceTunerSessionConfig config =
            QraceTunerApi.sessionConfigNew(qubits, deviceConfig.getHandle(), hardwareConfig.getHandle());
        clusters.forEach((name, address) -> QraceTunerApi.sessionConfigAddCluster(config, name, address));
        dependsOn.forEach((node, nodes) -> QraceTunerApi.sessionConfigAddDependency(config, node, nodes));
        QraceTunerApi.sessionConfigSetTimeout(config, timeout);
        QraceTunerApi.sessionConfigSetCouplers(config, couplers);
        if (spiConfig != null) {
            QraceTunerApi.sessionConfigSetSpi(config, spiConfig.getHandle(), spiPort);
        }
        if (nodeConfig != null) {
            QraceTunerApi.sessionConfigSetNodeConfig(config, nodeConfig.getHandle());
        }
        if (start != null) {
            QraceTunerApi.sessionConfigSetStart(config, start.getHandle());
        }
        if (output != null) {
            QraceTunerApi.sessionConfigSetOutput(config, output.toString());
        }
        if (limits != null) {
            QraceTunerApi.sessionConfigSetLimits(config, limits.getHandle());
        }
        return config;
    }

    @Override
    protected SessionOptions clone() {
        try {
            return (SessionOptions) super.clone();
        } catch (CloneNotSupportedException error) {
            throw new AssertionError(error);
        }
    }
}
