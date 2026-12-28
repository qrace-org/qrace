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

import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import rfqontrol.Chip;
import rfqontrol.Twin;
import rfqontrol.TwinOptions;
import rfqontrol.Wiring;
import rfqontrol.tuner.DeviceConfig;
import rfqontrol.tuner.HardwareConfig;
import rfqontrol.tuner.NodeConfig;
import rfqontrol.tuner.NodeRun;
import rfqontrol.tuner.Session;
import rfqontrol.tuner.SessionOptions;

/**
 * Tunes a qubit of a chip on rfqontrol's twin, and prints what each node found. It is run in the folder of a test chip,
 * crates/tuner/tests/chips/two_transmons.
 */
public class TuneQubit {
    public static void main(String[] args) throws Exception {
        try (var chip = Chip.fromFile(Path.of("chip.toml"));
                var wiring = Wiring.fromFile(Path.of("wiring.toml"));
                var twin = Twin.start(chip, wiring, new TwinOptions().withCluster("cluster0"));
                var session = openSession(twin.clusterAddress())) {
            session.tune("rabi_oscillations", progress -> {
                if (progress.run() != null) {
                    printRun(progress.run());
                }
            });
            System.out.println(session.getDeviceFile());
        }
    }

    private static Session openSession(String address) throws Exception {
        try (var deviceConfig = DeviceConfig.fromFile(Path.of("device_config.toml"));
                var nodeConfig = NodeConfig.fromFile(Path.of("node_config.toml"));
                var hardwareConfig = HardwareConfig.fromFile(Path.of("hardware.json"))) {
            var clusters = Map.of("cluster0", address);
            var options = new SessionOptions(List.of("q06"), deviceConfig, hardwareConfig, clusters);
            return Session.open(options.withNodeConfig(nodeConfig));
        }
    }

    /** Prints what a node found of each qubit, or why it is not calibrated. */
    private static void printRun(NodeRun run) {
        run.fits().values().forEach(fits -> fits.forEach(
            (name, fit) -> System.out.println(run.node() + ": " + name + " = " + fit.value())));
        run.failures().forEach(
            (qubit, error) -> System.out.println(run.node() + " failed for " + qubit + ": " + error.getMessage()));
    }
}
