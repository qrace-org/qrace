// This code is part of alqontrol.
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

package alqontrol;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Objects;

/** Checks of what a user passes, which name the argument that is refused. */
final class Arguments {
    private Arguments() {
    }

    /** How many there are, or which one: a number from 0. */
    static int checkCount(int count, String name) {
        if (count < 0) {
            throw new IllegalArgumentException(name + " is a number from 0, and not " + count);
        }
        return count;
    }

    /** The numbers from 0 of a list. {@code itemName} is what a message calls one of them. */
    static long[] checkCounts(List<Integer> counts, String name, String itemName) {
        Objects.requireNonNull(counts, name);
        long[] checked = new long[counts.size()];
        int length = 0;
        for (Integer count : counts) {
            Objects.requireNonNull(count, name);
            if (count < 0) {
                throw new IllegalArgumentException(
                    name + " has " + count + " in it: " + itemName + " is a number from 0");
            }
            checked[length++] = count;
        }
        return checked;
    }

    /** The numbers of a list, none of which is null. */
    static double[] checkNumbers(List<Double> numbers, String name) {
        Objects.requireNonNull(numbers, name);
        double[] checked = new double[numbers.size()];
        int length = 0;
        for (Double number : numbers) {
            checked[length++] = Objects.requireNonNull(number, name);
        }
        return checked;
    }

    /** The names and the numbers of a map, each name at the place of its number. */
    static NamedNumbers checkNamedNumbers(Map<String, Double> values, String name) {
        Objects.requireNonNull(values, name);
        List<String> names = new ArrayList<>();
        List<Double> numbers = new ArrayList<>();
        values.forEach((key, number) -> {
            names.add(checkText(key, name));
            numbers.add(number);
        });
        return new NamedNumbers(names.toArray(String[]::new), checkNumbers(numbers, name));
    }

    /** A text without a zero character, at which C would end it. */
    static String checkText(String text, String name) {
        Objects.requireNonNull(text, name);
        if (text.indexOf('\0') >= 0) {
            throw new IllegalArgumentException(name + " has a zero character in it");
        }
        return text;
    }

    /** Numbers with names, as the library takes them. */
    record NamedNumbers(String[] names, double[] numbers) {
    }
}
