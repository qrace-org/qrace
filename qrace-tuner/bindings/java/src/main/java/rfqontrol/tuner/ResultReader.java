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

import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.DoubleStream;
import java.util.stream.IntStream;
import java.util.stream.Stream;
import rfqontrol.tuner.generated.RfqTunerApi;
import rfqontrol.tuner.generated.RfqTunerAxis;
import rfqontrol.tuner.generated.RfqTunerDataset;
import rfqontrol.tuner.generated.RfqTunerEvent;
import rfqontrol.tuner.generated.RfqTunerEventKind;
import rfqontrol.tuner.generated.RfqTunerFit;
import rfqontrol.tuner.generated.RfqTunerFits;
import rfqontrol.tuner.generated.RfqTunerOutcome;
import rfqontrol.tuner.generated.RfqTunerRun;
import rfqontrol.tuner.generated.RfqTunerStatus;
import rfqontrol.tuner.generated.RfqTunerTune;
import rfqontrol.tuner.generated.RfqTunerVariable;

/** Copies what was measured and found out of the library. */
final class ResultReader {
    private ResultReader() {
    }

    /** The event a tune is at. */
    static Progress readProgress(RfqTunerTune tune) {
        RfqTunerEvent event = RfqTunerApi.tuneGetEvent(tune);
        List<String> elements = List.of(event.elements());
        if (event.kind() == RfqTunerEventKind.STARTED) {
            return new Progress(event.node(), elements, null);
        }
        try (RfqTunerRun run = RfqTunerApi.tuneGetRun(tune)) {
            return new Progress(event.node(), elements, readRun(run));
        }
    }

    static NodeRun readRun(RfqTunerRun run) {
        Map<String, Map<String, Fit>> fits = new LinkedHashMap<>();
        Map<String, RfqontrolTunerException> failures = new LinkedHashMap<>();
        long count = RfqTunerApi.runGetCount(run);
        for (long index = 0; index < count; index++) {
            RfqTunerOutcome outcome = RfqTunerApi.runGet(run, index);
            if (outcome.status() == RfqTunerStatus.OK) {
                fits.put(outcome.element(), readFitsOf(run, index));
            } else {
                ErrorKind kind = RfqontrolTunerException.getKind(outcome.status());
                failures.put(outcome.element(), new RfqontrolTunerException(outcome.message(), kind));
            }
        }
        try (RfqTunerDataset dataset = RfqTunerApi.runGetDataset(run)) {
            return new NodeRun(
                RfqTunerApi.runGetNode(run),
                readDataset(dataset),
                Collections.unmodifiableMap(fits),
                Collections.unmodifiableMap(failures));
        }
    }

    /** What was found of one qubit or coupler, by name. */
    static Map<String, Fit> readFits(RfqTunerFits fits) {
        Map<String, Fit> found = new LinkedHashMap<>();
        long count = RfqTunerApi.fitsGetCount(fits);
        for (long index = 0; index < count; index++) {
            RfqTunerFit fit = RfqTunerApi.fitsGet(fits, index);
            found.put(fit.name(), new Fit(fit.value(), fit.hasError() ? fit.error_() : null));
        }
        return Collections.unmodifiableMap(found);
    }

    static Dataset readDataset(RfqTunerDataset dataset) {
        Map<String, Axis> axes = readAxes(dataset);
        return new Dataset(axes, readVariables(dataset, axes), RfqTunerApi.datasetGetAttributes(dataset));
    }

    private static Map<String, Fit> readFitsOf(RfqTunerRun run, long index) {
        try (RfqTunerFits fits = RfqTunerApi.runGetFits(run, index)) {
            return readFits(fits);
        }
    }

    private static Map<String, Axis> readAxes(RfqTunerDataset dataset) {
        Map<String, Axis> axes = new LinkedHashMap<>();
        long count = RfqTunerApi.datasetGetAxisCount(dataset);
        for (long index = 0; index < count; index++) {
            RfqTunerAxis axis = RfqTunerApi.datasetGetAxis(dataset, index);
            axes.put(axis.name(), new Axis(toList(axis.values()), axis.attributes()));
        }
        return Collections.unmodifiableMap(axes);
    }

    private static Map<String, Variable> readVariables(RfqTunerDataset dataset, Map<String, Axis> axes) {
        Map<String, Variable> variables = new LinkedHashMap<>();
        long count = RfqTunerApi.datasetGetVariableCount(dataset);
        for (long index = 0; index < count; index++) {
            RfqTunerVariable variable = RfqTunerApi.datasetGetVariable(dataset, index);
            variables.put(variable.name(), toVariable(variable, axes));
        }
        return Collections.unmodifiableMap(variables);
    }

    /** A variable as the library gives it, which has imaginary parts only if it is complex. */
    private static Variable toVariable(RfqTunerVariable variable, Map<String, Axis> axes) {
        List<String> names = List.of(variable.axes());
        List<Integer> shape = names.stream().map(name -> axes.get(name).values().size()).toList();
        if (variable.imaginary().length == 0) {
            return new RealVariable(names, shape, variable.attributes(), toList(variable.real()));
        }
        Stream<Complex> points = IntStream.range(0, variable.real().length)
            .mapToObj(index -> new Complex(variable.real()[index], variable.imaginary()[index]));
        return new ComplexVariable(names, shape, variable.attributes(), points.toList());
    }

    private static List<Double> toList(double[] values) {
        return DoubleStream.of(values).boxed().toList();
    }
}
