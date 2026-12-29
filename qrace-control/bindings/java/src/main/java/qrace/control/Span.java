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

/** The range of a DAC of a module of an SPI rack. */
public enum Span {
    /** Of an S4g: 0 to 50 mA. */
    RANGE_MAX_UNI,

    /** Of an S4g: -50 to 50 mA. */
    RANGE_MAX_BI,

    /** Of an S4g: -25 to 25 mA. */
    RANGE_MIN_BI,

    /** Of a D5a: 0 to 4 V. */
    RANGE_4V_UNI,

    /** Of a D5a: -4 to 4 V. */
    RANGE_4V_BI,

    /** Of a D5a: 0 to 8 V. */
    RANGE_8V_UNI,

    /** Of a D5a: -8 to 8 V. */
    RANGE_8V_BI,

    /** Of a D5a: -2 to 2 V. */
    RANGE_2V_BI
}
