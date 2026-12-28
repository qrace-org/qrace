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

import java.time.Duration;
import java.util.List;
import java.util.Objects;

/** Checks of what a user passes, which name the argument that is refused. */
final class Arguments {
    /** What 32 bits count in milliseconds: 49 days. */
    private static final Duration MAX_TIMEOUT = Duration.ofMillis(0xFFFF_FFFFL);

    private Arguments() {
    }

    /** A text without a zero character, at which C would end it. */
    static String checkText(String text, String name) {
        Objects.requireNonNull(text, name);
        if (text.indexOf('\0') >= 0) {
            throw new IllegalArgumentException(name + " has a zero character in it");
        }
        return text;
    }

    /** Texts without a zero character. */
    static String[] checkTexts(List<String> texts, String name) {
        Objects.requireNonNull(texts, name);
        return texts.stream().map(text -> checkText(text, name)).toArray(String[]::new);
    }

    /** A time to wait, in milliseconds. */
    static long checkTimeout(Duration timeout) {
        Objects.requireNonNull(timeout, "timeout");
        if (!timeout.isPositive() || timeout.compareTo(MAX_TIMEOUT) > 0) {
            throw new IllegalArgumentException("timeout is above 0, and 49 days at most, and not " + timeout);
        }
        return timeout.plusNanos(999_999).toMillis();
    }
}
