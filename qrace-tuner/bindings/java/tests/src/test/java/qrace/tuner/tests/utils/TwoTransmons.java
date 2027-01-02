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

package qrace.tuner.tests.utils;

import java.io.IOException;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import qrace.control.Chip;
import qrace.control.Twin;
import qrace.control.TwinOptions;
import qrace.control.Wiring;
import qrace.tuner.DeviceConfig;
import qrace.tuner.HardwareConfig;
import qrace.tuner.NodeConfig;
import qrace.tuner.Session;
import qrace.tuner.SessionOptions;
import qrace.tuner.SpiConfig;

/** A test chip on qrace-control's twin, and sessions that tune it. The tests run in the folder of its files. */
public final class TwoTransmons implements AutoCloseable {
    /** A dataset that was recorded on a real chip. */
    public static final Path RECORDED = Path.of("../../data/resonator_spectroscopy/20240904-151511-375");

    private final Twin twin;

    /** Starts the twin. */
    public TwoTransmons() throws IOException {
        try (Chip chip = Chip.fromFile(Path.of("chip.toml")); Wiring wiring = Wiring.fromFile(Path.of("wiring.toml"))) {
            twin = Twin.start(chip, wiring, new TwinOptions().withCluster("cluster0"));
        }
    }

    /** What a session for these qubits is opened with, on a cluster at an address. */
    public static SessionOptions getOptions(String address, String... qubits) throws IOException {
        return new SessionOptions(
            List.of(qubits),
            DeviceConfig.fromFile(Path.of("device_config.toml")),
            HardwareConfig.fromFile(Path.of("hardware.json")),
            Map.of("cluster0", address)).withNodeConfig(NodeConfig.fromFile(Path.of("node_config.toml")));
    }

    /** What a session for one qubit is opened with, on the twin. */
    public SessionOptions getOptions() throws IOException {
        return getOptions(twin.clusterAddress(), "q06");
    }

    /** Opens a session for one qubit. */
    public Session openSession() throws IOException {
        return Session.open(getOptions());
    }

    /** Opens a session for two qubits and their coupler. */
    public Session openCouplerSession() throws IOException {
        return Session.open(getCouplerOptions());
    }

    /** What a session for two qubits and their coupler is opened with, on the twin. */
    public SessionOptions getCouplerOptions() throws IOException {
        return getOptions(twin.clusterAddress(), "q06", "q07").withCouplers(
            List.of("q06_q07"), SpiConfig.fromFile(Path.of("spi_config.toml")), twin.rackAddresses().get("spi"));
    }

    @Override
    public void close() {
        twin.close();
    }
}
