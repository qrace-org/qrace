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
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Objects;

/**
 * How a twin is started: {@code new TwinOptions().withSeed(7)}.
 *
 * @param cluster The name the wiring gives the cluster: {@code cluster} if null.
 * @param port The port the cluster listens on: a free one if 0.
 * @param seed What its noise starts from: the seed of the chip if null.
 * @param modules The module in a slot, where the wiring would have another. Any other slot the wiring names has
 *     the module it needs.
 * @param idn What the cluster answers to {@code *IDN?}: what the library gives by itself if null.
 * @param otherClusters The further clusters the wiring names, each by its name.
 */
public record TwinOptions(
        String cluster,
        int port,
        Long seed,
        Map<Integer, ModuleType> modules,
        String idn,
        Map<String, OtherCluster> otherClusters) {
    private static final int MAX_PORT = 65535;

    /** Leaves every option out. */
    public TwinOptions() {
        this(null, 0, null, Map.of());
    }

    /** The options of a twin of one cluster, which answers {@code *IDN?} as the library gives by itself. */
    public TwinOptions(String cluster, int port, Long seed, Map<Integer, ModuleType> modules) {
        this(cluster, port, seed, modules, null, Map.of());
    }

    /** Checks the names, the ports and the slots, and copies the modules and the clusters. */
    public TwinOptions {
        if (cluster != null) {
            Arguments.checkText(cluster, "cluster");
        }
        checkPort(port);
        modules = copyModules(modules);
        if (idn != null) {
            Arguments.checkText(idn, "idn");
        }
        otherClusters = copyClusters(otherClusters);
    }

    /** The same options with another name of the {@link #cluster}. */
    public TwinOptions withCluster(String cluster) {
        return new TwinOptions(cluster, port, seed, modules, idn, otherClusters);
    }

    /** The same options with another {@link #port}. */
    public TwinOptions withPort(int port) {
        return new TwinOptions(cluster, port, seed, modules, idn, otherClusters);
    }

    /** The same options with another {@link #seed}. */
    public TwinOptions withSeed(long seed) {
        return new TwinOptions(cluster, port, seed, modules, idn, otherClusters);
    }

    /** The same options with other {@link #modules}. */
    public TwinOptions withModules(Map<Integer, ModuleType> modules) {
        return new TwinOptions(cluster, port, seed, modules, idn, otherClusters);
    }

    /** The same options with another {@link #idn}. */
    public TwinOptions withIdn(String idn) {
        return new TwinOptions(cluster, port, seed, modules, idn, otherClusters);
    }

    /** The same options with other {@link #otherClusters}. */
    public TwinOptions withOtherClusters(Map<String, OtherCluster> otherClusters) {
        return new TwinOptions(cluster, port, seed, modules, idn, otherClusters);
    }

    /** A port to listen on, or 0 for a free one. */
    static int checkPort(int port) {
        if (port < 0 || port > MAX_PORT) {
            throw new IllegalArgumentException("a port is a number from 0 to " + MAX_PORT + ", and not " + port);
        }
        return port;
    }

    /** A copy of the modules of a cluster, each in a slot from 0. */
    static Map<Integer, ModuleType> copyModules(Map<Integer, ModuleType> modules) {
        modules.forEach((slot, type) -> Objects.requireNonNull(type, "the module of slot " + slot));
        Map<Integer, ModuleType> copied = Map.copyOf(modules);
        copied.keySet().forEach(slot -> Arguments.checkCount(slot, "a slot"));
        return copied;
    }

    /** A copy of the further clusters, in their order. */
    private static Map<String, OtherCluster> copyClusters(Map<String, OtherCluster> clusters) {
        Map<String, OtherCluster> copied = new LinkedHashMap<>();
        clusters.forEach((name, other) -> {
            Arguments.checkText(name, "the name of a cluster");
            copied.put(name, Objects.requireNonNull(other, "the cluster '" + name + "'"));
        });
        return Collections.unmodifiableMap(copied);
    }
}
