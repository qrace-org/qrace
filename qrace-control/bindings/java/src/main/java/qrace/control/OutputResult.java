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

import java.util.List;

/**
 * What one {@code output} of a program is in each repetition.
 *
 * @param kind The type it is declared with.
 * @param width The width in bits an int or a uint is declared with, or null if it is with none.
 * @param shape Empty for one value; the size of a register of bits, or the dimensions of an array.
 * @param values Repetition by repetition; within one, the elements in the order of their indexes, the last
 *     index changing first. Each is a {@code Boolean} of a bool or a bit, a {@code Long} of an int or a uint,
 *     and a {@code Double} of a float or an angle.
 */
public record OutputResult(OutputType kind, Integer width, List<Integer> shape, List<?> values) {
    /** Copies the shape and the values. */
    public OutputResult {
        shape = List.copyOf(shape);
        values = List.copyOf(values);
    }
}
