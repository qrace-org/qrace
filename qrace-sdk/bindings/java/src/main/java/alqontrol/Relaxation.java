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
 * How a qubit loses its state as time passes. Times are in seconds.
 *
 * @param t1 How long a qubit at 1 takes to fall to 0.
 * @param t2 How long the phase between 0 and 1 takes to fade: at most twice {@code t1}.
 * @param gateSeconds How long a gate lasts.
 */
public record Relaxation(double t1, double t2, double gateSeconds) {
}
