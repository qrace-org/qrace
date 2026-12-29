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

import java.util.Map;

/**
 * How a further cluster of a twin of several is started, besides the one {@link TwinOptions#cluster} names.
 *
 * @param port The port it listens on: a free one if 0.
 * @param modules The module in a slot, where the wiring would have another.
 */
public record OtherCluster(int port, Map<Integer, ModuleType> modules) {
    /** A cluster on a free port, with the modules the wiring needs. */
    public OtherCluster() {
        this(0, Map.of());
    }

    /** Checks the port and the slots, and copies the modules. */
    public OtherCluster {
        TwinOptions.checkPort(port);
        modules = TwinOptions.copyModules(modules);
    }
}
