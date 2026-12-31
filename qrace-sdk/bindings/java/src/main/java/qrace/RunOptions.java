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

/**
 * How circuits are run on a backend: {@code new RunOptions().withShots(100)}. What is null is left to the library.
 *
 * @param shots How many times each circuit is run: 1024 if left out.
 * @param measLevel How far the backend works out what it measures: to the bits of each shot if left out.
 * @param measReturn Whether each shot is sent or their mean. Points come of each shot if it is left out. The signal
 *     comes as the mean only, and bits of each shot only.
 * @param projectId The id of the project whose time the job takes. A token that is for a project says it already.
 */
public record RunOptions(Long shots, MeasLevel measLevel, MeasReturnType measReturn, String projectId) {
    /** Leaves every option out. */
    public RunOptions() {
        this(null, null, null, null);
    }

    /** The same options with another {@link #shots}. */
    public RunOptions withShots(long shots) {
        return new RunOptions(shots, measLevel, measReturn, projectId);
    }

    /** The same options with another {@link #measLevel}. */
    public RunOptions withMeasLevel(MeasLevel measLevel) {
        return new RunOptions(shots, measLevel, measReturn, projectId);
    }

    /** The same options with another {@link #measReturn}. */
    public RunOptions withMeasReturn(MeasReturnType measReturn) {
        return new RunOptions(shots, measLevel, measReturn, projectId);
    }

    /** The same options with another {@link #projectId}. */
    public RunOptions withProjectId(String projectId) {
        return new RunOptions(shots, measLevel, measReturn, projectId);
    }
}
