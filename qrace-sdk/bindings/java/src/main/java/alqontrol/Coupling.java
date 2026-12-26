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
 * Two qubits of a device that a gate can be on, either way round.
 *
 * @param qubit1 One of the two.
 * @param qubit2 The other.
 */
public record Coupling(int qubit1, int qubit2) {
}
