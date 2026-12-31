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

import qrace.generated.QraceBookingRules;
import java.time.Duration;

/**
 * What a backend allows in a booking.
 *
 * @param minLength The shortest that a booking may be.
 * @param maxLength The longest that a booking may be.
 * @param maxPerDay How many bookings of one user may start on a day, in UTC.
 * @param maxIdleTime How long the user may run nothing before the backend runs jobs of others meanwhile.
 * @param maxDaysAhead How many days ahead a booking may start.
 */
public record BookingRules(
    Duration minLength, Duration maxLength, int maxPerDay, Duration maxIdleTime, int maxDaysAhead) {
    static BookingRules read(QraceBookingRules rules) {
        return new BookingRules(
            Times.readDuration(rules.minLength()),
            Times.readDuration(rules.maxLength()),
            Math.toIntExact(rules.maxPerDay()),
            Times.readDuration(rules.maxIdleTime()),
            Math.toIntExact(rules.maxDaysAhead()));
    }
}
