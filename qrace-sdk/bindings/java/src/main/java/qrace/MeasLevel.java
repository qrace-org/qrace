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

/** How far a backend works out what it measures, as Qiskit names and numbers it. */
public enum MeasLevel {
    /** Level 0: the signal itself, a complex number for each nanosecond of the readout. */
    RAW,

    /** Level 1: the signal of a readout as one point in the IQ plane. */
    KERNELED,

    /** Level 2: whether each point is a 0 or a 1. */
    CLASSIFIED
}
