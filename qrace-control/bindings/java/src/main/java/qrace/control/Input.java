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

import java.lang.reflect.Array;
import java.util.ArrayList;
import java.util.List;
import qrace.control.QraceControlLayer.QraceControlApi;
import qrace.control.QraceControlLayer.QraceControlConversionOptions;

/**
 * The value of an input as the library takes it.
 *
 * @param name The name the program has for it.
 * @param items The items of an array of any number of dimensions, row by row, or a value that is no array.
 * @param dimensions How long the array is in each dimension: none for a value that is no array.
 */
record Input(String name, List<Object> items, long[] dimensions) {
    /** Takes a value apart: a number, a truth value, or an array whose rows are as long as each other. */
    static Input of(String name, Object value) {
        long[] dimensions = getDimensions(value);
        List<Object> items = new ArrayList<>();
        addItems(name, value, dimensions, 0, items);
        return new Input(name, items, dimensions);
    }

    /** Gives the input to the library. */
    void addTo(QraceControlConversionOptions options) {
        if (items.isEmpty()) {
            throw refuse(name, "is an array with nothing in it");
        }
        switch (items.getFirst()) {
            case Boolean ignored -> QraceControlApi.conversionOptionsAddBools(options, name, toBooleans(), dimensions);
            case Integer ignored -> QraceControlApi.conversionOptionsAddIntegers(options, name, toLongs(), dimensions);
            case Long ignored -> QraceControlApi.conversionOptionsAddIntegers(options, name, toLongs(), dimensions);
            case Double ignored -> QraceControlApi.conversionOptionsAddFloats(options, name, toDoubles(), dimensions);
            case null -> throw refuse(name, "has null in it");
            default -> throw refuse(name, "is no boolean, int, long or double, and no array of them");
        }
    }

    /** How long an array is in each dimension, by the first row of each. */
    private static long[] getDimensions(Object value) {
        List<Long> lengths = new ArrayList<>();
        Object row = value;
        while (row != null && row.getClass().isArray()) {
            int length = Array.getLength(row);
            lengths.add((long) length);
            row = length == 0 ? null : Array.get(row, 0);
        }
        return lengths.stream().mapToLong(Long::longValue).toArray();
    }

    /** Adds the items of a value, which is below {@code depth} dimensions of the input. */
    private static void addItems(String name, Object value, long[] dimensions, int depth, List<Object> items) {
        boolean isArray = value != null && value.getClass().isArray();
        if (isArray != (depth < dimensions.length)) {
            throw refuse(name, "has rows that are arrays, and others that are not");
        }
        if (!isArray) {
            items.add(value);
            return;
        }
        int length = Array.getLength(value);
        if (length != dimensions[depth]) {
            throw refuse(name, "has rows of " + dimensions[depth] + " and of " + length + " items");
        }
        for (int index = 0; index < length; index++) {
            addItems(name, Array.get(value, index), dimensions, depth + 1, items);
        }
    }

    private boolean[] toBooleans() {
        boolean[] booleans = new boolean[items.size()];
        for (int index = 0; index < booleans.length; index++) {
            booleans[index] = getItem(index, Boolean.class);
        }
        return booleans;
    }

    private long[] toLongs() {
        long[] longs = new long[items.size()];
        Class<? extends Number> type = items.getFirst() instanceof Integer ? Integer.class : Long.class;
        for (int index = 0; index < longs.length; index++) {
            longs[index] = getItem(index, type).longValue();
        }
        return longs;
    }

    private double[] toDoubles() {
        double[] doubles = new double[items.size()];
        for (int index = 0; index < doubles.length; index++) {
            doubles[index] = getItem(index, Double.class);
        }
        return doubles;
    }

    /** One item, which is of the same type as the first unless the array is of objects. */
    private <T> T getItem(int index, Class<T> type) {
        Object item = items.get(index);
        if (!type.isInstance(item)) {
            throw refuse(name, "has items of " + type.getSimpleName() + ", and " + item);
        }
        return type.cast(item);
    }

    private static IllegalArgumentException refuse(String name, String problem) {
        return new IllegalArgumentException("the input " + name + " " + problem);
    }
}
