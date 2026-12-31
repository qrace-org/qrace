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

import java.time.Duration;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.Objects;

/** Times and durations as the library has them: in seconds, and those of a time since 1970. */
final class Times {
    private Times() {
    }

    /** Reads a time to the microsecond. */
    static Instant read(double seconds) {
        return Instant.EPOCH.plus(Math.round(seconds * 1e6), ChronoUnit.MICROS);
    }

    /** Reads a number of seconds. */
    static Duration readDuration(double seconds) {
        return Duration.ofNanos(Math.round(seconds * 1e9));
    }

    /** The seconds since 1970 of a time, which `name` is called if it is null. */
    static double getSeconds(Instant time, String name) {
        Objects.requireNonNull(time, name);
        return time.getEpochSecond() + time.getNano() / 1e9;
    }
}
