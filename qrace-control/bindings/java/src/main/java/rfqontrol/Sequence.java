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

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Objects;
import rfqontrol.RfqontrolLayer.RfqAcquisitionSpec;
import rfqontrol.RfqontrolLayer.RfqApi;
import rfqontrol.RfqontrolLayer.RfqFormat;
import rfqontrol.RfqontrolLayer.RfqSequence;
import rfqontrol.RfqontrolLayer.RfqWaveform;

/** What one sequencer runs, as in the sequence files of qblox-instruments. */
public final class Sequence implements AutoCloseable {
    static {
        NativeLibrary.RFQONTROL.load();
    }

    private final RfqSequence handle;

    private Sequence(RfqSequence handle) {
        this.handle = handle;
    }

    /** Makes a sequence of a program in Q1ASM that plays no waveforms and acquires nothing. */
    public Sequence(String program) {
        this(program, Map.of(), Map.of(), Map.of());
    }

    /** Makes a sequence of a program in Q1ASM and, by name, what it plays, weighs and acquires. */
    public Sequence(
            String program,
            Map<String, Waveform> waveforms,
            Map<String, Waveform> weights,
            Map<String, AcquisitionSpec> acquisitions) {
        this(RfqApi.sequenceNew(
            Arguments.checkText(program, "program"),
            toLayer(waveforms, "waveforms"),
            toLayer(weights, "weights"),
            Objects.requireNonNull(acquisitions, "acquisitions").entrySet().stream()
                .map(named -> toLayer(named.getKey(), named.getValue()))
                .toArray(RfqAcquisitionSpec[]::new)));
    }

    /**
     * Reads the text of a sequence file, which is JSON. An attribute a sequence lacks and a name that is given
     * twice are refused.
     */
    public static Sequence fromJson(String text) {
        return new Sequence(RfqApi.sequenceRead(Arguments.checkText(text, "text"), RfqFormat.JSON));
    }

    /** Reads a sequence file. */
    public static Sequence fromFile(Path path) throws IOException {
        return fromJson(Files.readString(path));
    }

    /** Gives the memory of the sequence back now. */
    @Override
    public void close() {
        handle.close();
    }

    RfqSequence getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the sequence is closed");
        }
        return handle;
    }

    private static RfqWaveform[] toLayer(Map<String, Waveform> waveforms, String name) {
        return Objects.requireNonNull(waveforms, name).entrySet().stream()
            .map(named -> toLayer(named.getKey(), named.getValue()))
            .toArray(RfqWaveform[]::new);
    }

    private static RfqWaveform toLayer(String name, Waveform waveform) {
        double[] data = waveform.data().stream().mapToDouble(Double::doubleValue).toArray();
        Long index = waveform.index() == null ? null : waveform.index().longValue();
        return new RfqWaveform(name, data, index);
    }

    private static RfqAcquisitionSpec toLayer(String name, AcquisitionSpec spec) {
        Long index = spec.index() == null ? null : spec.index().longValue();
        return new RfqAcquisitionSpec(name, spec.numBins(), index);
    }
}
