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

import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.stream.DoubleStream;
import qrace.control.QraceTwinLayer.QraceTwinChipValues;
import qrace.control.QraceTwinLayer.QraceTwinCoupler;
import qrace.control.QraceTwinLayer.QraceTwinPhaseDirection;
import qrace.control.QraceTwinLayer.QraceTwinResonator;
import qrace.control.QraceTwinLayer.QraceTwinTransmon;

/**
 * What a chip is made of, for {@link Chip#Chip(ChipValues)}.
 *
 * @param transmons Each transmon, by name.
 * @param resonators The resonator of each transmon, by the transmon's name.
 * @param couplers Each coupler, by name, between two of the transmons.
 * @param staticZz Whether two driven transmons pick up the static ZZ of the coupler between them: they do if
 *     null.
 * @param noiseSeed Seeds what each reading finds and its noise: fresh for each twin if null.
 * @param fluxPhaseBins How many bins a turn of a flux pulse's carrier phase is rounded to: exact if null.
 */
public record ChipValues(
        Map<String, Transmon> transmons,
        Map<String, Resonator> resonators,
        Map<String, Coupler> couplers,
        Boolean staticZz,
        Long noiseSeed,
        Long fluxPhaseBins) {
    /** Where the carrier of a transmon's drive goes by a positive phase shift. */
    public enum PhaseDirection {
        /** Behind, as the {@code Rz} of qblox-scheduler needs. */
        BEHIND,

        /** Ahead, as Qblox documents. */
        AHEAD
    }

    /**
     * A fixed-frequency transmon, as it is, not as its calibration finds it.
     *
     * @param frequency Of the transition from |0> to |1>, in Hz.
     * @param anharmonicity The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
     * @param rabiFrequency The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
     * @param t1 The relaxation time, in seconds.
     * @param t2 The dephasing time, in seconds: at most twice {@code t1}.
     * @param phaseDirection Where its carrier goes by a positive phase shift.
     * @param residualPopulation The population of |1> that it relaxes to, from 0 up to 0.5.
     * @param frequencyDrift How far its frequency wanders, in Hz over the square root of a second.
     */
    public record Transmon(
            double frequency,
            double anharmonicity,
            double rabiFrequency,
            double t1,
            double t2,
            PhaseDirection phaseDirection,
            double residualPopulation,
            double frequencyDrift) {
        /** A transmon whose phase goes behind, that relaxes to |0> and whose frequency does not wander. */
        public Transmon(double frequency, double anharmonicity, double rabiFrequency, double t1, double t2) {
            this(frequency, anharmonicity, rabiFrequency, t1, t2, PhaseDirection.BEHIND, 0, 0);
        }

        /** Checks that the direction is given. */
        public Transmon {
            Objects.requireNonNull(phaseDirection, "phaseDirection");
        }

        private QraceTwinTransmon toLayer(String name) {
            QraceTwinPhaseDirection direction = QraceTwinPhaseDirection.valueOf(phaseDirection.name());
            return new QraceTwinTransmon(
                name, frequency, anharmonicity, rabiFrequency, t1, t2, direction, residualPopulation,
                frequencyDrift);
        }

        private static Transmon read(QraceTwinTransmon transmon) {
            return new Transmon(
                transmon.frequency(), transmon.anharmonicity(), transmon.rabiFrequency(), transmon.t1(),
                transmon.t2(), PhaseDirection.valueOf(transmon.phaseDirection().name()),
                transmon.residualPopulation(), transmon.frequencyDrift());
        }
    }

    /**
     * A transmon's readout resonator, a hanger on its feedline.
     *
     * @param frequency Of its dip with its transmon in |0>, at a weak readout, in Hz.
     * @param dispersiveShift The shift of its dip, in Hz, with its transmon in |1>.
     * @param bareFrequency Of its dip at a readout too strong for the transmon to shift it, in Hz.
     * @param criticalAmplitude The amplitude at the chip at which its dip is half way to its bare frequency.
     * @param internalQuality Its internal quality factor.
     * @param couplingQuality Its coupling quality factor.
     */
    public record Resonator(
            double frequency,
            double dispersiveShift,
            double bareFrequency,
            double criticalAmplitude,
            double internalQuality,
            double couplingQuality) {
        private QraceTwinResonator toLayer(String name) {
            return new QraceTwinResonator(
                name, frequency, dispersiveShift, bareFrequency, criticalAmplitude, internalQuality,
                couplingQuality);
        }

        private static Resonator read(QraceTwinResonator resonator) {
            return new Resonator(
                resonator.frequency(), resonator.dispersiveShift(), resonator.bareFrequency(),
                resonator.criticalAmplitude(), resonator.internalQuality(), resonator.couplingQuality());
        }
    }

    /**
     * A flux-tunable coupler between two transmons.
     *
     * @param transmons The names of the two transmons it couples.
     * @param maxFrequency Of its transition from |0> to |1> at zero flux, in Hz.
     * @param anharmonicity In Hz; negative for a transmon.
     * @param couplings Its exchange coupling to each of its transmons, in their order, in Hz.
     * @param fluxPerAmplitude The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip.
     * @param asymmetry Of its SQUID's junctions, from 0 to 1.
     * @param directCoupling The exchange coupling between its transmons themselves, in Hz.
     * @param t1 Its relaxation time, in seconds: it does not decay if null.
     * @param t2 Its dephasing time, in seconds: given with its {@code t1}, and at most twice it.
     * @param fluxOffset Its flux, in flux quanta, without a current or a pulse.
     * @param fluxPerCurrent The flux, in flux quanta, of an ampere of DC current.
     */
    public record Coupler(
            List<String> transmons,
            double maxFrequency,
            double anharmonicity,
            List<Double> couplings,
            double fluxPerAmplitude,
            double asymmetry,
            double directCoupling,
            Double t1,
            Double t2,
            double fluxOffset,
            double fluxPerCurrent) {
        /** A coupler of equal junctions that does not decay, with no other coupling, offset or bias. */
        public Coupler(
                List<String> transmons, double maxFrequency, double anharmonicity, List<Double> couplings,
                double fluxPerAmplitude) {
            this(transmons, maxFrequency, anharmonicity, couplings, fluxPerAmplitude, 0, 0, null, null, 0, 0);
        }

        /** Copies the transmons and the couplings. */
        public Coupler {
            transmons = List.copyOf(transmons);
            couplings = List.copyOf(couplings);
        }

        private QraceTwinCoupler toLayer(String name) {
            double[] strengths = couplings.stream().mapToDouble(Double::doubleValue).toArray();
            return new QraceTwinCoupler(
                name, transmons.toArray(String[]::new), maxFrequency, asymmetry, anharmonicity, strengths,
                directCoupling, t1, t2, fluxOffset, fluxPerCurrent, fluxPerAmplitude);
        }

        private static Coupler read(QraceTwinCoupler coupler) {
            return new Coupler(
                List.of(coupler.transmons()), coupler.maxFrequency(), coupler.anharmonicity(),
                DoubleStream.of(coupler.couplings()).boxed().toList(), coupler.fluxPerAmplitude(),
                coupler.asymmetry(), coupler.directCoupling(), coupler.t1(), coupler.t2(), coupler.fluxOffset(),
                coupler.fluxPerCurrent());
        }
    }

    /** A chip without couplers, whose transmons pick up no more than the library gives by itself. */
    public ChipValues(Map<String, Transmon> transmons, Map<String, Resonator> resonators) {
        this(transmons, resonators, Map.of(), null, null, null);
    }

    /** Copies the transmons, the resonators and the couplers, in their order. */
    public ChipValues {
        transmons = copy(transmons, "transmons");
        resonators = copy(resonators, "resonators");
        couplers = copy(couplers, "couplers");
    }

    /** The same chip with other {@link #couplers}. */
    public ChipValues withCouplers(Map<String, Coupler> couplers) {
        return new ChipValues(transmons, resonators, couplers, staticZz, noiseSeed, fluxPhaseBins);
    }

    /** The same chip with or without its {@link #staticZz}. */
    public ChipValues withStaticZz(boolean staticZz) {
        return new ChipValues(transmons, resonators, couplers, staticZz, noiseSeed, fluxPhaseBins);
    }

    /** The same chip with another {@link #noiseSeed}. */
    public ChipValues withNoiseSeed(long noiseSeed) {
        return new ChipValues(transmons, resonators, couplers, staticZz, noiseSeed, fluxPhaseBins);
    }

    /** The same chip with other {@link #fluxPhaseBins}. */
    public ChipValues withFluxPhaseBins(long fluxPhaseBins) {
        return new ChipValues(transmons, resonators, couplers, staticZz, noiseSeed, fluxPhaseBins);
    }

    /** The values as the generated layer takes them. */
    QraceTwinChipValues toLayer() {
        return new QraceTwinChipValues(
            transmons.entrySet().stream()
                .map(entry -> entry.getValue().toLayer(entry.getKey()))
                .toArray(QraceTwinTransmon[]::new),
            resonators.entrySet().stream()
                .map(entry -> entry.getValue().toLayer(entry.getKey()))
                .toArray(QraceTwinResonator[]::new),
            couplers.entrySet().stream()
                .map(entry -> entry.getValue().toLayer(entry.getKey()))
                .toArray(QraceTwinCoupler[]::new),
            staticZz, noiseSeed, fluxPhaseBins);
    }

    /** The values of the generated layer, with what was left out. */
    static ChipValues read(QraceTwinChipValues values) {
        Map<String, Transmon> transmons = new LinkedHashMap<>();
        for (QraceTwinTransmon transmon : values.transmons()) {
            transmons.put(transmon.name(), Transmon.read(transmon));
        }
        Map<String, Resonator> resonators = new LinkedHashMap<>();
        for (QraceTwinResonator resonator : values.resonators()) {
            resonators.put(resonator.name(), Resonator.read(resonator));
        }
        Map<String, Coupler> couplers = new LinkedHashMap<>();
        for (QraceTwinCoupler coupler : values.couplers()) {
            couplers.put(coupler.name(), Coupler.read(coupler));
        }
        return new ChipValues(
            transmons, resonators, couplers, values.staticZz(), values.noiseSeed(), values.fluxPhaseBins());
    }

    /** A copy of a map that keeps its order, and has no name or value that is null. */
    static <T> Map<String, T> copy(Map<String, T> values, String name) {
        Objects.requireNonNull(values, name);
        Map<String, T> copied = new LinkedHashMap<>();
        values.forEach((key, value) -> {
            Arguments.checkText(key, "a name of the " + name);
            copied.put(key, Objects.requireNonNull(value, "'" + key + "' of the " + name));
        });
        return Collections.unmodifiableMap(copied);
    }
}
