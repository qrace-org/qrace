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

/** How an acquisition was made, by qblox-scheduler's names. */
public enum AcquisitionProtocol {
    /** Points of the IQ plane, demodulated and integrated with a square weight. */
    SSB_INTEGRATION_COMPLEX,

    /** Points of the IQ plane, integrated with weights of their own. */
    NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION,

    /** A 0 or a 1, by the side of a threshold the point is on. */
    THRESHOLDED_IQ_INTEGRATION,

    /** The signal itself, sample by sample. */
    TRACE,

    /** How many triggers there were. */
    TRIGGER_COUNT,

    /** A 0 or a 1, by whether there were as many triggers as a threshold. */
    THRESHOLDED_TRIGGER_COUNT,

    /** When a trigger came. */
    TIMETAG,

    /** When each trigger of a window came. */
    TIMETAG_TRACE
}
