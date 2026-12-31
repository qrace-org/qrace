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

import qrace.generated.QraceApi;
import qrace.generated.QraceBooking;
import qrace.generated.QraceBookings;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/**
 * A time in which a backend runs the jobs of one user.
 *
 * @param id What the cloud knows it by.
 * @param userId Whose it is, or an empty text: only they and administrators are told.
 * @param startsAt When it starts.
 * @param endsAt When it ends.
 */
public record Booking(String id, String userId, Instant startsAt, Instant endsAt) {
    /** Copies bookings out of the library, and frees what it has for them. */
    static List<Booking> readAll(QraceBookings handle) {
        try (handle) {
            List<Booking> bookings = new ArrayList<>();
            long count = QraceApi.bookingsGetCount(handle);
            for (long index = 0; index < count; index++) {
                QraceBooking found = QraceApi.bookingsGetBooking(handle, index);
                bookings.add(new Booking(
                    Objects.requireNonNullElse(found.id(), ""),
                    Objects.requireNonNullElse(found.userId(), ""),
                    Times.read(found.startsAt()),
                    Times.read(found.endsAt())));
            }
            return bookings;
        }
    }
}
