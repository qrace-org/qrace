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

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.stream.Stream;
import rfqontrol.RfqontrolTwinLayer.RfqTwinBiasLine;
import rfqontrol.RfqontrolTwinLayer.RfqTwinConnector;
import rfqontrol.RfqontrolTwinLayer.RfqTwinCrosstalk;
import rfqontrol.RfqontrolTwinLayer.RfqTwinDrive;
import rfqontrol.RfqontrolTwinLayer.RfqTwinFeedline;
import rfqontrol.RfqontrolTwinLayer.RfqTwinFluxLine;
import rfqontrol.RfqontrolTwinLayer.RfqTwinWiringValues;

/**
 * How the instruments are wired to a chip, for {@link Wiring#Wiring(WiringValues)}.
 *
 * @param drives The output that drives each transmon's drive line, by transmon name.
 * @param feedlines The readout feedlines.
 * @param fluxes The flux line of each coupler, by coupler name.
 * @param biases The DC bias of each coupler, by coupler name.
 * @param crosstalk What the drive lines play that also reaches other transmons.
 * @param synq The clusters that SYNQ cables join, by name.
 */
public record WiringValues(
        Map<String, Connector> drives,
        List<Feedline> feedlines,
        Map<String, FluxLine> fluxes,
        Map<String, BiasLine> biases,
        List<Crosstalk> crosstalk,
        List<String> synq) {
    /**
     * An RF output or input of a module of a cluster, and the gain of the cable on it.
     *
     * @param component The name of the cluster.
     * @param slot The slot of the module, from 1 to 20.
     * @param index The index of the output or the input on the module.
     * @param gain The gain of the cable in dB.
     */
    public record Connector(String component, int slot, int index, double gain) {
        /** A connector whose cable has a gain of 0 dB. */
        public Connector(String component, int slot, int index) {
            this(component, slot, index, 0);
        }

        /** Checks the name, the slot and the index. */
        public Connector {
            Arguments.checkText(component, "component");
            Arguments.checkCount(slot, "slot");
            Arguments.checkCount(index, "index");
        }

        private RfqTwinConnector toLayer() {
            return new RfqTwinConnector(component, slot, index, gain);
        }

        private static Connector read(RfqTwinConnector connector) {
            return new Connector(
                connector.component(), Math.toIntExact(connector.slot()), Math.toIntExact(connector.index()),
                connector.gain());
        }
    }

    /**
     * A readout feedline: the resonators hanging on it, and where it meets the cluster.
     *
     * @param transmons The names of the transmons whose resonators hang on it; at least one.
     * @param source The output that drives it.
     * @param sink The input it reaches.
     * @param noise The standard deviation of what the input averages over a microsecond.
     * @param delay The time of flight from its output to its input, in ns.
     */
    public record Feedline(List<String> transmons, Connector source, Connector sink, double noise, long delay) {
        /** A feedline without noise or time of flight. */
        public Feedline(List<String> transmons, Connector source, Connector sink) {
            this(transmons, source, sink, 0, 0);
        }

        /** Copies the transmons, and checks that both ends are given. */
        public Feedline {
            transmons = List.copyOf(transmons);
            Objects.requireNonNull(source, "source");
            Objects.requireNonNull(sink, "sink");
        }

        private RfqTwinFeedline toLayer() {
            return new RfqTwinFeedline(
                transmons.toArray(String[]::new), source.toLayer(), sink.toLayer(), noise, delay);
        }

        private static Feedline read(RfqTwinFeedline line) {
            return new Feedline(
                List.of(line.transmons()), Connector.read(line.source()), Connector.read(line.sink()),
                line.noise(), line.delay());
        }
    }

    /**
     * A coupler's flux line: the output that drives it, through a mixer if the output is RF.
     *
     * @param port The output that drives it.
     * @param mixerFrequency The frequency of the local oscillator that mixes an RF output down, in Hz, or null.
     */
    public record FluxLine(Connector port, Double mixerFrequency) {
        /** A flux line without a mixer. */
        public FluxLine(Connector port) {
            this(port, null);
        }

        /** Checks that the output is given. */
        public FluxLine {
            Objects.requireNonNull(port, "port");
        }
    }

    /**
     * A coupler's DC bias: an output of a module of an SPI rack, whose current it takes.
     *
     * @param component The name of the rack.
     * @param module The module's address in the rack, from 1 to 15.
     * @param dac The output's index on the module.
     * @param resistance The resistance, in ohms, that turns the voltage of a D5a into a current, or null.
     */
    public record BiasLine(String component, int module, int dac, Double resistance) {
        /** The bias of an S4g, which gives a current. */
        public BiasLine(String component, int module, int dac) {
            this(component, module, dac, null);
        }

        /** Checks the name of the rack. */
        public BiasLine {
            Arguments.checkText(component, "component");
        }
    }

    /**
     * What a transmon's drive line plays that also reaches another transmon.
     *
     * @param line The transmon whose drive line it is.
     * @param transmon The transmon it also reaches.
     * @param gain Its amplitude at that transmon, against the line's at its own.
     * @param phase How far its carrier is ahead there, in degrees.
     */
    public record Crosstalk(String line, String transmon, double gain, double phase) {
        /** A crosstalk whose carrier is in phase with the line's. */
        public Crosstalk(String line, String transmon, double gain) {
            this(line, transmon, gain, 0);
        }

        /** Checks both names. */
        public Crosstalk {
            Arguments.checkText(line, "line");
            Arguments.checkText(transmon, "transmon");
        }
    }

    /** A wiring of drives and feedlines only. */
    public WiringValues(Map<String, Connector> drives, List<Feedline> feedlines) {
        this(drives, feedlines, Map.of(), Map.of(), List.of(), List.of());
    }

    /** Copies the lines, the maps in their order. */
    public WiringValues {
        drives = ChipValues.copy(drives, "drives");
        feedlines = List.copyOf(feedlines);
        fluxes = ChipValues.copy(fluxes, "fluxes");
        biases = ChipValues.copy(biases, "biases");
        crosstalk = List.copyOf(crosstalk);
        synq = List.copyOf(synq);
    }

    /** The same wiring with other {@link #fluxes}. */
    public WiringValues withFluxes(Map<String, FluxLine> fluxes) {
        return new WiringValues(drives, feedlines, fluxes, biases, crosstalk, synq);
    }

    /** The same wiring with other {@link #biases}. */
    public WiringValues withBiases(Map<String, BiasLine> biases) {
        return new WiringValues(drives, feedlines, fluxes, biases, crosstalk, synq);
    }

    /** The same wiring with other {@link #crosstalk}. */
    public WiringValues withCrosstalk(List<Crosstalk> crosstalk) {
        return new WiringValues(drives, feedlines, fluxes, biases, crosstalk, synq);
    }

    /** The same wiring with other clusters joined by {@link #synq}. */
    public WiringValues withSynq(List<String> synq) {
        return new WiringValues(drives, feedlines, fluxes, biases, crosstalk, synq);
    }

    /** The values as the generated layer takes them. */
    RfqTwinWiringValues toLayer() {
        return new RfqTwinWiringValues(
            drives.entrySet().stream()
                .map(entry -> new RfqTwinDrive(entry.getKey(), entry.getValue().toLayer()))
                .toArray(RfqTwinDrive[]::new),
            feedlines.stream().map(Feedline::toLayer).toArray(RfqTwinFeedline[]::new),
            fluxes.entrySet().stream().map(WiringValues::toLayer).toArray(RfqTwinFluxLine[]::new),
            biases.entrySet().stream().map(WiringValues::toBias).toArray(RfqTwinBiasLine[]::new),
            crosstalk.stream()
                .map(leak -> new RfqTwinCrosstalk(leak.line(), leak.transmon(), leak.gain(), leak.phase()))
                .toArray(RfqTwinCrosstalk[]::new),
            synq.toArray(String[]::new));
    }

    /** The values of the generated layer, with what was left out. */
    static WiringValues read(RfqTwinWiringValues values) {
        Map<String, Connector> drives = new LinkedHashMap<>();
        for (RfqTwinDrive drive : values.drives()) {
            drives.put(drive.transmon(), Connector.read(drive.connector()));
        }
        Map<String, FluxLine> fluxes = new LinkedHashMap<>();
        for (RfqTwinFluxLine line : values.fluxes()) {
            fluxes.put(line.coupler(), new FluxLine(Connector.read(line.port()), line.mixerFrequency()));
        }
        Map<String, BiasLine> biases = new LinkedHashMap<>();
        for (RfqTwinBiasLine bias : values.biases()) {
            biases.put(
                bias.coupler(), new BiasLine(bias.component(), bias.module(), bias.dac(), bias.resistance()));
        }
        List<Crosstalk> crosstalk = Stream.of(values.crosstalk())
            .map(leak -> new Crosstalk(leak.line(), leak.transmon(), leak.gain(), leak.phase()))
            .toList();
        return new WiringValues(
            drives, Stream.of(values.feedlines()).map(Feedline::read).toList(), fluxes, biases, crosstalk,
            List.of(values.synq()));
    }

    private static RfqTwinFluxLine toLayer(Map.Entry<String, FluxLine> line) {
        FluxLine flux = line.getValue();
        return new RfqTwinFluxLine(line.getKey(), flux.port().toLayer(), flux.mixerFrequency());
    }

    private static RfqTwinBiasLine toBias(Map.Entry<String, BiasLine> line) {
        BiasLine bias = line.getValue();
        return new RfqTwinBiasLine(line.getKey(), bias.component(), bias.module(), bias.dac(), bias.resistance());
    }
}
