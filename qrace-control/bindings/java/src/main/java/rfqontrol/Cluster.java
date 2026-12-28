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

import java.time.Duration;
import java.util.Collections;
import java.util.Map;
import java.util.Objects;
import java.util.TreeMap;
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqClusterInstructions;
import rfqontrol.RfqontrolLayer.RfqIdentity;
import rfqontrol.RfqontrolLayer.RfqModule;
import rfqontrol.RfqontrolLayer.RfqQbloxCluster;
import rfqontrol.RfqontrolLayer.RfqResults;

/**
 * A connection to a Qblox cluster, which {@link #close} closes.
 *
 * <p>Every call waits for the cluster: a program that has other work to do meanwhile makes it on another
 * thread. A call from another thread waits for the one before it, a {@link #run(ClusterInstructions)} as a
 * whole; only {@link #close} does not wait.
 */
public final class Cluster implements AutoCloseable {
    static {
        NativeLibrary.RFQONTROL.load();
    }

    private final RfqQbloxCluster handle;

    private Cluster(RfqQbloxCluster handle) {
        this.handle = handle;
    }

    /**
     * Connects to the cluster at an address, {@code 192.168.0.2}, or with a port, {@code localhost:5025}. The
     * connection may take 10 seconds, and so may each answer after it.
     */
    public static Cluster connect(String address) {
        return connect(address, null);
    }

    /** Connects to the cluster at an address, with another time to wait than 10 seconds. */
    public static Cluster connect(String address, Duration timeout) {
        Arguments.checkText(address, "address");
        return new Cluster(RfqApi.qbloxConnect(address, Arguments.checkTimeout(timeout)));
    }

    /** Asks the cluster what it is. */
    public synchronized Identity getIdentity() {
        RfqIdentity identity = RfqApi.qbloxGetIdentity(getHandle());
        return new Identity(
            identity.manufacturer(), identity.model(), identity.serial(), identity.firmwareVersion());
    }

    /** Asks the cluster for its modules, and gives them by slot. */
    public synchronized Map<Integer, ClusterModule> getModules() {
        Map<Integer, ClusterModule> modules = new TreeMap<>();
        long count = RfqApi.qbloxGetModuleCount(getHandle());
        for (long index = 0; index < count; index++) {
            RfqModule module = RfqApi.qbloxGetModule(getHandle(), index);
            int slot = Math.toIntExact(module.slot());
            modules.put(slot, new ClusterModule(slot, module.model(), module.isRf()));
        }
        return Collections.unmodifiableMap(modules);
    }

    /** Sets the cluster up to run instructions: its settings, programs and waveforms. */
    public synchronized void prepare(ClusterInstructions instructions) {
        RfqApi.qbloxPrepare(getHandle(), getHandle(instructions));
    }

    /** Starts instructions the cluster is prepared for, all its sequencers together. */
    public synchronized void start(ClusterInstructions instructions) {
        RfqApi.qbloxStart(getHandle(), getHandle(instructions));
    }

    /** Waits, 10 seconds at most, until every sequencer of the instructions has stopped. */
    public void waitDone(ClusterInstructions instructions) {
        waitDone(instructions, null);
    }

    /**
     * Waits until every sequencer of the instructions has stopped. One that still runs after the timeout, or
     * that stopped on an error, is an {@link RfqontrolException}.
     */
    public synchronized void waitDone(ClusterInstructions instructions, Duration timeout) {
        long milliseconds = Arguments.checkTimeout(timeout);
        RfqApi.qbloxWaitDone(getHandle(), getHandle(instructions), milliseconds);
    }

    /**
     * Gives what a run of the instructions measured, once it is done, by the label of the acquisition: a bit
     * of the program, as {@code c[0]}.
     */
    public synchronized Map<String, AcquisitionResult> getResults(ClusterInstructions instructions) {
        try (RfqResults results = RfqApi.qbloxGetResults(getHandle(), getHandle(instructions))) {
            return ResultReader.readAll(results);
        }
    }

    /** Runs instructions that take 10 seconds at most, from their start to their results. */
    public Map<String, AcquisitionResult> run(ClusterInstructions instructions) {
        return run(instructions, null);
    }

    /**
     * Runs instructions from their start to their results: the four steps above, with no other call between
     * them. The timeout is that of {@link #waitDone(ClusterInstructions, Duration)}.
     */
    public synchronized Map<String, AcquisitionResult> run(ClusterInstructions instructions, Duration timeout) {
        // Refused before the cluster is touched, and not halfway.
        Arguments.checkTimeout(timeout);
        prepare(instructions);
        start(instructions);
        waitDone(instructions, timeout);
        return getResults(instructions);
    }

    /**
     * Closes the connection. A run that is under way on another thread fails at its next step, and what the
     * cluster was playing by then, it plays to its end.
     */
    @Override
    public void close() {
        handle.close();
    }

    private RfqQbloxCluster getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the cluster is closed");
        }
        return handle;
    }

    private static RfqClusterInstructions getHandle(ClusterInstructions instructions) {
        return Objects.requireNonNull(instructions, "instructions").getHandle();
    }
}
