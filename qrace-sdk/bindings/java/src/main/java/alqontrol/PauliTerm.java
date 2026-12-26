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

/**
 * A Pauli string, and the number it is multiplied by in a {@link SparsePauliOp}.
 *
 * @param label A letter a qubit, {@code I}, {@code X}, {@code Y} or {@code Z}, and qubit 0 is the last.
 * @param coefficient What the string is multiplied by.
 */
public record PauliTerm(String label, double coefficient) {
}
