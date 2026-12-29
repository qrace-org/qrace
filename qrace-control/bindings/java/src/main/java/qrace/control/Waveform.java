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
 * Samples a program plays, or integrates an input against.
 *
 * @param data Each from -1 to 1.
 * @param index The number the program refers to it by: the cluster picks one if null.
 */
public record Waveform(List<Double> data, Integer index) {
    /** Samples whose number the cluster picks. */
    public Waveform(List<Double> data) {
        this(data, null);
    }

    /** Copies the samples. */
    public Waveform {
        data = List.copyOf(data);
    }
}
