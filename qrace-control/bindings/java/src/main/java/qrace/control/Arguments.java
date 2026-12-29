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

import java.time.Duration;
import java.util.Objects;

/** Checks of what a user passes, which name the argument that is refused. */
final class Arguments {
    private static final Duration DEFAULT_TIMEOUT = Duration.ofSeconds(10);
    /** The library counts milliseconds in 32 bits: 49 days. */
    private static final Duration MAX_TIMEOUT = Duration.ofMillis(0xFFFF_FFFFL);

    private Arguments() {
    }

    /** How many there are, or which one: a number from 0. */
    static int checkCount(int count, String name) {
        if (count < 0) {
            throw new IllegalArgumentException(name + " is a number from 0, and not " + count);
        }
        return count;
    }

    /** A text without a zero character, at which C would end it. */
    static String checkText(String text, String name) {
        Objects.requireNonNull(text, name);
        if (text.indexOf('\0') >= 0) {
            throw new IllegalArgumentException(name + " has a zero character in it");
        }
        return text;
    }

    /** A text that may be left out: null, or one without a zero character. */
    static String checkOptionalText(String text, String name) {
        return text == null ? null : checkText(text, name);
    }

    /** A time to wait, in milliseconds: 10 seconds if it is null. */
    static long checkTimeout(Duration timeout) {
        Duration checked = Objects.requireNonNullElse(timeout, DEFAULT_TIMEOUT);
        if (!checked.isPositive() || checked.compareTo(MAX_TIMEOUT) > 0) {
            throw new IllegalArgumentException("a timeout is above 0, and 49 days at most, and not " + checked);
        }
        return checked.plusNanos(999_999).toMillis();
    }
}
