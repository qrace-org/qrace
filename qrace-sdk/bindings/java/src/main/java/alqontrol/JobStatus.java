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

/** How far a job is. */
public enum JobStatus {
    /** It waits for its turn. */
    QUEUED,

    /** It runs. */
    RUNNING,

    /** It ran, and what it measured can be read. */
    DONE,

    /** It was cancelled. */
    CANCELLED,

    /** It could not be run. */
    FAILED;

    /** Whether nothing more happens to a job of this status. */
    public boolean isFinal() {
        return this == DONE || this == CANCELLED || this == FAILED;
    }
}
