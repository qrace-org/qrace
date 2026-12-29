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

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import qrace.control.Cluster;
import qrace.control.ClusterModule;
import qrace.control.Identity;
import qrace.control.Sequence;
import qrace.control.SequencerStatus;

/**
 * Runs a sequence file on one sequencer of a cluster and prints what it acquired.
 *
 * <p>The arguments are ADDRESS SLOT SEQUENCER SEQUENCE. The sequence is such a file as
 * crates/interface/rust/examples/data/sequence.json.
 */
public class RunSequence {
    public static void main(String[] args) throws Exception {
        if (args.length != 4) {
            System.err.println("usage: RunSequence ADDRESS SLOT SEQUENCER SEQUENCE");
            System.exit(1);
        }
        int slot = Integer.parseInt(args[1]);
        int sequencer = Integer.parseInt(args[2]);

        try (var sequence = Sequence.fromFile(Path.of(args[3])); var cluster = Cluster.connect(args[0])) {
            Identity identity = cluster.getIdentity();
            System.out.println("Connected to " + identity.manufacturer() + " " + identity.model()
                + " (firmware " + identity.firmwareVersion() + ")");
            Map<Integer, ClusterModule> modules = cluster.getModules();
            modules.forEach((number, module) -> System.out.println("  slot " + number + ": " + module.model()));

            cluster.uploadSequence(slot, sequencer, sequence);
            cluster.armSequencer(slot, sequencer);
            cluster.startSequencer(slot, sequencer);
            SequencerStatus status = cluster.waitForSequencer(slot, sequencer);
            List<String> flags = new ArrayList<>(status.infoFlags());
            flags.addAll(status.warnFlags());
            flags.addAll(status.errFlags());
            System.out.println("Sequencer " + sequencer + " in slot " + slot + ": " + status.state()
                + " (" + status.status() + "), flags: " + String.join(", ", flags));

            ClusterModule module = modules.get(slot);
            if (module != null && module.model().equals("cluster_qrm")) {
                cluster.getAcquisitions(slot, sequencer).forEach((name, acquired) -> System.out.println(
                    name + ": path 0 " + acquired.integrationPath0() + ", path 1 " + acquired.integrationPath1()));
            }
        }
    }
}
