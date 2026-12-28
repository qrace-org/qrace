// This code is part of rfqontrol-tuner.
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

package rfqontrol.tuner;

/** What went wrong, as a program may want to tell them apart. */
public enum ErrorKind {
    /** An instrument could not be reached, or the connection broke. */
    CONNECTION,

    /** An instrument took longer than it was given. */
    TIMEOUT,

    /** An instrument answered what it should not have. */
    PROTOCOL,

    /** An instrument says that something went wrong. */
    INSTRUMENT,

    /** What is asked is not supported. */
    UNSUPPORTED,

    /** A value cannot be used, or a configuration has a mistake in it. */
    INVALID_INPUT,

    /** A fault of rfqontrol-tuner's own. */
    INTERNAL_ERROR,

    /** It was stopped before it was done. */
    STOPPED,

    /** A file could not be read or written. */
    IO,

    /** What was measured does not show what the node looks for. */
    ANALYSIS_FAILED
}
