// This code is part of rfqontrol.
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

package rfqontrol;

/** What repeating a program did to an acquisition. */
public enum BinMode {
    /** The repetitions were averaged into one. */
    AVERAGE,

    /** Each repetition has values of its own. */
    APPEND,

    /** The repetitions were counted by what they measured. */
    DISTRIBUTION
}
