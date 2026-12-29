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

/**
 * Room for what a program acquires.
 *
 * @param numBins How many bins it has.
 * @param index The number the program refers to it by: the cluster picks one if null.
 */
public record AcquisitionSpec(int numBins, Integer index) {
    /** Room whose number the cluster picks. */
    public AcquisitionSpec(int numBins) {
        this(numBins, null);
    }
}
