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

import java.util.Map;
import java.util.Objects;
import java.util.TreeMap;

/**
 * How a program is compiled: {@code new CompileOptions().withRepetitions(100)}.
 *
 * @param repetitions How many times the program is run: once if left out.
 * @param inputs The value of each {@code input} of the program, by name: a {@code Boolean}, an {@code Integer},
 *     a {@code Long}, a {@code Double}, or an array of them, as an {@code int[]} or a {@code double[][]}. A
 *     duration is in seconds.
 * @param includes The text of each file the program includes, by the name it is included as.
 * @param timeStep How long {@code 1dt} is, in seconds, or null if the program has none.
 * @param maxOperations The most operations the program may come to, or null for no limit.
 */
public record CompileOptions(
        int repetitions,
        Map<String, Object> inputs,
        Map<String, String> includes,
        Double timeStep,
        Long maxOperations) {
    /** Leaves every option out. */
    public CompileOptions() {
        this(1, Map.of(), Map.of(), null, null);
    }

    /** Checks the counts and names, and copies the maps. */
    public CompileOptions {
        Arguments.checkCount(repetitions, "repetitions");
        inputs = Map.copyOf(inputs);
        includes = Map.copyOf(includes);
        inputs.keySet().forEach(name -> Arguments.checkText(name, "the name of an input"));
        includes.keySet().forEach(name -> Arguments.checkText(name, "the name of an included file"));
        includes.forEach((name, text) -> Arguments.checkText(text, "the text of " + name));
        if (maxOperations != null && maxOperations < 0) {
            throw new IllegalArgumentException("maxOperations is a number from 0, and not " + maxOperations);
        }
    }

    /** The same options with another number of {@link #repetitions}. */
    public CompileOptions withRepetitions(int repetitions) {
        return new CompileOptions(repetitions, inputs, includes, timeStep, maxOperations);
    }

    /** The same options with a value for one more of the {@link #inputs}. */
    public CompileOptions withInput(String name, Object value) {
        return new CompileOptions(repetitions, add(inputs, name, value), includes, timeStep, maxOperations);
    }

    /** The same options with the text of one more of the {@link #includes}. */
    public CompileOptions withInclude(String name, String text) {
        return new CompileOptions(repetitions, inputs, add(includes, name, text), timeStep, maxOperations);
    }

    /** The same options with another {@link #timeStep}. */
    public CompileOptions withTimeStep(double timeStep) {
        return new CompileOptions(repetitions, inputs, includes, timeStep, maxOperations);
    }

    /** The same options with other {@link #maxOperations}. */
    public CompileOptions withMaxOperations(long maxOperations) {
        return new CompileOptions(repetitions, inputs, includes, timeStep, maxOperations);
    }

    private static <T> Map<String, T> add(Map<String, T> map, String name, T value) {
        Map<String, T> longer = new TreeMap<>(map);
        longer.put(Objects.requireNonNull(name, "name"), Objects.requireNonNull(value, "value"));
        return longer;
    }
}
