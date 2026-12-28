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
import rfqontrol.RfqontrolLayer.RfqAcquisitions;
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqChannels;
import rfqontrol.RfqontrolLayer.RfqClusterInstructions;
import rfqontrol.RfqontrolLayer.RfqIdentity;
import rfqontrol.RfqontrolLayer.RfqModule;
import rfqontrol.RfqontrolLayer.RfqModuleParameter;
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
     * Arms the sequencers of prepared instructions, to be started by {@link #startAllSequencers}: with those
     * of other clusters, each is armed before any is started.
     */
    public synchronized void arm(ClusterInstructions instructions) {
        RfqApi.qbloxArm(getHandle(), getHandle(instructions));
    }

    /** Empties the error queue of the cluster, and fails if it held anything. */
    public synchronized void checkErrorQueue() {
        RfqApi.qbloxCheckErrorQueue(getHandle());
    }

    /** Replaces the sequence of a sequencer. */
    public synchronized void uploadSequence(int slot, int sequencer, Sequence sequence) {
        Objects.requireNonNull(sequence, "sequence");
        RfqApi.qbloxUploadSequence(getHandle(), slot, sequencer, sequence.getHandle());
    }

    /** Readies a sequencer to start. What it acquired before is kept. */
    public synchronized void armSequencer(int slot, int sequencer) {
        RfqApi.qbloxArmSequencer(getHandle(), slot, sequencer);
    }

    /** Starts an armed sequencer. */
    public synchronized void startSequencer(int slot, int sequencer) {
        RfqApi.qbloxStartSequencer(getHandle(), slot, sequencer);
    }

    /** Stops a sequencer. */
    public synchronized void stopSequencer(int slot, int sequencer) {
        RfqApi.qbloxStopSequencer(getHandle(), slot, sequencer);
    }

    /** Starts every armed sequencer of every module together. */
    public synchronized void startAllSequencers() {
        RfqApi.qbloxStartAllSequencers(getHandle());
    }

    /** Stops every sequencer of every module, armed ones included. */
    public synchronized void stopAllSequencers() {
        RfqApi.qbloxStopAllSequencers(getHandle());
    }

    /** Clears what a sequencer acquired, keeping its acquisitions. */
    public synchronized void deleteAcquisitionData(int slot, int sequencer) {
        RfqApi.qbloxDeleteAcquisitionData(getHandle(), slot, sequencer);
    }

    /** Moves the trace the module's scope recorded into an acquisition of a sequencer. */
    public synchronized void storeScopeAcquisition(int slot, int sequencer, String name) {
        RfqApi.qbloxStoreScopeAcquisition(getHandle(), slot, sequencer, Arguments.checkText(name, "name"));
    }

    /** Asks a sequencer for its status. */
    public synchronized SequencerStatus getSequencerStatus(int slot, int sequencer) {
        return SequencerStatus.read(RfqApi.qbloxGetSequencerStatus(getHandle(), slot, sequencer));
    }

    /** Waits, 10 seconds at most, until a sequencer is no longer running, and gives its status then. */
    public SequencerStatus waitForSequencer(int slot, int sequencer) {
        return waitForSequencer(slot, sequencer, null);
    }

    /**
     * Waits until a sequencer is no longer running, and gives its status then. One that still runs after the
     * timeout is an {@link RfqontrolException} of the kind {@link ErrorKind#TIMEOUT}.
     */
    public synchronized SequencerStatus waitForSequencer(int slot, int sequencer, Duration timeout) {
        long milliseconds = Arguments.checkTimeout(timeout);
        return SequencerStatus.read(RfqApi.qbloxWaitForSequencer(getHandle(), slot, sequencer, milliseconds));
    }

    /** Gives everything a sequencer acquired, by the name of the acquisition. */
    public synchronized Map<String, Acquisition> getAcquisitions(int slot, int sequencer) {
        try (RfqAcquisitions acquisitions = RfqApi.qbloxGetAcquisitions(getHandle(), slot, sequencer)) {
            return Acquisition.readAll(acquisitions);
        }
    }

    /** Takes the 10 MHz reference from the cluster's own clock, or from its reference input. */
    public synchronized void setReferenceSource(boolean isInternal) {
        RfqApi.qbloxSetReferenceSource(getHandle(), isInternal);
    }

    /** Sets a setting of a module. The index says which output, input or oscillator of the module. */
    public synchronized void setModuleParameter(int slot, ModuleParameter parameter, int index, double value) {
        RfqApi.qbloxSetModuleParameter(getHandle(), slot, toLayer(parameter), index, value);
    }

    /** Asks a module for a setting. */
    public synchronized double getModuleParameter(int slot, ModuleParameter parameter, int index) {
        return RfqApi.qbloxGetModuleParameter(getHandle(), slot, toLayer(parameter), index);
    }

    /** Gives the whole configuration of a sequencer, as the cluster keeps it: the text of its own JSON. */
    public synchronized String getSequencerConfig(int slot, int sequencer) {
        return RfqApi.qbloxGetSequencerConfig(getHandle(), slot, sequencer);
    }

    /**
     * Sets some values of the configuration of a sequencer and leaves the rest as it is. The changes are the
     * text of a JSON object, each name of which is a JSON pointer into the configuration:
     * {@code {"/awg/0/nco/freq_hz": 1e8}}.
     */
    public synchronized void updateSequencerConfig(int slot, int sequencer, String changesJson) {
        Arguments.checkText(changesJson, "changesJson");
        RfqApi.qbloxUpdateSequencerConfig(getHandle(), slot, sequencer, changesJson);
    }

    /** Gives the outputs the paths of a sequencer are connected to. */
    public synchronized ChannelMap getChannelMap(int slot, int sequencer) {
        try (RfqChannels channels = RfqApi.qbloxGetChannelMap(getHandle(), slot, sequencer)) {
            return ChannelMap.read(RfqApi.channelsGet(channels));
        }
    }

    /** Connects the paths of a sequencer to the outputs of its module. */
    public synchronized void setChannelMap(int slot, int sequencer, ChannelMap map) {
        Objects.requireNonNull(map, "map");
        RfqApi.qbloxSetChannelMap(getHandle(), slot, sequencer, map.toLayer());
    }

    /** Gives the inputs the acquisition paths of a sequencer are connected to. Readout modules only. */
    public synchronized ChannelMap getAcquisitionChannelMap(int slot, int sequencer) {
        try (RfqChannels channels = RfqApi.qbloxGetAcquisitionChannelMap(getHandle(), slot, sequencer)) {
            return ChannelMap.read(RfqApi.channelsGet(channels));
        }
    }

    /** Connects the acquisition paths of a sequencer to the inputs of its module. */
    public synchronized void setAcquisitionChannelMap(int slot, int sequencer, ChannelMap map) {
        Objects.requireNonNull(map, "map");
        RfqApi.qbloxSetAcquisitionChannelMap(getHandle(), slot, sequencer, map.toLayer());
    }

    /** Gives the configuration of the scope of a readout module, which records raw input: its own JSON. */
    public synchronized String getScopeConfig(int slot) {
        return RfqApi.qbloxGetScopeConfig(getHandle(), slot);
    }

    /** Sets some values of the configuration of a scope, as {@link #updateSequencerConfig} does. */
    public synchronized void updateScopeConfig(int slot, String changesJson) {
        RfqApi.qbloxUpdateScopeConfig(getHandle(), slot, Arguments.checkText(changesJson, "changesJson"));
    }

    /** Gives the configuration of a channel of a QTM: its own JSON. */
    public synchronized String getIoChannelConfig(int slot, int channel) {
        return RfqApi.qbloxGetIoChannelConfig(getHandle(), slot, channel);
    }

    /**
     * Sets some values of the configuration of a channel of a QTM and leaves the rest as it is. Each name of
     * the JSON object is the name of a value: {@code {"out_mode": "high"}}.
     */
    public synchronized void updateIoChannelConfig(int slot, int channel, String changesJson) {
        Arguments.checkText(changesJson, "changesJson");
        RfqApi.qbloxUpdateIoChannelConfig(getHandle(), slot, channel, changesJson);
    }

    /** Gives what the scope of a channel of a QTM recorded since it was last read: a JSON array. */
    public synchronized String getIoChannelScopeData(int slot, int channel) {
        return RfqApi.qbloxGetIoChannelScopeData(getHandle(), slot, channel);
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

    private static RfqModuleParameter toLayer(ModuleParameter parameter) {
        return RfqModuleParameter.valueOf(Objects.requireNonNull(parameter, "parameter").name());
    }
}
