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

package qrace;

import java.util.List;

/**
 * What an {@code if_else} asks of bits: whether the number they make is one of some.
 *
 * @param clbits The bits, the first of them the lowest bit of the number.
 * @param values The numbers it holds for.
 */
public record Condition(List<Integer> clbits, List<Integer> values) {
}
