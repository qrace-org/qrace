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
 */
public record TwinOptions(String cluster, int port, Long seed, Map<Integer, ModuleType> modules) {
    private static final int MAX_PORT = 65535;

    /** Leaves every option out. */
    public TwinOptions() {
        this(null, 0, null, Map.of());
    }

    /** Checks the name, the port and the slots, and copies the modules. */
    public TwinOptions {
        if (cluster != null) {
            Arguments.checkText(cluster, "cluster");
        }
        if (port < 0 || port > MAX_PORT) {
            throw new IllegalArgumentException("a port is a number from 0 to " + MAX_PORT + ", and not " + port);
        }
        modules.forEach((slot, type) -> Objects.requireNonNull(type, "the module of slot " + slot));
        modules = Map.copyOf(modules);
        modules.keySet().forEach(slot -> Arguments.checkCount(slot, "a slot"));
    }

    /** The same options with another name of the {@link #cluster}. */
    public TwinOptions withCluster(String cluster) {
        return new TwinOptions(cluster, port, seed, modules);
    }

    /** The same options with another {@link #port}. */
    public TwinOptions withPort(int port) {
        return new TwinOptions(cluster, port, seed, modules);
    }

    /** The same options with another {@link #seed}. */
    public TwinOptions withSeed(long seed) {
        return new TwinOptions(cluster, port, seed, modules);
    }

    /** The same options with other {@link #modules}. */
    public TwinOptions withModules(Map<Integer, ModuleType> modules) {
        return new TwinOptions(cluster, port, seed, modules);
    }
}
