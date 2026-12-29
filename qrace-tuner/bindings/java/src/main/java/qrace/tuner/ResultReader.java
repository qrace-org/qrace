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

package qrace.tuner;

import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.DoubleStream;
import java.util.stream.IntStream;
import java.util.stream.Stream;
import qrace.tuner.generated.QraceTunerApi;
import qrace.tuner.generated.QraceTunerAxis;
import qrace.tuner.generated.QraceTunerDataset;
import qrace.tuner.generated.QraceTunerEvent;
import qrace.tuner.generated.QraceTunerEventKind;
import qrace.tuner.generated.QraceTunerFit;
import qrace.tuner.generated.QraceTunerFits;
import qrace.tuner.generated.QraceTunerOutcome;
import qrace.tuner.generated.QraceTunerRun;
import qrace.tuner.generated.QraceTunerStatus;
import qrace.tuner.generated.QraceTunerTune;
import qrace.tuner.generated.QraceTunerVariable;

/** Copies what was measured and found out of the library. */
final class ResultReader {
    private ResultReader() {
    }

    /** The event a tune is at. */
    static Progress readProgress(QraceTunerTune tune) {
        QraceTunerEvent event = QraceTunerApi.tuneGetEvent(tune);
        List<String> elements = List.of(event.elements());
        if (event.kind() == QraceTunerEventKind.STARTED) {
            return new Progress(event.node(), elements, null);
        }
        try (QraceTunerRun run = QraceTunerApi.tuneGetRun(tune)) {
            return new Progress(event.node(), elements, readRun(run));
        }
    }

    static NodeRun readRun(QraceTunerRun run) {
        Map<String, Map<String, Fit>> fits = new LinkedHashMap<>();
        Map<String, TunerException> failures = new LinkedHashMap<>();
        long count = QraceTunerApi.runGetCount(run);
        for (long index = 0; index < count; index++) {
            QraceTunerOutcome outcome = QraceTunerApi.runGet(run, index);
            if (outcome.status() == QraceTunerStatus.OK) {
                fits.put(outcome.element(), readFitsOf(run, index));
            } else {
                ErrorKind kind = TunerException.getKind(outcome.status());
                failures.put(outcome.element(), new TunerException(outcome.message(), kind));
            }
        }
        try (QraceTunerDataset dataset = QraceTunerApi.runGetDataset(run)) {
            return new NodeRun(
                QraceTunerApi.runGetNode(run),
                readDataset(dataset),
                Collections.unmodifiableMap(fits),
                Collections.unmodifiableMap(failures));
        }
    }

    /** What was found of one qubit or coupler, by name. */
    static Map<String, Fit> readFits(QraceTunerFits fits) {
        Map<String, Fit> found = new LinkedHashMap<>();
        long count = QraceTunerApi.fitsGetCount(fits);
        for (long index = 0; index < count; index++) {
            QraceTunerFit fit = QraceTunerApi.fitsGet(fits, index);
            found.put(fit.name(), new Fit(fit.value(), fit.hasError() ? fit.error_() : null));
        }
        return Collections.unmodifiableMap(found);
    }

    static Dataset readDataset(QraceTunerDataset dataset) {
        Map<String, Axis> axes = readAxes(dataset);
        return new Dataset(axes, readVariables(dataset, axes), QraceTunerApi.datasetGetAttributes(dataset));
    }

    private static Map<String, Fit> readFitsOf(QraceTunerRun run, long index) {
        try (QraceTunerFits fits = QraceTunerApi.runGetFits(run, index)) {
            return readFits(fits);
        }
    }

    private static Map<String, Axis> readAxes(QraceTunerDataset dataset) {
        Map<String, Axis> axes = new LinkedHashMap<>();
        long count = QraceTunerApi.datasetGetAxisCount(dataset);
        for (long index = 0; index < count; index++) {
            QraceTunerAxis axis = QraceTunerApi.datasetGetAxis(dataset, index);
            axes.put(axis.name(), new Axis(toList(axis.values()), axis.attributes()));
        }
        return Collections.unmodifiableMap(axes);
    }

    private static Map<String, Variable> readVariables(QraceTunerDataset dataset, Map<String, Axis> axes) {
        Map<String, Variable> variables = new LinkedHashMap<>();
        long count = QraceTunerApi.datasetGetVariableCount(dataset);
        for (long index = 0; index < count; index++) {
            QraceTunerVariable variable = QraceTunerApi.datasetGetVariable(dataset, index);
            variables.put(variable.name(), toVariable(variable, axes));
        }
        return Collections.unmodifiableMap(variables);
    }

    /** A variable as the library gives it, which has imaginary parts only if it is complex. */
    private static Variable toVariable(QraceTunerVariable variable, Map<String, Axis> axes) {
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
