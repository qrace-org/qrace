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

import java.lang.ref.Reference;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;
import java.util.function.Consumer;
import rfqontrol.tuner.generated.RfqTunerApi;
import rfqontrol.tuner.generated.RfqTunerRun;
import rfqontrol.tuner.generated.RfqTunerSession;
import rfqontrol.tuner.generated.RfqTunerSessionConfig;
import rfqontrol.tuner.generated.RfqTunerTune;

/**
 * A calibration session: what is known of the chip, and the connections to its instruments, which {@link #close}
 * closes.
 *
 * <p>Its calls return once they are done, which may take hours. Threads may share it: a call waits for the one before
 * it. While a tune runs, any other than {@link #stop} and {@link #close} is refused.
 */
public final class Session implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private static final Consumer<Progress> TELL_NOBODY = progress -> { };

    private final RfqTunerSession handle;

    private Session(RfqTunerSession handle) {
        this.handle = handle;
    }

    /** Connects to each cluster, and to the SPI rack if there are couplers. */
    public static Session open(SessionOptions options) {
        try (RfqTunerSessionConfig config = Objects.requireNonNull(options, "options").write()) {
            return new Session(RfqTunerApi.open(config));
        }
    }

    /** Is {@link #tune(String, Consumer)} with nobody to tell. */
    public List<NodeRun> tune(String target) {
        return tune(target, TELL_NOBODY);
    }

    /**
     * Runs a node and those it depends on, for each qubit or coupler that is not calibrated for them yet.
     *
     * @param target The node.
     * @param onProgress Is told as each node starts and as it ends. What it throws stops the tune, and is thrown on
     *     once the node in hand has run, which a node is as soon as its start is told.
     * @return The run of each node that ran, in order.
     */
    public List<NodeRun> tune(String target, Consumer<Progress> onProgress) {
        Arguments.checkText(target, "target");
        Objects.requireNonNull(onProgress, "onProgress");
        return goThrough(RfqTunerApi.startTune(getHandle(), target), onProgress);
    }

    /** Is {@link #runNodes(List, Consumer)} with nobody to tell. */
    public List<NodeRun> runNodes(List<String> nodes) {
        return runNodes(nodes, TELL_NOBODY);
    }

    /**
     * Runs nodes in the order given, for every qubit or coupler, whatever they depend on. One that fails a node is not
     * run for the nodes after it.
     *
     * @param nodes The nodes.
     * @param onProgress Is told as in {@link #tune(String, Consumer)}.
     * @return The run of each node that ran, in order.
     */
    public List<NodeRun> runNodes(List<String> nodes, Consumer<Progress> onProgress) {
        String[] names = Arguments.checkTexts(nodes, "nodes");
        Objects.requireNonNull(onProgress, "onProgress");
        return goThrough(RfqTunerApi.startNodes(getHandle(), names), onProgress);
    }

    /** Runs one node for every qubit, or every coupler, calibrated or not. */
    public NodeRun runNode(String node) {
        Arguments.checkText(node, "node");
        try (RfqTunerRun run = RfqTunerApi.runNode(getHandle(), node)) {
            return ResultReader.readRun(run);
        }
    }

    /**
     * Asks a tune to stop before its next node, and a node of couplers, of a tune or of {@link #runNode}, before its
     * next current. The call that runs it then throws an exception of the kind {@link ErrorKind#STOPPED}. While nothing
     * runs, it does nothing.
     */
    public void stop() {
        RfqTunerApi.stop(getHandle());
    }

    /** Gives what is known of the chip, which a later session may start from. */
    public DeviceState getDeviceState() {
        return new DeviceState(RfqTunerApi.getDeviceState(getHandle()));
    }

    /**
     * Gives the chip as calibrated, as OpenPulse: a program that includes it as {@code device.inc} runs the calibrated
     * gates through rfqontrol.
     */
    public String getDeviceFile() {
        return RfqTunerApi.getDeviceFile(getHandle());
    }

    /** Closes the connections. A tune is stopped, as by {@link #stop}, and they close as it ends. */
    @Override
    public void close() {
        handle.close();
    }

    private RfqTunerSession getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the session is closed");
        }
        return handle;
    }

    /** Goes through a tune, which is over when this returns or throws, and frees it. */
    private List<NodeRun> goThrough(RfqTunerTune startedTune, Consumer<Progress> onProgress) {
        List<NodeRun> runs = new ArrayList<>();
        try (RfqTunerTune tune = startedTune) {
            try {
                while (RfqTunerApi.tuneAdvance(tune)) {
                    Progress progress = ResultReader.readProgress(tune);
                    if (progress.run() != null) {
                        runs.add(progress.run());
                    }
                    onProgress.accept(progress);
                }
            } finally {
                RfqTunerApi.tuneEnd(tune);
            }
        } finally {
            // Java closes a session that nothing holds any more, which would stop its tune.
            Reference.reachabilityFence(this);
        }
        return Collections.unmodifiableList(runs);
    }
}
